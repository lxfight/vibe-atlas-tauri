<script lang="ts">
  import { api, type WorkspaceSummary } from '$lib/bridge';
  import { refreshList, workspace } from '$lib/stores/workspace.svelte';
  import { requestConfirm } from '$lib/stores/dialog.svelte';

  interface Props {
    onNew: () => Promise<void> | void;
    onSave: () => Promise<void> | void;
    onSaveAs: () => Promise<void> | void;
    onLoad: (id: string) => Promise<void> | void;
    onLegacyImport: () => void;
  }
  let { onNew, onSave, onSaveAs, onLoad, onLegacyImport }: Props = $props();

  let open = $state(false);

  async function toggle() {
    open = !open;
    if (open) await refreshList();
  }

  async function deleteWs(id: string, e: MouseEvent) {
    e.stopPropagation();
    const ok = await requestConfirm({
      title: '删除该工作区？',
      message: '此操作不可撤销。',
      confirmText: '删除',
    });
    if (!ok) return;
    try {
      await api.workspaceDelete(id);
      await refreshList();
      if (workspace.id === id) {
        workspace.id = null;
      }
    } catch (err) {
      console.warn('[workspace] delete failed', err);
    }
  }

  function fmt(ws: WorkspaceSummary) {
    if (!ws.updatedAt) return ws.name;
    try {
      const d = new Date(ws.updatedAt);
      const pad = (n: number) => String(n).padStart(2, '0');
      return `${ws.name}  ·  ${d.getMonth() + 1}/${d.getDate()} ${pad(d.getHours())}:${pad(d.getMinutes())}`;
    } catch {
      return ws.name;
    }
  }
</script>

<div class="app-menu">
  <button class="menu-btn" type="button" onclick={toggle} title="工作区菜单" aria-label="打开菜单">
    <span class="mdi mdi-menu" aria-hidden="true"></span>
  </button>

  {#if open}
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="backdrop" onclick={() => (open = false)}></div>
    <div class="panel">
      <div class="section-title">当前工作区</div>
      <div class="current">
        <span class="name">{workspace.name}</span>
        {#if workspace.saving}<span class="badge">saving…</span>
        {:else if workspace.dirty}<span class="badge dirty">unsaved</span>
        {:else if workspace.lastSavedAt}<span class="badge ok">saved</span>{/if}
      </div>

      <div class="actions">
        <button type="button" onclick={() => { open = false; onNew(); }}>New</button>
        <button type="button" onclick={() => { open = false; onSave(); }}>Save</button>
        <button type="button" onclick={() => { open = false; onSaveAs(); }}>Save As</button>
      </div>

      <button class="legacy-btn" type="button" onclick={() => { open = false; onLegacyImport(); }}>
        导入旧版数据
      </button>

      <div class="section-title">已保存工作区</div>
      <div class="list">
        {#if workspace.list.length === 0}
          <div class="empty">还没有保存的工作区</div>
        {/if}
        {#each workspace.list as ws (ws.id)}
          <button
            class="item"
            class:active={workspace.id === ws.id}
            type="button"
            onclick={() => { open = false; onLoad(ws.id); }}
            title={ws.id}
          >
            <span class="title">{fmt(ws)}</span>
            <span
              class="del"
              role="button"
              tabindex="0"
              onclick={(e) => deleteWs(ws.id, e)}
              onkeydown={(e) => { if (e.key === 'Enter') deleteWs(ws.id, e as unknown as MouseEvent); }}
            >×</span>
          </button>
        {/each}
      </div>
    </div>
  {/if}
</div>

<style>
  .app-menu { position: relative; }
  .menu-btn {
    width: 34px;
    height: 34px;
    border: 0;
    border-radius: 6px;
    background: #262626;
    color: #bdbdbd;
    cursor: pointer;
    font-size: 18px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    line-height: 1;
    transition: background-color 120ms ease, color 120ms ease;
  }
  .menu-btn:hover {
    background: #323232;
    color: #f2f2f2;
  }
  .menu-btn.active,
  .menu-btn:active {
    background: #3a3a3a;
    color: #f2f2f2;
  }

  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 999;
  }
  .panel {
    position: absolute;
    top: 40px;
    left: 0;
    z-index: 1001;
    width: 280px;
    max-height: 70vh;
    display: flex;
    flex-direction: column;
    background: rgba(20, 24, 32, 0.96);
    border: 1px solid #2a2f3a;
    border-radius: 8px;
    box-shadow: 0 10px 32px rgba(0, 0, 0, 0.45);
    padding: 8px;
    gap: 8px;
    color: #c5c7cd;
    font-size: 12px;
  }
  .section-title {
    text-transform: uppercase;
    letter-spacing: 0.06em;
    font-size: 10px;
    opacity: 0.5;
    padding: 0 4px;
  }
  .current {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 4px 6px;
    background: #181c24;
    border-radius: 4px;
  }
  .current .name {
    font-weight: 600;
    color: #e4e6eb;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .badge {
    font-size: 9px;
    padding: 1px 5px;
    border-radius: 3px;
    background: #2a2f3a;
    color: #aab1c0;
  }
  .badge.dirty { background: #4a3d1d; color: #f5d57a; }
  .badge.ok { background: #1d4a2c; color: #7af5a3; }

  .actions { display: grid; grid-template-columns: 1fr 1fr 1fr; gap: 4px; }
  .actions button {
    background: #262626;
    border: none;
    color: #bdbdbd;
    padding: 6px 0;
    border-radius: 4px;
    cursor: pointer;
    font-size: 11px;
    transition: background-color 120ms ease, color 120ms ease;
  }
  .actions button:hover { background: #323232; color: #ededed; }
  .actions button:active { background: #3a3a3a; color: #f2f2f2; }

  .legacy-btn {
    background: #262626;
    border: 0;
    color: #bdbdbd;
    padding: 6px 0;
    border-radius: 4px;
    cursor: pointer;
    font-size: 11px;
    text-align: center;
    transition: background-color 120ms ease, color 120ms ease;
  }
  .legacy-btn:hover { background: #323232; color: #ededed; }

  .list {
    flex: 1 1 auto;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .empty { padding: 12px 6px; text-align: center; opacity: 0.5; }
  .item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 4px;
    background: transparent;
    border: none;
    color: inherit;
    text-align: left;
    padding: 6px 8px;
    border-radius: 4px;
    cursor: pointer;
    font: inherit;
  }
  .item:hover { background: #2a2f3a; color: #fff; }
  .item.active { background: #3a3a3a; color: #f2f2f2; }
  .item .title {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .item .del {
    color: #888;
    cursor: pointer;
    padding: 0 4px;
  }
  .item .del:hover { color: #f14c4c; }
</style>
