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
    ZOOM_STEP,
  } from '$lib/constants';
  import { api } from '$lib/bridge';
  import { requestConfirm, requestTextInput } from '$lib/stores/dialog.svelte';
  import InputDialog from '$lib/dialogs/InputDialog.svelte';
  import { sshHosts } from '$lib/stores/ssh.svelte';
  import LegacyImport from '$lib/panels/LegacyImport.svelte';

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
      setScale(viewport.scale * ZOOM_STEP);
      notifyChange();
      return;
    }
    if (mod && k === '-') {
      e.preventDefault();
      setScale(viewport.scale / ZOOM_STEP);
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
  <header class="app-bar">
    <div class="left">
      <AppMenu
        onNew={newWorkspace}
        onSave={saveWorkspace}
        onSaveAs={saveWorkspaceAs}
        onLoad={loadWorkspace}
        onLegacyImport={showLegacyImport}
      />
      <div class="brand">
        Vibe Atlas <small>v0.1.0</small>
      </div>
      <div class="ws-name" title={workspace.id ?? 'unsaved'}>
        {workspace.name}
        {#if workspace.saving}<span class="ws-badge">saving…</span>
        {:else if workspace.dirty}<span class="ws-badge dirty">•</span>{/if}
      </div>
    </div>
    <div class="actions">
      <button class="primary" type="button" onclick={addTerminalAtCenter} title="新建终端 (Ctrl/Cmd+T)">
        + Terminal
      </button>
      <button type="button" class:active={sshVisible} onclick={toggleSsh} title="SSH 主机">
        SSH ({sshHosts.length})
      </button>
      <button type="button" onclick={toggleClipboard} title="切换剪贴板面板">
        Clipboard ({clipboard.length})
      </button>
      <span class="hint">{windows.length} 终端 · {notes.length} 便签 · {Math.round(viewport.scale * 100)}%</span>
    </div>
  </header>

  <main class="stage" bind:this={canvasHost as HTMLDivElement}>
    <Canvas bind:this={canvasRef} />

    <div class="overlay top-right">
      <ToolHub {minimapVisible} onToggleMinimap={toggleMinimap} />
    </div>

    {#if clipboardVisible}
      <div class="overlay middle-right">
        <ClipboardHub onHide={toggleClipboard} />
      </div>
    {/if}

    {#if sshVisible}
      <div class="overlay middle-right-2">
        <SshPanel onConnect={onSshConnect} onHide={toggleSsh} />
      </div>
    {/if}

    {#if minimapVisible}
      <div class="overlay bottom-right">
        <Minimap viewportSize={viewSize} />
      </div>
    {/if}

    <div class="overlay bottom-center">
      <ZoomBar />
    </div>

    {#if windows.length === 0 && notes.length === 0}
      <div class="empty">
        <h2>M4 验收：工作区持久化</h2>
        <ul>
          <li><kbd>Ctrl/Cmd</kbd>+<kbd>T</kbd> · 新建终端</li>
          <li><kbd>双击</kbd>空白 · 创建便签</li>
          <li><kbd>Ctrl/Cmd</kbd>+<kbd>S</kbd> · 保存工作区 / <kbd>Shift</kbd>+<kbd>S</kbd> 另存为</li>
          <li>左上角 ☰ · 工作区列表</li>
          <li>剪贴板自动捕获 App 内复制</li>
          <li>已保存的工作区：1.5s 防抖自动保存</li>
        </ul>
      </div>
    {/if}
  </main>

  {#if legacyImportVisible}
    <LegacyImport
      onClose={() => (legacyImportVisible = false)}
      onImported={onLegacyImported}
    />
  {/if}

  <InputDialog />
</div>

<style>
  .app {
    display: flex;
    flex-direction: column;
    height: 100vh;
    overflow: hidden;
  }
  .app-bar {
    height: 44px;
    flex: 0 0 auto;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 14px;
    background: #181c24;
    border-bottom: 1px solid #2a2f3a;
    color: #e4e6eb;
    font-size: 13px;
  }
  .left { display: flex; align-items: center; gap: 10px; }
  .brand { font-weight: 600; }
  .brand small { opacity: 0.55; font-weight: 400; margin-left: 6px; }
  .ws-name {
    padding: 2px 8px;
    background: #11141a;
    border-radius: 4px;
    font-size: 12px;
    opacity: 0.85;
    max-width: 260px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .ws-badge {
    margin-left: 4px;
    font-size: 10px;
    color: #f5d57a;
  }
  .ws-badge.dirty { font-size: 18px; line-height: 0; }
  .actions { display: flex; align-items: center; gap: 8px; }
  .hint { opacity: 0.5; font-size: 12px; font-variant-numeric: tabular-nums; }
  button.primary {
    background: #2472c8;
    color: #fff;
    border: none;
    padding: 6px 12px;
    border-radius: 6px;
    cursor: pointer;
    font-size: 13px;
  }
  button.primary:hover { background: #3b8eea; }
  .actions button:not(.primary) {
    background: transparent;
    color: #c5c7cd;
    border: 1px solid #2a2f3a;
    padding: 5px 10px;
    border-radius: 6px;
    cursor: pointer;
    font-size: 12px;
  }
  .actions button:not(.primary):hover { background: #2a2f3a; color: #fff; }

  .stage {
    position: relative;
    flex: 1 1 auto;
    min-height: 0;
  }

  .overlay { position: absolute; z-index: 1000; }
  .overlay.top-right { top: 12px; right: 12px; }
  .overlay.bottom-right { bottom: 12px; right: 12px; }
  .overlay.middle-right { top: 60px; right: 12px; }
  .overlay.middle-right-2 { top: 60px; right: 308px; }
  .overlay.bottom-center { bottom: 12px; left: 50%; transform: translateX(-50%); }

  .actions button.active {
    background: #2472c8 !important;
    color: #fff !important;
    border-color: transparent !important;
  }

  .empty {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    color: #8a8f9c;
    pointer-events: none;
  }
  .empty h2 { color: #e4e6eb; font-size: 18px; margin: 0 0 12px; text-align: center; }
  .empty ul {
    list-style: none;
    padding: 0;
    margin: 0;
    line-height: 1.9;
    font-size: 13px;
  }
  .empty li { display: flex; align-items: center; gap: 6px; }
  .empty kbd {
    background: #2a2f3a;
    color: #e4e6eb;
    padding: 1px 6px;
    border-radius: 3px;
    font-family: ui-monospace, Consolas, monospace;
    font-size: 11px;
  }
</style>
