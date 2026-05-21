/**
 * 剪贴板历史 store。
 * - 上限 100 条，新条目置顶；同文本视为重复（移到顶部，不新增）
 * - 监听 document 'copy' 事件，自动捕获 App 内复制
 */
import type { ClipboardEntryData } from '$lib/bridge';

export interface ClipboardEntryView {
  id: number;
  text: string;
  source: string;
  createdAt: number;
}

export const clipboard = $state<ClipboardEntryView[]>([]);
export const MAX_CLIPBOARD_ENTRIES = 100;

let seq = 0;

export function recordClipboardText(text: string, source = 'App') {
  const trimmed = text?.trim() ?? '';
  if (!trimmed) return;
  // 去重：若已存在同文本，移到顶部
  const existing = clipboard.findIndex((c) => c.text === text);
  if (existing >= 0) {
    const [item] = clipboard.splice(existing, 1);
    item.createdAt = Date.now();
    item.source = source;
    clipboard.unshift(item);
    return;
  }
  clipboard.unshift({
    id: ++seq,
    text,
    source,
    createdAt: Date.now(),
  });
  if (clipboard.length > MAX_CLIPBOARD_ENTRIES) {
    clipboard.length = MAX_CLIPBOARD_ENTRIES;
  }
}

export function clearClipboard() {
  clipboard.length = 0;
}

export function removeClipboardEntry(id: number) {
  const i = clipboard.findIndex((c) => c.id === id);
  if (i >= 0) clipboard.splice(i, 1);
}

export function resetClipboard(initial: ClipboardEntryData[] = []) {
  clipboard.length = 0;
  seq = 0;
  for (const c of initial) {
    if (!c.text?.trim()) continue;
    clipboard.push({
      id: ++seq,
      text: c.text,
      source: c.source || 'App',
      createdAt: c.createdAt || Date.now(),
    });
  }
}

export function serializeClipboard(): ClipboardEntryData[] {
  return clipboard.slice(0, MAX_CLIPBOARD_ENTRIES).map((c) => ({
    text: c.text,
    source: c.source,
    createdAt: c.createdAt,
  }));
}
