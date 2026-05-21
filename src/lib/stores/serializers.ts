/**
 * 终端 history provider 注册中心。
 * 序列化工作区时通过 id 查回调取最新 history 字符串，避免把高频更新写进响应式 store。
 */
type HistoryProvider = () => string;

const providers = new Map<number, HistoryProvider>();

export function registerHistoryProvider(id: number, fn: HistoryProvider) {
  providers.set(id, fn);
}

export function unregisterHistoryProvider(id: number) {
  providers.delete(id);
}

export function getTerminalHistory(id: number): string {
  return providers.get(id)?.() ?? '';
}
