<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import Canvas from '$lib/canvas/Canvas.svelte';
  import Minimap from '$lib/canvas/Minimap.svelte';
  import AppMenu from '$lib/panels/AppMenu.svelte';
  import ClipboardHub from '$lib/panels/ClipboardHub.svelte';
  import SshPanel from '$lib/panels/SshPanel.svelte';
  import ToolHub from '$lib/panels/ToolHub.svelte';
  import ZoomBar from '$lib/panels/ZoomBar.svelte';
  import {
    addTerminalAt,
    resetWindows,
    serializeWindows,
    windows,
  } from '$lib/stores/windows.svelte';
  import {
    addNote,
    notes,
    resetNotes,
    serializeNotes,
  } from '$lib/stores/notes.svelte';
  import {
    clipboard,
    recordClipboardText,
    resetClipboard,
    serializeClipboard,
  } from '$lib/stores/clipboard.svelte';
  import {
    notifyChange,
    persistWorkspace,
    refreshList,
    registerPayloadBuilder,
    saveNow,
    setCurrentWorkspace,
    UNTITLED,
    workspace,
  } from '$lib/stores/workspace.svelte';
  import {
    setPan,
    setScale,
    viewport,
  } from '$lib/stores/viewport.svelte';
  import {
    TERM_DEFAULT_HEIGHT,
    TERM_DEFAULT_WIDTH,
    ZOOM_STEP_BUTTON,
  } from '$lib/constants';
  import { api } from '$lib/bridge';
  import { requestConfirm, requestTextInput } from '$lib/stores/dialog.svelte';
  import InputDialog from '$lib/dialogs/InputDialog.svelte';
  import ContextMenu from '$lib/dialogs/ContextMenu.svelte';
  import { sshHosts } from '$lib/stores/ssh.svelte';
  import LegacyImport from '$lib/panels/LegacyImport.svelte';
  import pkg from '../package.json';

  let canvasHost: HTMLDivElement | undefined = $state();
  let canvasRef: Canvas | undefined = $state();
  let viewSize = $state({ w: 1200, h: 800 });
  let minimapVisible = $state(true);
  let clipboardVisible = $state(true);
  let sshVisible = $state(false);
  let legacyImportVisible = $state(false);

  let ro: ResizeObserver | null = null;
  let loading = false;

  // 注册自动保存载荷构造器
  registerPayloadBuilder(() => ({
    id: workspace.id ?? undefined,
    name: workspace.name,
    viewport: { panX: viewport.panX, panY: viewport.panY, scale: viewport.scale },
    windows: serializeWindows(),
    notes: serializeNotes(),
    clipboardEntries: serializeClipboard(),
  }));

  onMount(async () => {
    if (canvasHost) {
      ro = new ResizeObserver(() => {
        if (!canvasHost) return;
        viewSize = { w: canvasHost.clientWidth, h: canvasHost.clientHeight };
      });
      ro.observe(canvasHost);
      viewSize = { w: canvasHost.clientWidth, h: canvasHost.clientHeight };
    }
    window.addEventListener('keydown', onKey);
    document.addEventListener('copy', onCopy, true);

    await refreshList();
    // 自动恢复上次工作区
    try {
      const lastId = await api.workspaceLastOpened();
      if (lastId) await loadWorkspace(lastId);
    } catch (e) {
      console.warn('[app] restore failed', e);
    }
  });

  onDestroy(() => {
    ro?.disconnect();
    window.removeEventListener('keydown', onKey);
    document.removeEventListener('copy', onCopy, true);
  });

  function onCopy() {
    const text = window.getSelection()?.toString();
    if (text && text.trim()) {
      recordClipboardText(text, 'App');
      notifyChange();
    }
  }

  async function loadWorkspace(id: string) {
    loading = true;
    try {
      const data = await api.workspaceLoad(id);
      resetWindows();
      resetNotes();
      resetClipboard(data.clipboardEntries);

      setPan(data.viewport.panX, data.viewport.panY);
      viewport.scale = Math.max(0.35, Math.min(2.2, data.viewport.scale || 1));

      for (const w of data.windows) {
        addTerminalAt(w.left, w.top, w.width, w.height, {
          title: w.title,
          initialHistory: w.history,
        });
      }
      for (const n of data.notes) {
        addNote(n.left, n.top, {
          text: n.text,
          width: n.width,
          color: n.color,
          fontSize: n.fontSize,
          zIndex: n.zIndex,
        });
      }

      setCurrentWorkspace({ id: data.id, name: data.name });
    } catch (e) {
      console.error('[app] load failed', e);
    } finally {
      loading = false;
    }
  }

  function addTerminalAtCenter() {
    const center = canvasRef?.getCenterWorld() ?? { x: 200, y: 200 };
    addTerminalAt(
      center.x - TERM_DEFAULT_WIDTH / 2,
      center.y - TERM_DEFAULT_HEIGHT / 2,
    );
    notifyChange();
  }

  function onSshConnect(init: { hostId: string | null; hostName: string; command: string; pendingPassword?: string }) {
    const center = canvasRef?.getCenterWorld() ?? { x: 200, y: 200 };
    addTerminalAt(
      center.x - TERM_DEFAULT_WIDTH / 2,
      center.y - TERM_DEFAULT_HEIGHT / 2,
      TERM_DEFAULT_WIDTH,
      TERM_DEFAULT_HEIGHT,
      {
        title: `SSH: ${init.hostName}`,
        ssh: init,
      },
    );
    sshVisible = false;
    notifyChange();
  }

  async function newWorkspace() {
    if (windows.length > 0 || notes.length > 0 || clipboard.length > 0) {
      if (workspace.dirty) {
        const ok = await requestConfirm({
          title: '丢弃未保存更改？',
          message: '当前工作区有未保存的改动，确认放弃并新建？',
          confirmText: '新建',
        });
        if (!ok) return;
      }
    }
    resetWindows();
    resetNotes();
    resetClipboard();
    setPan(40, 40);
    viewport.scale = 1;
    setCurrentWorkspace({ id: null, name: UNTITLED });
  }

  async function saveWorkspace() {
    if (workspace.id) {
      await saveNow();
      return;
    }
    await saveWorkspaceAs();
  }

  async function saveWorkspaceAs() {
    const name = await requestTextInput({
      title: '为工作区命名',
      defaultValue: workspace.name || UNTITLED,
      confirmText: '保存',
    });
    if (!name) return;
    workspace.name = name;
    const result = await saveNow(name, true);
    if (result) {
      setCurrentWorkspace({ id: result.id, name: result.name });
    }
  }

  function onKey(e: KeyboardEvent) {
    const mod = e.ctrlKey || e.metaKey;
    const k = e.key.toLowerCase();
    const tag = (e.target as HTMLElement)?.tagName;
    if (tag === 'INPUT' || tag === 'TEXTAREA') return;

    if (mod && k === 't') {
      e.preventDefault();
      addTerminalAtCenter();
      return;
    }
    if (mod && k === 's') {
      e.preventDefault();
      if (e.shiftKey) {
        saveWorkspaceAs();
      } else {
        saveWorkspace();
      }
      return;
    }
    if (mod && (k === '=' || k === '+')) {
      e.preventDefault();
      setScale(viewport.scale * ZOOM_STEP_BUTTON);
      notifyChange();
      return;
    }
    if (mod && k === '-') {
      e.preventDefault();
      setScale(viewport.scale / ZOOM_STEP_BUTTON);
      notifyChange();
    }
  }

  function toggleMinimap() { minimapVisible = !minimapVisible; }
  function toggleClipboard() { clipboardVisible = !clipboardVisible; }
  function toggleSsh() { sshVisible = !sshVisible; }

  function showLegacyImport() {
    legacyImportVisible = true;
  }

  async function onLegacyImported() {
    await refreshList();
  }
</script>

<div class="app">
  <div class="viewport" bind:this={canvasHost as HTMLDivElement}>
    <Canvas bind:this={canvasRef} />

    <!-- 左上角：App 菜单 -->
    <div class="app-menu-container">
      <AppMenu
        onNew={newWorkspace}
        onSave={saveWorkspace}
        onSaveAs={saveWorkspaceAs}
        onLoad={loadWorkspace}
        onLegacyImport={showLegacyImport}
      />
    </div>

    <!-- 左上角：品牌标识 -->
    <div class="app-brand">
      <span class="app-brand-name">Vibe Atlas</span>
      <span class="app-brand-version">v{pkg.version}</span>
    </div>

    <!-- 空状态 -->
    {#if windows.length === 0 && notes.length === 0}
      <div class="empty-state">
        <div class="empty-state-brand">Vibe Atlas</div>
        <div class="empty-state-copy">
          基于画布的多终端工作区管理工具 - Tauri 重构版
        </div>
        <div class="empty-state-meta">
          <div>
            本仓库：
            <a href="https://github.com/lxfight/vibe-atlas-tauri" target="_blank" rel="noreferrer">
              lxfight/vibe-atlas-tauri
            </a>
          </div>
          <div>
            原项目：
            <a href="https://github.com/Soulter/vibe-atlas" target="_blank" rel="noreferrer">
              Soulter/vibe-atlas
            </a>
          </div>
        </div>
        <div class="empty-state-shortcuts">
          <span><kbd>Cmd</kbd><kbd>T</kbd> 新建终端</span>
          <span><kbd>双击</kbd> 新建便签</span>
          <span><kbd>Cmd</kbd><kbd>S</kbd> 保存工作区</span>
        </div>
        <div class="empty-state-actions">
          <button type="button" onclick={addTerminalAtCenter}>打开终端</button>
          <button type="button" onclick={() => { const c = canvasRef?.getCenterWorld() ?? { x: 200, y: 200 }; addNote(c.x - 110, c.y - 80); notifyChange(); }}>添加便签</button>
        </div>
      </div>
    {/if}

    <!-- 底部左侧：Zoom Bar -->
    <div class="zoom-bar">
      <ZoomBar />
    </div>

    <!-- 右下角：小地图 -->
    {#if minimapVisible}
      <div class="minimap-container">
        <Minimap viewportSize={viewSize} />
      </div>
    {/if}

    <!-- 右侧：Tool Hub -->
    <div class="tool-hub">
      <ToolHub
        {minimapVisible}
        onToggleMinimap={toggleMinimap}
        {clipboardVisible}
        onToggleClipboard={toggleClipboard}
        {sshVisible}
        onToggleSsh={toggleSsh}
      />
    </div>

    <!-- 右侧：剪贴板面板 -->
    {#if clipboardVisible}
      <div class="clipboard-container" class:minimap-hidden={!minimapVisible}>
        <ClipboardHub onHide={toggleClipboard} />
      </div>
    {/if}

    <!-- 右侧：SSH 面板 -->
    {#if sshVisible}
      <div class="ssh-container">
        <SshPanel onConnect={onSshConnect} onHide={toggleSsh} />
      </div>
    {/if}
  </div>

  {#if legacyImportVisible}
    <LegacyImport
      onClose={() => (legacyImportVisible = false)}
      onImported={onLegacyImported}
    />
  {/if}

  <InputDialog />
  <ContextMenu />
</div>

<style>
  .app {
    width: 100%;
    height: 100vh;
    overflow: hidden;
    background: #151515;
  }

  .viewport {
    position: relative;
    width: 100%;
    height: 100%;
    overflow: hidden;
  }

  /* 左上角：App 菜单 */
  .app-menu-container {
    position: absolute;
    left: 14px;
    top: 14px;
    z-index: 24;
  }

  /* 右上角：品牌标识 */
  .app-brand {
    position: absolute;
    right: 14px;
    top: 14px;
    z-index: 24;
    display: inline-flex;
    align-items: baseline;
    gap: 8px;
    padding: 8px 10px;
    background: rgba(20, 20, 20, 0.92);
    border-radius: 8px;
    box-shadow: 0 10px 28px rgba(0, 0, 0, 0.28);
  }

  .app-brand-name {
    color: #f1f1f1;
    font-size: 14px;
    font-weight: 600;
    letter-spacing: 0;
  }

  .app-brand-version {
    color: #8f8f8f;
    font-size: 11px;
    font-weight: 500;
    letter-spacing: 0;
    text-transform: uppercase;
    font-family: ui-monospace, Consolas, monospace;
  }

  /* 空状态 */
  .empty-state {
    position: absolute;
    left: 50%;
    top: 50%;
    z-index: 2;
    width: min(560px, calc(100vw - 120px));
    transform: translate(-50%, -56%);
    text-align: center;
    pointer-events: none;
  }

  .empty-state-brand {
    color: rgba(255, 255, 255, 0.92);
    font-size: clamp(42px, 6vw, 72px);
    font-weight: 700;
    letter-spacing: 0;
    line-height: 0.95;
  }

  .empty-state-copy {
    width: min(520px, 100%);
    margin: 18px auto 0;
    color: rgba(255, 255, 255, 0.46);
    font-size: clamp(14px, 1.6vw, 18px);
    line-height: 1.55;
  }

  .empty-state-meta {
    margin-top: 14px;
    color: rgba(255, 255, 255, 0.36);
    font-size: 12px;
    line-height: 1.5;
    font-family: ui-monospace, Consolas, monospace;
  }

  .empty-state-meta a {
    color: rgba(255, 255, 255, 0.72);
    text-decoration: none;
    pointer-events: auto;
  }

  .empty-state-meta a:hover {
    color: rgba(255, 255, 255, 0.92);
  }

  .empty-state-shortcuts {
    display: inline-flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 10px;
    margin-top: 18px;
  }

  .empty-state-shortcuts span {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 8px 10px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.04);
    color: rgba(255, 255, 255, 0.58);
    font-size: 12px;
    line-height: 1;
  }

  .empty-state-shortcuts kbd {
    padding: 3px 6px;
    border-radius: 4px;
    background: rgba(255, 255, 255, 0.08);
    color: rgba(255, 255, 255, 0.88);
    font-size: 11px;
    font-weight: 600;
    font-family: ui-monospace, Consolas, monospace;
  }

  .empty-state-actions {
    display: inline-flex;
    gap: 10px;
    margin-top: 22px;
  }

  .empty-state-actions button {
    min-width: 136px;
    height: 40px;
    border: 0;
    border-radius: 999px;
    padding: 0 16px;
    background: rgba(255, 255, 255, 0.08);
    color: rgba(255, 255, 255, 0.88);
    cursor: pointer;
    font-size: 13px;
    font-weight: 600;
    letter-spacing: 0;
    transition: background-color 120ms ease, transform 120ms ease;
    pointer-events: auto;
  }

  .empty-state-actions button:hover {
    background: rgba(255, 255, 255, 0.14);
    transform: translateY(-1px);
  }

  .empty-state-actions button:active {
    transform: translateY(0);
  }

  /* 底部左侧：Zoom Bar */
  .zoom-bar {
    position: absolute;
    left: 14px;
    bottom: 14px;
    z-index: 24;
  }

  /* 右下角：小地图 */
  .minimap-container {
    position: absolute;
    right: 14px;
    bottom: 14px;
    z-index: 6;
  }

  /* 顶部居中：Tool Hub */
  .tool-hub {
    position: absolute;
    left: 50%;
    top: 14px;
    transform: translateX(-50%);
    z-index: 24;
  }

  /* 右侧：剪贴板面板 */
  .clipboard-container {
    position: absolute;
    right: 14px;
    bottom: 168px;
    z-index: 19;
  }

  /* 当 minimap 隐藏时，剪贴板面板移到底部 */
  .clipboard-container.minimap-hidden {
    bottom: 14px;
  }

  /* 右侧：SSH 面板 */
  .ssh-container {
    position: absolute;
    right: 14px;
    top: 58px;
    z-index: 21;
  }
</style>
