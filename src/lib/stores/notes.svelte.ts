/**
 * 便签 store：CRUD + z-index 置顶。
 */
import type { NoteData } from '$lib/bridge';

export interface NoteView {
  id: number;
  text: string;
  left: number;
  top: number;
  width: number;
  height: number;
  color: string;
  fontSize: number;
  zIndex: number;
}

export const notes = $state<NoteView[]>([]);

let seq = 0;
let topZ = 5;

export const DEFAULT_NOTE_WIDTH = 220;
export const DEFAULT_NOTE_HEIGHT = 140;
export const DEFAULT_NOTE_COLOR = '#ffffff';
export const DEFAULT_NOTE_FONT_SIZE = 16;
export const MIN_NOTE_WIDTH = 120;
export const MIN_NOTE_HEIGHT = 80;

export function addNote(left: number, top: number, init: Partial<NoteView> = {}): NoteView {
  const n: NoteView = {
    id: ++seq,
    left,
    top,
    text: init.text ?? '',
    width: Math.max(MIN_NOTE_WIDTH, init.width ?? DEFAULT_NOTE_WIDTH),
    height: Math.max(MIN_NOTE_HEIGHT, init.height ?? DEFAULT_NOTE_HEIGHT),
    color: init.color ?? DEFAULT_NOTE_COLOR,
    fontSize: Math.min(64, Math.max(12, init.fontSize ?? DEFAULT_NOTE_FONT_SIZE)),
    zIndex: init.zIndex ?? ++topZ,
  };
  notes.push(n);
  return n;
}

export function removeNote(id: number) {
  const i = notes.findIndex((n) => n.id === id);
  if (i >= 0) notes.splice(i, 1);
}

export function moveNote(id: number, left: number, top: number) {
  const n = notes.find((x) => x.id === id);
  if (n) {
    n.left = left;
    n.top = top;
  }
}

export function resizeNote(id: number, width: number, height: number) {
  const n = notes.find((x) => x.id === id);
  if (n) {
    n.width = Math.max(MIN_NOTE_WIDTH, width);
    n.height = Math.max(MIN_NOTE_HEIGHT, height);
  }
}

export function setNoteText(id: number, text: string) {
  const n = notes.find((x) => x.id === id);
  if (n) n.text = text;
}

export function bringNoteToFront(id: number) {
  const n = notes.find((x) => x.id === id);
  if (n) n.zIndex = ++topZ;
}

export function resetNotes(initial: NoteData[] = []) {
  notes.splice(0, notes.length);
  seq = 0;
  topZ = 5;
  for (const n of initial) {
    seq += 1;
    topZ = Math.max(topZ, n.zIndex || 5);
    notes.push({
      id: seq,
      left: n.left,
      top: n.top,
      text: n.text,
      width: Math.max(MIN_NOTE_WIDTH, n.width),
      height: Math.max(MIN_NOTE_HEIGHT, n.height || DEFAULT_NOTE_HEIGHT),
      color: n.color || DEFAULT_NOTE_COLOR,
      fontSize: Math.min(64, Math.max(12, n.fontSize || DEFAULT_NOTE_FONT_SIZE)),
      zIndex: n.zIndex || 5,
    });
  }
}

export function serializeNotes(): NoteData[] {
  return notes.map((n) => ({
    text: n.text,
    left: n.left,
    top: n.top,
    width: n.width,
    height: n.height,
    color: n.color,
    fontSize: n.fontSize,
    zIndex: n.zIndex,
  }));
}
