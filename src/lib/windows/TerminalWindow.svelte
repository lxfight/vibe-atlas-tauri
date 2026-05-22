<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { attachTerminal, type TerminalSession } from '$lib/pty/terminal';
  import {
    bringToFront,
    moveWindow,
    resizeWindow,
    setWindowTitle,
    takeInitialHistory,
    takeSshInit,
    type WindowView,
  } from '$lib/stores/windows.svelte';
  import { viewport } from '$lib/stores/viewport.svelte';
  import { TERM_MIN_HEIGHT, TERM_MIN_WIDTH } from '$lib/constants';
  import { registerHistoryProvider, unregisterHistoryProvider } from '$lib/stores/serializers';
  import { notifyChange } from '$lib/stores/workspace.svelte';
  import { createSshController, type SshController } from '$lib/pty/ssh-controller';
  import { requestContextMenu } from '$lib/stores/contextmenu.svelte';
  import { recordClipboardText } from '$lib/stores/clipboard.svelte';
  import { api } from '$lib/bridge';

  interface Props {
    window: WindowView;
    onClose?: () => void;
  }
  let { window: w, onClose }: Props = $props();

  let body: HTMLDivElement | undefined = $state();
  let session: TerminalSession | null = null;
  let sshCtrl: SshController | null = null;
  let status = $state<'starting' | 'idle' | 'exited' | 'error'>('starting');
  let exitCode = $state<number | null>(null);
  let shellLabel = $state('');

  // 标题编辑
  let editingTitle = $state(false);
  let titleEditValue = $state('');
  let titleInput: HTMLInputElement | undefined = $state();

  onMount(async () => {
    try {
      if (!body) return;
      const initial = takeInitialHistory(w.id);
      const sshInit = takeSshInit(w.id);

      session = await attachTerminal(body, {
        initialHistory: initial,
        onRawData: (text) => sshCtrl?.handleData(text),
      });
      shellLabel = session.shell;
      status = 'idle';
      registerHistoryProvider(w.id, () => session?.getHistory() ?? '');

      if (sshInit) {
        sshCtrl = createSshController({
          termId: session.id,
          hostId: sshInit.hostId,
          hostName: sshInit.hostName,
          command: sshInit.command,
          pendingPassword: sshInit.pendingPassword,
        });
        sshCtrl.start();
      }

      session.onExit((code) => {
        sshCtrl?.finish();
        exitCode = code;
        status = 'exited';
        notifyChange();
      });
    } catch (err) {
      console.error('[TerminalWindow] attach failed', err);
      status = 'error';
    }
  });

  onDestroy(() => {
    sshCtrl?.finish();
    unregisterHistoryProvider(w.id);
    session?.dispose();
    session = null;
  });

  function close() {
    session?.dispose();
    session = null;
    onClose?.();
  }

  // ---- Drag (header) ----
  let dragOrigin: { clientX: number; clientY: number; left: number; top: number } | null = null;

  function onHeaderPointerDown(e: PointerEvent) {
    if ((e.target as HTMLElement).closest('.close, .title-input, .label[contenteditable]')) return;
    if (editingTitle) return;
    if (e.button !== 0) return;
    bringToFront(w.id);
    dragOrigin = {
      clientX: e.clientX,
      clientY: e.clientY,
      left: w.left,
      top: w.top,
    };
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    e.preventDefault();
    e.stopPropagation();
  }

  function onHeaderPointerMove(e: PointerEvent) {
    if (!dragOrigin) return;
    const dx = (e.clientX - dragOrigin.clientX) / viewport.scale;
    const dy = (e.clientY - dragOrigin.clientY) / viewport.scale;
    moveWindow(w.id, dragOrigin.left + dx, dragOrigin.top + dy);
  }

  function onHeaderPointerUp(e: PointerEvent) {
    if (!dragOrigin) return;
    dragOrigin = null;
    try { (e.currentTarget as HTMLElement).releasePointerCapture(e.pointerId); } catch { /* ignore */ }
    notifyChange();
  }

  // ---- Resize ----
  let resizeOrigin: { clientX: number; clientY: number; width: number; height: number } | null = null;

  function onResizePointerDown(e: PointerEvent) {
    if (e.button !== 0) return;
    bringToFront(w.id);
    resizeOrigin = {
      clientX: e.clientX,
      clientY: e.clientY,
      width: w.width,
      height: w.height,
    };
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    e.preventDefault();
    e.stopPropagation();
  }

  function onResizePointerMove(e: PointerEvent) {
    if (!resizeOrigin) return;
    const dx = (e.clientX - resizeOrigin.clientX) / viewport.scale;
    const dy = (e.clientY - resizeOrigin.clientY) / viewport.scale;
    resizeWindow(
      w.id,
      Math.max(TERM_MIN_WIDTH, resizeOrigin.width + dx),
      Math.max(TERM_MIN_HEIGHT, resizeOrigin.height + dy),
    );
  }

  function onResizePointerUp(e: PointerEvent) {
    if (!resizeOrigin) return;
    resizeOrigin = null;
    try { (e.currentTarget as HTMLElement).releasePointerCapture(e.pointerId); } catch { /* ignore */ }
    notifyChange();
  }

  function onClick() { bringToFront(w.id); }

  // ---- Context menu (复制 / 粘贴 / 全选 / 清屏) ----
  async function copySelection() {
    if (!session) return;
    const text = session.term.getSelection();
    if (!text) return;
    try {
      await navigator.clipboard.writeText(text);
      recordClipboardText(text, session.shell || 'Terminal');
      session.term.clearSelection();
      notifyChange();
    } catch (err) {
      console.warn('[terminal] copy failed', err);
    }
  }

  async function pasteFromClipboard() {
    if (!session) return;
    try {
      const text = await navigator.clipboard.readText();
      if (!text) return;
      await api.terminalInput(session.id, text);
    } catch (err) {
      console.warn('[terminal] paste failed', err);
    }
  }

  function onTermContextMenu(e: MouseEvent) {
    e.preventDefault();
    e.stopPropagation();
    if (!session) return;
    const hasSelection = session.term.hasSelection();
    bringToFront(w.id);
    requestContextMenu({
      x: e.clientX,
      y: e.clientY,
      items: [
        { label: '复制', shortcut: 'Ctrl+Shift+C', disabled: !hasSelection, onSelect: copySelection },
        { label: '粘贴', shortcut: 'Ctrl+Shift+V', onSelect: pasteFromClipboard },
        { type: 'separator' },
        { label: '全选', onSelect: () => session?.term.selectAll() },
        { label: '清屏', onSelect: () => session?.term.clear() },
      ],
    });
  }

  // ---- Title edit ----
  function startTitleEdit(e: MouseEvent) {
    e.stopPropagation();
    titleEditValue = w.title || `Terminal #${w.id}`;
    editingTitle = true;
    setTimeout(() => titleInput?.select(), 0);
  }

  function commitTitle() {
    const next = titleEditValue.trim() || `Terminal #${w.id}`;
    setWindowTitle(w.id, next);
    editingTitle = false;
    notifyChange();
  }

  function cancelTitle() {
    editingTitle = false;
  }

  function onTitleKey(e: KeyboardEvent) {
    if (e.key === 'Enter') { e.preventDefault(); commitTitle(); }
    else if (e.key === 'Escape') { e.preventDefault(); cancelTitle(); }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="term-window"
  data-status={status}
  style:left={`${w.left}px`}
  style:top={`${w.top}px`}
  style:width={`${w.width}px`}
  style:height={`${w.height}px`}
  style:z-index={w.zIndex}
  onpointerdown={onClick}
>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <header
    class="term-header"
    onpointerdown={onHeaderPointerDown}
    onpointermove={onHeaderPointerMove}
    onpointerup={onHeaderPointerUp}
    onpointercancel={onHeaderPointerUp}
  >
    <div class="title">
      <span class="dot" aria-hidden="true"></span>
      {#if editingTitle}
        <input
          class="title-input"
          bind:this={titleInput}
          bind:value={titleEditValue}
          onkeydown={onTitleKey}
          onblur={commitTitle}
          onpointerdown={(e) => e.stopPropagation()}
        />
      {:else}
        <button class="label" type="button" title="双击重命名" ondblclick={startTitleEdit}>
          {w.title || `Terminal #${w.id}`}
        </button>
      {/if}
      {#if shellLabel}<span class="shell" title={shellLabel}>{shellLabel}</span>{/if}
    </div>
    <div class="actions">
      {#if status === 'exited'}
        <span class="badge">exited{exitCode !== null ? ` (${exitCode})` : ''}</span>
      {:else if status === 'starting'}
        <span class="badge">starting…</span>
      {:else if status === 'error'}
        <span class="badge err">error</span>
      {/if}
      <button class="close" type="button" onclick={close} title="关闭终端">×</button>
    </div>
  </header>

  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="term-body" bind:this={body} oncontextmenu={onTermContextMenu}></div>

  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="resize-handle"
    title="拖拽调整大小"
    onpointerdown={onResizePointerDown}
    onpointermove={onResizePointerMove}
    onpointerup={onResizePointerUp}
    onpointercancel={onResizePointerUp}
  ></div>
</div>

<style>
  .term-window {
    position: absolute;
    display: flex;
    flex-direction: column;
    background: #1e1e1e;
    border: 1px solid #2a2f3a;
    border-radius: 8px;
    overflow: hidden;
    box-shadow: 0 10px 32px rgba(0, 0, 0, 0.45);
  }
  .term-header {
    flex: 0 0 auto;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 6px 10px;
    background: #181c24;
    border-bottom: 1px solid #2a2f3a;
    color: #c5c7cd;
    font-size: 12px;
    cursor: grab;
    user-select: none;
    touch-action: none;
  }
  .term-header:active { cursor: grabbing; }
  .title { display: flex; align-items: center; gap: 8px; min-width: 0; flex: 1; }
  .dot { width: 8px; height: 8px; border-radius: 50%; background: #23d18b; flex: 0 0 auto; }
  .term-window[data-status='exited'] .dot { background: #888; }
  .term-window[data-status='error'] .dot { background: #f14c4c; }
  .term-window[data-status='starting'] .dot { background: #e5e510; }
  .label {
    background: transparent;
    border: none;
    color: inherit;
    padding: 0;
    font: inherit;
    font-weight: 600;
    cursor: text;
    text-align: left;
  }
  .label:hover { color: #fff; }
  .title-input {
    background: #11141a;
    border: 1px solid #3b8eea;
    color: #fff;
    padding: 2px 6px;
    border-radius: 4px;
    font: inherit;
    font-weight: 600;
    outline: none;
    min-width: 120px;
    flex: 1;
  }
  .shell {
    opacity: 0.55;
    max-width: 240px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .actions { display: flex; align-items: center; gap: 8px; flex: 0 0 auto; }
  .badge {
    font-size: 10px;
    padding: 2px 6px;
    border-radius: 4px;
    background: #2a2f3a;
    color: #aab1c0;
  }
  .badge.err { background: #4a1d22; color: #f5a8a8; }
  .close {
    background: transparent;
    border: none;
    color: #c5c7cd;
    width: 22px;
    height: 22px;
    border-radius: 4px;
    cursor: pointer;
    font-size: 16px;
    line-height: 1;
  }
  .close:hover { background: #2a2f3a; color: #fff; }

  .term-body {
    flex: 1 1 auto;
    min-height: 0;
    padding: 6px 4px 4px 6px;
    background: #1e1e1e;
    cursor: text;
    /* 提升等宽字体在高 DPI / 缩放场景下的栅格化清晰度 */
    text-rendering: geometricPrecision;
    -webkit-font-smoothing: antialiased;
    -moz-osx-font-smoothing: grayscale;
  }
  .term-body :global(.xterm) { height: 100%; }
  .term-body :global(.xterm-viewport) { background-color: transparent !important; }

  .resize-handle {
    position: absolute;
    right: 0;
    bottom: 0;
    width: 16px;
    height: 16px;
    cursor: nwse-resize;
    touch-action: none;
    background: linear-gradient(135deg, transparent 50%, #3a4150 50%, #3a4150 70%, transparent 70%);
  }
  .resize-handle:hover {
    background: linear-gradient(135deg, transparent 50%, #5a6478 50%, #5a6478 70%, transparent 70%);
  }
</style>
