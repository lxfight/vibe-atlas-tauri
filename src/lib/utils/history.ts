/**
 * 终端历史长度限制与损坏 OSC 颜色查询序列的恢复。
 * 翻译自旧 renderer/history.js。
 *
 * 旧 xterm 在某些 shell 下会回写 OSC 10/11 颜色查询答复，
 * 这些 ANSI 序列被持久化为字符串后再 replay 会出现奇怪的 prompt。
 * 这里识别并截到损坏点之前的最后一个换行。
 */
const MAX_TERMINAL_HISTORY = 200_000;

export function trimHistory(history: string): string {
  return history.length > MAX_TERMINAL_HISTORY
    ? history.slice(-MAX_TERMINAL_HISTORY)
    : history;
}

function isCorruptedTerminalHistory(history: string): boolean {
  if (!history) return false;
  const oscColorSequenceCount = (history.match(/\u001b\](?:10|11);/g) || []).length;
  const brokenOscFragmentCount =
    (history.match(/(?:^|[\s\\])\](?:10|11);rgb:[0-9a-f]{4}\/[0-9a-f]{4}\/[0-9a-f]{4}/gi) || [])
      .length;
  const rgbTripletCount =
    (history.match(/rgb:[0-9a-f]{4}\/[0-9a-f]{4}\/[0-9a-f]{4}/gi) || []).length;

  if (oscColorSequenceCount >= 2) return true;
  if (brokenOscFragmentCount >= 1) return true;
  if (rgbTripletCount >= 3 && /(?:\]10;|\]11;|\\\]10;|\\\]11;)/i.test(history)) return true;
  return false;
}

function getCorruptedHistoryStart(history: string): number {
  if (!history) return -1;
  const patterns: RegExp[] = [
    /\u001b\](?:10|11);/g,
    /(?:^|[\s\\])\](?:10|11);rgb:[0-9a-f]{4}\/[0-9a-f]{4}\/[0-9a-f]{4}/gi,
    /(?:\\\]10;|\\\]11;|\]10;|\]11;)rgb:[0-9a-f]{4}\/[0-9a-f]{4}\/[0-9a-f]{4}/gi,
  ];

  let earliest = -1;
  for (const pattern of patterns) {
    pattern.lastIndex = 0;
    const m = pattern.exec(history);
    if (!m) continue;
    const offset =
      m[0].startsWith(' ') || m[0].startsWith('\\') ? m.index + 1 : m.index;
    if (earliest === -1 || offset < earliest) earliest = offset;
  }
  return earliest;
}

export function getRecoverableTerminalHistory(history: string): string {
  const text = trimHistory(history);
  if (!text) return '';
  if (!isCorruptedTerminalHistory(text)) return text;

  const start = getCorruptedHistoryStart(text);
  if (start <= 0) return '';

  const candidate = text.slice(0, start);
  const lastNewline = candidate.lastIndexOf('\n');
  if (lastNewline === -1) return '';
  return candidate.slice(0, lastNewline).trimEnd();
}
