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
    width: 280px;
    max-height: 60vh;
    display: flex;
    flex-direction: column;
    background: rgba(20, 24, 32, 0.92);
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
  .actions { display: flex; gap: 4px; }
  .actions button {
    background: transparent;
    border: none;
    color: #c5c7cd;
    padding: 2px 8px;
    border-radius: 4px;
    cursor: pointer;
    font-size: 11px;
  }
  .actions button:hover { background: #2a2f3a; color: #fff; }
  .list {
    flex: 1 1 auto;
    overflow-y: auto;
    padding: 4px;
  }
  .empty { padding: 18px 10px; opacity: 0.5; text-align: center; }
  .item {
    display: block;
    width: 100%;
    background: transparent;
    border: none;
    color: inherit;
    text-align: left;
    padding: 6px 8px;
    border-radius: 4px;
    cursor: pointer;
    font: inherit;
  }
  .item:hover { background: #2a2f3a; }
  .meta {
    display: flex;
    align-items: center;
    gap: 8px;
    opacity: 0.55;
    font-size: 10px;
    margin-bottom: 2px;
  }
  .source { background: #2a2f3a; padding: 0 4px; border-radius: 2px; }
  .time { flex: 1; }
  .del {
    color: #888;
    cursor: pointer;
    padding: 0 4px;
  }
  .del:hover { color: #f14c4c; }
  .text {
    color: #e4e6eb;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
