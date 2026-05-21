/**
 * 当前工作区元信息 + 自动保存协调器。
 * App.svelte 在启动时注册 payloadBuilder，组件层只需调 notifyChange()。
 */
import { api, type WorkspaceSaveInput, type WorkspaceSummary } from '$lib/bridge';

export const UNTITLED = 'Untitled Workspace';

export const workspace = $state({
  id: null as string | null,
  name: UNTITLED,
  saving: false,
  dirty: false,
  lastSavedAt: null as string | null,
  list: [] as WorkspaceSummary[],
});

let payloadBuilder: (() => WorkspaceSaveInput) | null = null;
let autoSaveTimer: ReturnType<typeof setTimeout> | null = null;
const AUTO_SAVE_DELAY_MS = 1500;

export function setCurrentWorkspace(meta: { id?: string | null; name?: string }) {
  workspace.id = meta.id ?? null;
  workspace.name = meta.name?.trim() || UNTITLED;
  workspace.dirty = false;
}

export function markDirty() {
  workspace.dirty = true;
}

export function registerPayloadBuilder(builder: () => WorkspaceSaveInput) {
  payloadBuilder = builder;
}

export async function refreshList() {
  try {
    workspace.list = await api.workspaceList();
  } catch (e) {
    console.warn('[workspace] list failed', e);
  }
}

/** 通知工作区已变更：未保存过的不会自动保存，已保存过的 debounce 后自动写回 */
export function notifyChange() {
  markDirty();
  if (!workspace.id) return;
  if (autoSaveTimer) clearTimeout(autoSaveTimer);
  autoSaveTimer = setTimeout(async () => {
    autoSaveTimer = null;
    if (!payloadBuilder) return;
    await persistWorkspace(payloadBuilder());
  }, AUTO_SAVE_DELAY_MS);
}

export async function persistWorkspace(payload: WorkspaceSaveInput): Promise<WorkspaceSummary | null> {
  workspace.saving = true;
  try {
    const summary = await api.workspaceSave(payload);
    workspace.id = summary.id;
    workspace.name = summary.name;
    workspace.lastSavedAt = summary.updatedAt;
    workspace.dirty = false;
    await refreshList();
    return summary;
  } catch (e) {
    console.error('[workspace] save failed', e);
    return null;
  } finally {
    workspace.saving = false;
  }
}

/** 立刻保存（同步取消 debounce，用于显式 Save / Save As） */
export async function saveNow(nameOverride?: string, forceNewId = false): Promise<WorkspaceSummary | null> {
  if (autoSaveTimer) { clearTimeout(autoSaveTimer); autoSaveTimer = null; }
  if (!payloadBuilder) return null;
  const payload = payloadBuilder();
  if (nameOverride) payload.name = nameOverride;
  if (forceNewId) payload.id = undefined;
  return persistWorkspace(payload);
}
