/**
 * xterm 实例工厂 + PTY 数据双向桥接。
 * - 支持 initialHistory：加载工作区时回放历史
 * - 暴露 getHistory()：序列化时取累积的全部输出文本
 */
import { Terminal, type ITheme } from '@xterm/xterm';
import { FitAddon } from '@xterm/addon-fit';
import { WebglAddon } from '@xterm/addon-webgl';
import '@xterm/xterm/css/xterm.css';

import { api, events } from '$lib/bridge';
import { getRecoverableTerminalHistory, trimHistory } from '$lib/utils/history';
import { viewport } from '$lib/stores/viewport.svelte';

const terminalTheme: ITheme = {
  background: '#1e1e1e',
  foreground: '#ffffff',
  cursor: '#aeafad',
  cursorAccent: '#1e1e1e',
  selectionBackground: '#264f78',
  black: '#000000',
  brightBlack: '#666666',
  red: '#cd3131',
  brightRed: '#f14c4c',
  green: '#0dbc79',
  brightGreen: '#23d18b',
  yellow: '#e5e510',
  brightYellow: '#f5f543',
  blue: '#2472c8',
  brightBlue: '#3b8eea',
  magenta: '#bc3fbc',
  brightMagenta: '#d670d6',
  cyan: '#11a8cd',
  brightCyan: '#29b8db',
  white: '#ffffff',
  brightWhite: '#ffffff',
};

// 字体回退链：Windows 优先 Cascadia Mono / Consolas（确保命中系统已装的清晰字形），
// 再回退至 macOS / Linux 常见等宽字体，避免因平台字体 miss 导致度量漂移。
const FONT_FAMILY =
  '"Cascadia Mono", "Cascadia Code", Consolas, ui-monospace, SFMono-Regular, Menlo, Monaco, "Liberation Mono", "Courier New", monospace';

export interface AttachOptions {
  initialHistory?: string;
  /** 收到 PTY 输出（已 stream-decode 的文本）时的回调，供 SSH 控制器识别 prompt */
  onRawData?: (text: string) => void;
}

export interface TerminalSession {
  id: string;
  shell: string;
  term: Terminal;
  fit: FitAddon;
  getHistory: () => string;
  dispose: () => void;
  onExit: (cb: (code: number) => void) => void;
}

export async function attachTerminal(
  host: HTMLElement,
  opts: AttachOptions = {},
): Promise<TerminalSession> {
  const term = new Terminal({
    theme: terminalTheme,
    fontFamily: FONT_FAMILY,
    fontSize: 13,
    cursorBlink: true,
    allowProposedApi: true,
    scrollback: 5000,
    convertEol: false,
  });

  const fit = new FitAddon();
  term.loadAddon(fit);
  term.open(host);

  // 画布缩放（.world transform: scale）下，xterm 内部 cell 度量保持不变，
  // 但 event.clientX/Y 与 getBoundingClientRect 都是已缩放的视觉坐标，
  // 两者比例失配会导致鼠标选择列漂移。
  // 解决：capture 阶段把鼠标事件的 clientX/Y 反向缩放到"未缩放视图"，
  // 让 xterm 内部的列计算与字符视觉位置对齐；不动 cellWidth / cols / rows。
  // 注意：xterm 在 mousedown 后把 mousemove/mouseup 挂到 document 上，
  // 因此拖动期间必须在 document 上一同 patch，才能跟踪鼠标拖出 host 的情况。
  const patchMouseEvent = (e: Event) => {
    const scale = viewport.scale;
    if (scale === 1) return;
    const me = e as MouseEvent;
    const base = (host.querySelector('.xterm-screen') as HTMLElement | null) ?? host;
    const r = base.getBoundingClientRect();
    const newX = r.left + (me.clientX - r.left) / scale;
    const newY = r.top + (me.clientY - r.top) / scale;
    try {
      Object.defineProperty(me, 'clientX', { value: newX, configurable: true });
      Object.defineProperty(me, 'clientY', { value: newY, configurable: true });
      Object.defineProperty(me, 'pageX', { value: newX + window.scrollX, configurable: true });
      Object.defineProperty(me, 'pageY', { value: newY + window.scrollY, configurable: true });
    } catch { /* clientX 在部分实现下不可重定义，忽略 */ }
  };
  const patchOpts: AddEventListenerOptions = { capture: true };
  let dragPatching = false;
  const onDocMove = (e: Event) => { if (dragPatching) patchMouseEvent(e); };
  const onDocUp = (e: Event) => {
    if (!dragPatching) return;
    patchMouseEvent(e);
    dragPatching = false;
  };
  const onHostDown = (e: Event) => {
    patchMouseEvent(e);
    if (viewport.scale !== 1) dragPatching = true;
  };
  host.addEventListener('mousedown', onHostDown, patchOpts);
  host.addEventListener('mousemove', patchMouseEvent, patchOpts);
  host.addEventListener('mouseup', patchMouseEvent, patchOpts);
  host.addEventListener('dblclick', patchMouseEvent, patchOpts);
  document.addEventListener('mousemove', onDocMove, patchOpts);
  document.addEventListener('mouseup', onDocUp, patchOpts);

  let webgl: WebglAddon | null = null;
  try {
    webgl = new WebglAddon();
    webgl.onContextLoss(() => webgl?.dispose());
    term.loadAddon(webgl);
  } catch (e) {
    console.warn('[terminal] WebGL renderer unavailable, falling back', e);
  }

  // DPR 变化时（跨屏拖动 / 系统缩放调整）重建字符纹理图集，避免栅格化贴图被拉伸导致字体模糊。
  let dprMql: MediaQueryList | null = null;
  const onDprChange = () => {
    try { webgl?.clearTextureAtlas(); } catch { /* noop */ }
    try { fit.fit(); } catch { /* noop */ }
    bindDprListener();
  };
  const bindDprListener = () => {
    dprMql?.removeEventListener('change', onDprChange);
    dprMql = window.matchMedia(`(resolution: ${window.devicePixelRatio}dppx)`);
    dprMql.addEventListener('change', onDprChange);
  };
  bindDprListener();

  requestAnimationFrame(() => {
    try { fit.fit(); } catch { /* ignore */ }
  });

  // 历史回放（如有）
  let history = '';
  if (opts.initialHistory) {
    const recoverable = getRecoverableTerminalHistory(opts.initialHistory);
    if (recoverable) {
      term.write(recoverable);
      history = recoverable;
    }
  }

  const decoder = new TextDecoder('utf-8', { fatal: false });

  const created = await api.terminalCreate({ cols: term.cols, rows: term.rows });
  const id = created.id;

  const exitListeners = new Set<(code: number) => void>();
  let disposed = false;

  const offData = await events.onTerminalData((e) => {
    if (e.id !== id || disposed) return;
    const bytes = new Uint8Array(e.data);
    const text = decoder.decode(bytes, { stream: true });
    history += text;
    history = trimHistory(history);
    if (opts.onRawData) opts.onRawData(text);
    term.write(bytes);
  });
  const offExit = await events.onTerminalExit((e) => {
    if (e.id !== id) return;
    for (const cb of exitListeners) cb(e.exitCode);
  });

  term.onData((d) => {
    api.terminalInput(id, d).catch((err) => console.warn('[terminal] input err', err));
  });
  term.onResize(({ cols, rows }) => {
    api.terminalResize(id, cols, rows).catch(() => {});
  });

  const ro = new ResizeObserver(() => {
    try { fit.fit(); } catch { /* ignore */ }
  });
  ro.observe(host);

  return {
    id,
    shell: created.shell,
    term,
    fit,
    getHistory: () => history,
    onExit(cb) { exitListeners.add(cb); },
    dispose() {
      if (disposed) return;
      disposed = true;
      dprMql?.removeEventListener('change', onDprChange);
      host.removeEventListener('mousedown', onHostDown, patchOpts);
      host.removeEventListener('mousemove', patchMouseEvent, patchOpts);
      host.removeEventListener('mouseup', patchMouseEvent, patchOpts);
      host.removeEventListener('dblclick', patchMouseEvent, patchOpts);
      document.removeEventListener('mousemove', onDocMove, patchOpts);
      document.removeEventListener('mouseup', onDocUp, patchOpts);
      ro.disconnect();
      offData();
      offExit();
      api.terminalClose(id).catch(() => {});
      term.dispose();
    },
  };
}
