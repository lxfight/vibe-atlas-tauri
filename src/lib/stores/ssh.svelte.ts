/**
 * SSH 主机 store。
 */
import { api, type SshHost } from '$lib/bridge';

export const sshHosts = $state<SshHost[]>([]);

export async function refreshSshHosts() {
  try {
    const list = await api.sshList();
    sshHosts.splice(0, sshHosts.length, ...list);
  } catch (e) {
    console.warn('[ssh] list failed', e);
  }
}

export function findSshHost(id: string): SshHost | undefined {
  return sshHosts.find((h) => h.id === id);
}
