/**
 * 画布上的窗口集合（M3 仅 terminal；M4 起 Note 走独立 notes store）。
 */
import {
  TERM_DEFAULT_HEIGHT,
  TERM_DEFAULT_WIDTH,
  TERM_MIN_HEIGHT,
  TERM_MIN_WIDTH,
} from '$lib/constants';
import type { WindowData } from '$lib/bridge';
import { getTerminalHistory } from './serializers';

export type WindowKind = 'terminal';

export interface SshAttachInit {
  hostId: string | null;
  hostName: string;
  command: string;
  pendingPassword?: string;
}

export interface WindowView {
  id: number;
  kind: WindowKind;
  left: number;
  top: number;
  width: number;
  height: number;
  zIndex: number;
  title?: string;
}

export const windows = $state<WindowView[]>([]);

let seq = 0;
let topZ = 10;

const initialHistories = new Map<number, string>();
const sshInits = new Map<number, SshAttachInit>();

export interface AddTerminalOptions {
  title?: string;
  initialHistory?: string;
  ssh?: SshAttachInit;
}

export function addTerminalAt(
  left: number,
  top: number,
  width: number = TERM_DEFAULT_WIDTH,
  height: number = TERM_DEFAULT_HEIGHT,
  opts: AddTerminalOptions = {},
): WindowView {
  const id = ++seq;
  if (opts.initialHistory) initialHistories.set(id, opts.initialHistory);
  if (opts.ssh) sshInits.set(id, opts.ssh);
  const w: WindowView = {
    id,
    kind: 'terminal',
    left,
    top,
    width: Math.max(TERM_MIN_WIDTH, width),
    height: Math.max(TERM_MIN_HEIGHT, height),
    zIndex: ++topZ,
    title: opts.title,
  };
  windows.push(w);
  return w;
}

export function takeInitialHistory(id: number): string {
  const h = initialHistories.get(id) ?? '';
  initialHistories.delete(id);
  return h;
}

export function takeSshInit(id: number): SshAttachInit | null {
  const v = sshInits.get(id);
  sshInits.delete(id);
  return v ?? null;
}

export function bringToFront(id: number) {
  const w = windows.find((x) => x.id === id);
  if (w) w.zIndex = ++topZ;
}

export function removeWindow(id: number) {
  const idx = windows.findIndex((w) => w.id === id);
  if (idx >= 0) windows.splice(idx, 1);
  initialHistories.delete(id);
  sshInits.delete(id);
}

export function moveWindow(id: number, left: number, top: number) {
  const w = windows.find((x) => x.id === id);
  if (w) {
    w.left = left;
    w.top = top;
  }
}

export function resizeWindow(id: number, width: number, height: number) {
  const w = windows.find((x) => x.id === id);
  if (w) {
    w.width = Math.max(TERM_MIN_WIDTH, width);
    w.height = Math.max(TERM_MIN_HEIGHT, height);
  }
}

export function setWindowTitle(id: number, title: string) {
  const w = windows.find((x) => x.id === id);
  if (w) w.title = title;
}

export function resetWindows() {
  windows.splice(0, windows.length);
  seq = 0;
  topZ = 10;
  initialHistories.clear();
  sshInits.clear();
}

export function serializeWindows(): WindowData[] {
  return windows.map((w) => ({
    title: w.title ?? '',
    left: w.left,
    top: w.top,
    width: w.width,
    height: w.height,
    history: getTerminalHistory(w.id),
  }));
}
