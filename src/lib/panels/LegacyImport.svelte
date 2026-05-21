<script lang="ts">
  import { api, type LegacyAvailability, type LegacyImportResult } from '$lib/bridge';
  import { onMount } from 'svelte';

  interface Props {
    onClose: () => void;
    onImported?: () => void;
  }
  let { onClose, onImported }: Props = $props();

  let checking = $state(true);
  let importing = $state(false);
  let availability = $state<LegacyAvailability | null>(null);
  let result = $state<LegacyImportResult | null>(null);
  let error = $state<string | null>(null);

  onMount(async () => {
    try {
      availability = await api.legacyCheck();
    } catch (err) {
      error = String(err);
    } finally {
      checking = false;
    }
  });

  async function doImport() {
    if (!availability?.available) return;
    importing = true;
    error = null;
    try {
      result = await api.legacyImport();
      onImported?.();
    } catch (err) {
      error = String(err);
    } finally {
      importing = false;
    }
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="backdrop" onclick={onClose}></div>

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="panel" onclick={(e) => e.stopPropagation()}>
  <div class="header">
    <h2>导入旧版数据</h2>
    <button class="close-btn" type="button" onclick={onClose}>✕</button>
  </div>

  <div class="content">
    {#if checking}
      <div class="status">正在检测旧版数据...</div>
    {:else if error}
      <div class="error">{error}</div>
      <button type="button" onclick={onClose}>关闭</button>
    {:else if result}
      <div class="result">
        <div class="success">✓ 导入完成</div>
        <div class="stats">
          <div>工作区：导入 {result.workspacesImported} 个，跳过 {result.workspacesSkipped} 个</div>
          <div>SSH 主机：导入 {result.sshHostsImported} 个，跳过 {result.sshHostsSkipped} 个</div>
        </div>
        {#if result.sshHostsImported > 0}
          <div class="notice">
            注意：SSH 密码无法从旧版迁移（加密算法不兼容），请在 SSH 面板中重新输入密码。
          </div>
        {/if}
      </div>
      <button type="button" onclick={onClose}>完成</button>
    {:else if availability?.available}
      <div class="info">
        <div class="path">旧版数据路径：<code>{availability.sourcePath}</code></div>
        <div class="counts">
          <div>工作区：{availability.workspaceCount} 个</div>
          <div>SSH 主机：{availability.sshHostCount} 个</div>
        </div>
        <div class="notice">
          导入策略：
          <ul>
            <li>已存在的工作区和 SSH 主机将被跳过（不会覆盖）</li>
            <li>SSH 密码无法迁移，需要重新输入</li>
          </ul>
        </div>
      </div>
      <div class="actions">
        <button type="button" onclick={doImport} disabled={importing}>
          {importing ? '导入中...' : '开始导入'}
        </button>
        <button type="button" onclick={onClose} disabled={importing}>取消</button>
      </div>
    {:else}
      <div class="empty">未检测到旧版数据</div>
      <button type="button" onclick={onClose}>关闭</button>
    {/if}
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.5);
    z-index: 1000;
  }

  .panel {
    position: fixed;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    background: #1e1e1e;
    border: 1px solid #444;
    border-radius: 8px;
    width: 90%;
    max-width: 560px;
    max-height: 80vh;
    overflow: auto;
    z-index: 1001;
    box-shadow: 0 8px 32px rgba(0, 0, 0, 0.6);
  }

  .header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 16px 20px;
    border-bottom: 1px solid #333;
  }

  h2 {
    margin: 0;
    font-size: 18px;
    font-weight: 600;
    color: #e0e0e0;
  }

  .close-btn {
    background: none;
    border: none;
    color: #999;
    font-size: 20px;
    cursor: pointer;
    padding: 4px 8px;
  }

  .close-btn:hover {
    color: #fff;
  }

  .content {
    padding: 20px;
  }

  .status,
  .empty {
    text-align: center;
    color: #999;
    padding: 40px 20px;
  }

  .error {
    color: #ff6b6b;
    background: rgba(255, 107, 107, 0.1);
    padding: 12px;
    border-radius: 4px;
    margin-bottom: 16px;
    word-break: break-word;
  }

  .result {
    margin-bottom: 20px;
  }

  .success {
    color: #51cf66;
    font-size: 16px;
    font-weight: 600;
    margin-bottom: 16px;
  }

  .stats {
    background: #2a2a2a;
    padding: 12px;
    border-radius: 4px;
    margin-bottom: 12px;
  }

  .stats > div {
    color: #ccc;
    margin: 4px 0;
  }

  .info {
    margin-bottom: 20px;
  }

  .path {
    margin-bottom: 16px;
    color: #ccc;
  }

  code {
    background: #2a2a2a;
    padding: 2px 6px;
    border-radius: 3px;
    font-size: 13px;
    color: #a8dadc;
    word-break: break-all;
  }

  .counts {
    background: #2a2a2a;
    padding: 12px;
    border-radius: 4px;
    margin-bottom: 12px;
  }

  .counts > div {
    color: #ccc;
    margin: 4px 0;
  }

  .notice {
    background: rgba(255, 193, 7, 0.1);
    border-left: 3px solid #ffc107;
    padding: 12px;
    border-radius: 4px;
    color: #ffc107;
    font-size: 14px;
    line-height: 1.5;
  }

  .notice ul {
    margin: 8px 0 0 0;
    padding-left: 20px;
  }

  .notice li {
    margin: 4px 0;
  }

  .actions {
    display: flex;
    gap: 12px;
    justify-content: flex-end;
  }

  button {
    padding: 8px 16px;
    border: 1px solid #444;
    border-radius: 4px;
    background: #2a2a2a;
    color: #e0e0e0;
    cursor: pointer;
    font-size: 14px;
    transition: all 0.2s;
  }

  button:hover:not(:disabled) {
    background: #333;
    border-color: #555;
  }

  button:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  button[type='button']:first-child {
    background: #1971c2;
    border-color: #1971c2;
  }

  button[type='button']:first-child:hover:not(:disabled) {
    background: #1864ab;
  }
</style>
