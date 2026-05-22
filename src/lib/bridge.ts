/**
 * Tauri IPC 薄封装：command + event。
 * 命名风格与后端 #[tauri::command] snake_case 对齐。
 */
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

export interface TerminalCreateOptions {
  cols?: number;
  rows?: number;
  cwd?: string;
  command?: string;
}

export interface TerminalCreated {
  id: string;
  shell: string;
}

export interface TerminalDataEvent {
  id: string;
  data: number[]; // serde Vec<u8> => JSON 数字数组
}

export interface TerminalExitEvent {
  id: string;
  exitCode: number;
}

export interface TerminalStatusEvent {
  id: string;
  status: 'idle' | 'running' | 'exited';
}

// ---- Workspace types ----
export interface WorkspaceSummary {
  id: string;
  name: string;
  createdAt: string | null;
  updatedAt: string | null;
}

export interface ViewportData {
  panX: number;
  panY: number;
  scale: number;
}

export interface WindowData {
  title: string;
  left: number;
  top: number;
  width: number;
  height: number;
  history: string;
}

export interface NoteData {
  text: string;
  left: number;
  top: number;
  width: number;
  height: number;
  color: string;
  fontSize: number;
  zIndex: number;
}

export interface ClipboardEntryData {
  text: string;
  source: string;
  createdAt: number;
}

export interface WorkspaceData {
  id: string;
  name: string;
  createdAt: string | null;
  updatedAt: string | null;
  viewport: ViewportData;
  windows: WindowData[];
  notes: NoteData[];
  clipboardEntries: ClipboardEntryData[];
}

export interface WorkspaceSaveInput {
  id?: string;
  name: string;
  viewport: ViewportData;
  windows: WindowData[];
  notes: NoteData[];
  clipboardEntries: ClipboardEntryData[];
}

// ---- SSH types ----
export interface SshHost {
  id: string;
  name: string;
  host: string;
  port: number;
  username: string;
  command: string;
  hasPassword: boolean;
  legacyEncrypted: boolean;
  updatedAt: string | null;
}

export interface SshSaveInput {
  id?: string;
  name?: string;
  host: string;
  port: number;
  username: string;
  command?: string;
  password?: string;
  savePassword: boolean;
}

// ---- Legacy import types ----
export interface LegacyAvailability {
  available: boolean;
  workspaceCount: number;
  sshHostCount: number;
  sourcePath: string;
}

export interface LegacyImportResult {
  workspacesImported: number;
  workspacesSkipped: number;
  sshHostsImported: number;
  sshHostsSkipped: number;
}

export const api = {
  ping: () => invoke<string>('ping'),

  terminalCreate: (opts: TerminalCreateOptions = {}) =>
    invoke<TerminalCreated>('terminal_create', { options: opts }),
  terminalInput: (id: string, data: string) =>
    invoke<void>('terminal_input', { id, data }),
  terminalResize: (id: string, cols: number, rows: number) =>
    invoke<void>('terminal_resize', { id, cols, rows }),
  terminalClose: (id: string) =>
    invoke<void>('terminal_close', { id }),

  workspaceList: () => invoke<WorkspaceSummary[]>('workspace_list'),
  workspaceLoad: (id: string) => invoke<WorkspaceData>('workspace_load', { id }),
  workspaceSave: (workspace: WorkspaceSaveInput) =>
    invoke<WorkspaceSummary>('workspace_save', { workspace }),
  workspaceLastOpened: () => invoke<string | null>('workspace_last_opened'),
  workspaceDelete: (id: string) => invoke<void>('workspace_delete', { id }),

  sshList: () => invoke<SshHost[]>('ssh_list'),
  sshSave: (host: SshSaveInput) => invoke<SshHost>('ssh_save', { host }),
  sshDelete: (id: string) => invoke<void>('ssh_delete', { id }),
  sshGetPassword: (id: string) => invoke<string>('ssh_get_password', { id }),

  legacyCheck: () => invoke<LegacyAvailability>('legacy_check'),
  legacyImport: () => invoke<LegacyImportResult>('legacy_import'),
};

export const events = {
  onTerminalData: (cb: (e: TerminalDataEvent) => void): Promise<UnlistenFn> =>
    listen<TerminalDataEvent>('terminal:data', (e) => cb(e.payload)),

  onTerminalExit: (cb: (e: TerminalExitEvent) => void): Promise<UnlistenFn> =>
    listen<TerminalExitEvent>('terminal:exit', (e) => cb(e.payload)),

  onTerminalStatus: (cb: (e: TerminalStatusEvent) => void): Promise<UnlistenFn> =>
    listen<TerminalStatusEvent>('terminal:status', (e) => cb(e.payload)),
};
