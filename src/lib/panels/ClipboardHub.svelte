<script lang="ts">
  import {
    clearClipboard,
    clipboard,
    recordClipboardText,
    removeClipboardEntry,
  } from '$lib/stores/clipboard.svelte';
  import { notifyChange } from '$lib/stores/workspace.svelte';
  import { writeText } from '@tauri-apps/plugin-clipboard-manager';

  interface Props {
    onHide?: () => void;
  }
  let { onHide }: Props = $props();

  function fmtTime(ts: number) {
    const d = new Date(ts);
    const now = new Date();
    const sameDay =
      d.getFullYear() === now.getFullYear() &&
      d.getMonth() === now.getMonth() &&
      d.getDate() === now.getDate();
    const pad = (n: number) => String(n).padStart(2, '0');
    if (sameDay) return `${pad(d.getHours())}:${pad(d.getMinutes())}`;
    return `${d.getMonth() + 1}/${d.getDate()} ${pad(d.getHours())}:${pad(d.getMinutes())}`;
  }

  function preview(text: string) {
    const oneLine = text.replace(/\s+/g, ' ').trim();
    return oneLine.length > 120 ? oneLine.slice(0, 120) + '…' : oneLine;
  }

  async function copyEntry(text: string) {
    try {
      await writeText(text);
      recordClipboardText(text, 'App');
      notifyChange();
    } catch (e) {
      console.warn('[clipboard] write failed', e);
    }
  }

  function deleteEntry(id: number) {
    removeClipboardEntry(id);
    notifyChange();
  }

  function clearAll() {
    clearClipboard();
    notifyChange();
  }
</script>

<aside class="clipboard-hub" aria-label="剪贴板历史">
  <header>
    <div>
      <div class="title">Clipboard</div>
      <div class="count">{clipboard.length} 项</div>
    </div>
    <div class="actions">
      <button type="button" onclick={clearAll} title="清空记录">Clear</button>
      <button type="button" onclick={() => onHide?.()} title="隐藏">Hide</button>
    </div>
  </header>
  <div class="list">
    {#if clipboard.length === 0}
      <div class="empty">在 Vibe Atlas 中复制后会出现在这里</div>
    {/if}
    {#each clipboard as c (c.id)}
      <button class="item" type="button" onclick={() => copyEntry(c.text)} title="点击复制">
        <div class="meta">
          <span class="source">{c.source}</span>
          <span class="time">{fmtTime(c.createdAt)}</span>
          <span class="del" role="button" tabindex="0"
            onclick={(e) => { e.stopPropagation(); deleteEntry(c.id); }}
            onkeydown={(e) => { if (e.key === 'Enter') { e.stopPropagation(); deleteEntry(c.id); } }}
          >×</span>
        </div>
        <div class="text">{preview(c.text)}</div>
      </button>
    {/each}
  </div>
</aside>

<style>
  .clipboard-hub {
    width: 300px;
    height: 320px;
    max-height: calc(100vh - 190px);
    min-height: 180px;
    display: flex;
    flex-direction: column;
    background: rgba(20, 20, 20, 0.94);
    border-radius: 8px;
    box-shadow: 0 10px 28px rgba(0, 0, 0, 0.28);
    overflow: hidden;
    color: #ffffff;
    font-size: 12px;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 10px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
  }
  .title {
    font-weight: 650;
    font-size: 13px;
    line-height: 1.2;
    color: #ffffff;
  }
  .count {
    margin-top: 2px;
    font-size: 11px;
    line-height: 1.2;
    color: rgba(255, 255, 255, 0.46);
    font-family: ui-monospace, Consolas, monospace;
  }
  .actions {
    display: inline-flex;
    gap: 6px;
  }
  .actions button {
    height: 28px;
    border: 0;
    border-radius: 6px;
    padding: 0 10px;
    background: #262626;
    color: #d8d8d8;
    cursor: pointer;
    font-size: 11px;
  }
  .actions button:hover {
    background: #323232;
    color: #ffffff;
  }
  .list {
    flex: 1 1 auto;
    overflow-y: auto;
    padding: 6px;
  }
  .empty {
    padding: 18px 10px;
    opacity: 0.5;
    text-align: center;
    color: rgba(255, 255, 255, 0.46);
  }
  .item {
    display: block;
    width: 100%;
    border: 0;
    border-radius: 6px;
    padding: 8px;
    margin: 0 0 6px;
    background: #262626;
    color: #ffffff;
    text-align: left;
    cursor: pointer;
    font: inherit;
  }
  .item:hover {
    background: #303030;
  }
  .meta {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    margin-bottom: 5px;
    color: rgba(255, 255, 255, 0.48);
    font-size: 10px;
    line-height: 1.2;
    font-family: ui-monospace, Consolas, monospace;
  }
  .source {
    color: rgba(255, 255, 255, 0.58);
  }
  .time {
    flex: 1;
  }
  .del {
    color: rgba(255, 255, 255, 0.38);
    cursor: pointer;
    padding: 0 4px;
    font-size: 16px;
    line-height: 1;
  }
  .del:hover {
    color: #ff6b6b;
  }
  .text {
    color: rgba(255, 255, 255, 0.88);
    font-size: 12px;
    line-height: 1.35;
    word-break: break-word;
  }
</style>
