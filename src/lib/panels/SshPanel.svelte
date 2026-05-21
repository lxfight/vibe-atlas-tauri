<script lang="ts">
  import { onMount } from 'svelte';
  import { api, type SshHost, type SshSaveInput } from '$lib/bridge';
  import { refreshSshHosts, sshHosts } from '$lib/stores/ssh.svelte';
  import { requestConfirm } from '$lib/stores/dialog.svelte';
  import { buildSshCommand, normalizeSshCommand, parseSshCommand } from '$lib/utils/ssh-parser';

  interface Props {
    onConnect: (init: { hostId: string | null; hostName: string; command: string; pendingPassword?: string }) => void;
    onHide?: () => void;
  }
  let { onConnect, onHide }: Props = $props();

  let directCmd = $state('');
  let formOpen = $state(false);
  let editingId = $state<string | null>(null);

  // 表单字段
  let f = $state({ name: '', host: '', port: 22, username: '', password: '', savePassword: false, command: '' });
  let saving = $state(false);
  let formError = $state('');

  onMount(() => { refreshSshHosts(); });

  function resetForm() {
    f.name = ''; f.host = ''; f.port = 22; f.username = '';
    f.password = ''; f.savePassword = false; f.command = '';
    editingId = null; formError = '';
  }

  function openNew() {
    resetForm();
    formOpen = true;
  }

  function openEdit(h: SshHost) {
    f.name = h.name; f.host = h.host; f.port = h.port; f.username = h.username;
    f.password = ''; f.savePassword = false; f.command = h.command;
    editingId = h.id; formError = ''; formOpen = true;
  }

  function closeForm() { formOpen = false; resetForm(); }

  async function saveForm(connectAfter = false): Promise<SshHost | null> {
    formError = '';
    try {
      const payload: SshSaveInput = {
        id: editingId ?? undefined,
        name: f.name.trim() || undefined,
        host: f.host.trim(),
        port: Number(f.port) || 22,
        username: f.username.trim(),
        command: f.command.trim(),
        password: f.password || undefined,
        savePassword: f.savePassword,
      };
      saving = true;
      const saved = await api.sshSave(payload);
      await refreshSshHosts();
      const pendingPwd = f.password || undefined;
      closeForm();
      if (connectAfter) {
        runConnect(saved, pendingPwd);
      }
      return saved;
    } catch (e) {
      formError = String((e as Error)?.message || e);
      return null;
    } finally {
      saving = false;
    }
  }

  function runConnect(h: SshHost, pendingPwd?: string) {
    const command = buildSshCommand(h);
    if (!command) { alert('Host 或 SSH 命令不能为空'); return; }
    onConnect({
      hostId: h.id,
      hostName: h.name || h.host || 'SSH',
      command,
      pendingPassword: pendingPwd,
    });
  }

  function runDirect() {
    const raw = directCmd.trim();
    if (!raw) return;
    let cmd: string;
    try { cmd = normalizeSshCommand(raw); } catch (e) { alert(String((e as Error)?.message || e)); return; }
    const parsed = parseSshCommand(cmd);
    onConnect({
      hostId: null,
      hostName: parsed?.host || 'SSH',
      command: cmd,
    });
    directCmd = '';
  }

  async function deleteHost(h: SshHost) {
    const ok = await requestConfirm({
      title: `删除 ${h.name}？`,
      message: '会同时移除系统钥匙串中保存的密码。',
      confirmText: '删除',
    });
    if (!ok) return;
    try {
      await api.sshDelete(h.id);
      await refreshSshHosts();
    } catch (e) { console.warn('[ssh] delete', e); }
  }

  function detail(h: SshHost) {
    const u = h.username ? `${h.username}@` : '';
    const port = h.port && h.port !== 22 ? `:${h.port}` : '';
    return `${u}${h.host}${port}`;
  }
</script>

<aside class="ssh-panel" aria-label="SSH 主机">
  <header>
    <div>
      <div class="title">SSH Servers</div>
      <div class="count">{sshHosts.length} hosts</div>
    </div>
    <button type="button" onclick={() => onHide?.()} title="隐藏">Hide</button>
  </header>

  <div class="direct">
    <input
      type="text"
      placeholder="ssh user@host -p 22"
      autocomplete="off"
      spellcheck="false"
      bind:value={directCmd}
      onkeydown={(e) => { if (e.key === 'Enter') runDirect(); }}
    />
    <button type="button" onclick={runDirect}>Connect</button>
  </div>

  {#if !formOpen}
    <button class="new-host" type="button" onclick={openNew}>+ New Host</button>
  {:else}
    <form
      class="host-form"
      onsubmit={(e) => { e.preventDefault(); saveForm(false); }}
    >
      <input type="text" placeholder="名称（可选）" bind:value={f.name} />
      <input type="text" placeholder="IP / host" bind:value={f.host} />
      <div class="row">
        <input type="number" min="1" max="65535" placeholder="22" bind:value={f.port} />
        <input type="text" placeholder="username" bind:value={f.username} />
      </div>
      <input type="password" placeholder="password" autocomplete="new-password" bind:value={f.password} />
      <label class="check">
        <input type="checkbox" bind:checked={f.savePassword} />
        <span>保存密码到系统钥匙串</span>
      </label>
      <input type="text" placeholder="可选：自定义 ssh 命令" bind:value={f.command} />
      {#if formError}<div class="err">{formError}</div>{/if}
      <div class="actions">
        <button type="submit" disabled={saving}>保存</button>
        <button type="button" disabled={saving} onclick={() => saveForm(true)}>保存并连接</button>
        <button type="button" onclick={closeForm}>取消</button>
      </div>
    </form>
  {/if}

  <div class="list">
    {#if sshHosts.length === 0}
      <div class="empty">还没有 SSH 主机</div>
    {/if}
    {#each sshHosts as h (h.id)}
      <div class="item">
        <button class="item-main" type="button" onclick={() => runConnect(h)} title="点击连接">
          <div class="row1">
            <span class="name">{h.name}</span>
            {#if h.hasPassword}<span class="badge ok">key</span>{/if}
            {#if h.legacyEncrypted}<span class="badge warn">legacy</span>{/if}
          </div>
          <div class="row2">{detail(h)}</div>
        </button>
        <div class="row-actions">
          <button type="button" onclick={() => openEdit(h)} title="编辑">✎</button>
          <button type="button" onclick={() => deleteHost(h)} title="删除">×</button>
        </div>
      </div>
    {/each}
  </div>
</aside>

<style>
  .ssh-panel {
    width: 320px;
    max-height: 70vh;
    display: flex;
    flex-direction: column;
    background: rgba(20, 24, 32, 0.95);
    border: 1px solid #2a2f3a;
    border-radius: 8px;
    box-shadow: 0 6px 18px rgba(0, 0, 0, 0.4);
    overflow: hidden;
    color: #c5c7cd;
    font-size: 12px;
  }
  header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    padding: 8px 10px;
    border-bottom: 1px solid #2a2f3a;
  }
  .title { font-weight: 600; color: #e4e6eb; }
  .count { font-size: 10px; opacity: 0.5; }
  header button {
    background: transparent;
    border: none;
    color: #c5c7cd;
    padding: 2px 8px;
    border-radius: 4px;
    cursor: pointer;
    font-size: 11px;
  }
  header button:hover { background: #2a2f3a; color: #fff; }

  .direct {
    display: flex;
    gap: 4px;
    padding: 8px 10px;
    border-bottom: 1px solid #2a2f3a;
  }
  .direct input {
    flex: 1;
    background: #11141a;
    border: 1px solid #2a2f3a;
    color: #fff;
    padding: 6px 8px;
    border-radius: 4px;
    outline: none;
    font: inherit;
  }
  .direct button {
    background: #2472c8;
    border: none;
    color: #fff;
    padding: 6px 12px;
    border-radius: 4px;
    cursor: pointer;
    font-size: 12px;
  }
  .direct button:hover { background: #3b8eea; }

  .new-host {
    margin: 8px 10px 0;
    background: transparent;
    border: 1px dashed #2a2f3a;
    color: #c5c7cd;
    padding: 6px;
    border-radius: 4px;
    cursor: pointer;
    font: inherit;
  }
  .new-host:hover { background: #181c24; color: #fff; }

  .host-form {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px 10px;
    border-bottom: 1px solid #2a2f3a;
  }
  .host-form input[type='text'],
  .host-form input[type='password'],
  .host-form input[type='number'] {
    background: #11141a;
    border: 1px solid #2a2f3a;
    color: #fff;
    padding: 6px 8px;
    border-radius: 4px;
    outline: none;
    font: inherit;
  }
  .host-form input:focus { border-color: #3b8eea; }
  .row { display: grid; grid-template-columns: 80px 1fr; gap: 6px; }
  .check {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 11px;
    opacity: 0.85;
    cursor: pointer;
  }
  .err { color: #f5a8a8; font-size: 11px; }
  .actions { display: flex; gap: 6px; }
  .actions button {
    flex: 1;
    background: #2a2f3a;
    border: none;
    color: #fff;
    padding: 6px;
    border-radius: 4px;
    cursor: pointer;
    font-size: 11px;
  }
  .actions button:first-child { background: #2472c8; }
  .actions button:first-child:hover { background: #3b8eea; }
  .actions button:hover { background: #353c4a; }

  .list {
    flex: 1 1 auto;
    overflow-y: auto;
    padding: 4px;
  }
  .empty { padding: 16px 10px; opacity: 0.5; text-align: center; }
  .item {
    display: flex;
    align-items: stretch;
    gap: 2px;
    padding: 0;
    margin-bottom: 4px;
    border-radius: 4px;
  }
  .item:hover { background: #181c24; }
  .item-main {
    flex: 1;
    background: transparent;
    border: none;
    color: inherit;
    text-align: left;
    padding: 6px 8px;
    cursor: pointer;
    font: inherit;
    display: flex;
    flex-direction: column;
    gap: 2px;
    border-radius: 4px;
  }
  .row1 { display: flex; align-items: center; gap: 6px; }
  .name { font-weight: 600; color: #e4e6eb; }
  .row2 { opacity: 0.6; font-size: 11px; }
  .badge {
    font-size: 9px;
    padding: 0 4px;
    border-radius: 2px;
  }
  .badge.ok { background: #1d4a2c; color: #7af5a3; }
  .badge.warn { background: #4a3d1d; color: #f5d57a; }

  .row-actions {
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 2px;
    padding: 4px;
  }
  .row-actions button {
    background: transparent;
    border: none;
    color: #888;
    width: 24px;
    height: 22px;
    border-radius: 3px;
    cursor: pointer;
    font-size: 12px;
  }
  .row-actions button:hover { background: #2a2f3a; color: #fff; }
</style>
