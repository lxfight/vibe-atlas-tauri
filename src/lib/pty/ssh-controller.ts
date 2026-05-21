/**
 * SSH 连接握手控制器：
 *  - 启动时发送 ssh 命令到 PTY
 *  - 持续监听 PTY 输出，识别 host key / password 提示
 *  - host key prompt → 弹确认 → 写 yes\r 或 no\r
 *  - password prompt → 优先用 pendingPassword，否则尝试 keyring 中的密码，
 *    都没有则弹密码输入框（支持"保存密码"复选框）
 *  - 完成密码注入后停止干预，把控制权完全交回终端
 *
 * 翻译自旧 renderer.js:830-1378。
 */
import { api, type SshHost } from '$lib/bridge';
import { requestConfirm, requestPasswordInput } from '$lib/stores/dialog.svelte';
import { parseSshCommand } from '$lib/utils/ssh-parser';
import { refreshSshHosts } from '$lib/stores/ssh.svelte';

export interface SshConnectionInit {
  termId: string;
  hostId: string | null;
  hostName: string;
  command: string;
  pendingPassword?: string;
  allowSavePrompt?: boolean;
}

function stripAnsi(s: string): string {
  return s.replace(/\x1b\[[0-?]*[ -/]*[@-~]/g, '');
}

function isHostKeyPrompt(buf: string): boolean {
  const t = stripAnsi(buf).replace(/\r/g, '');
  return /are you sure you want to continue connecting.*\((?:yes\/no|yes\/no\/\[fingerprint\])\)\?\s*$/i.test(t);
}

function isPasswordPrompt(buf: string): boolean {
  const t = stripAnsi(buf).replace(/\r/g, '');
  return /(?:password|passphrase)(?:\s+for\s+[^:\n]+)?\s*:\s*$/i.test(t);
}

export interface SshController {
  /** 由 TerminalWindow 在 PTY ready 后调用，启动握手 */
  start(): void;
  /** 由 TerminalWindow 在 onTerminalData 时调用 */
  handleData(text: string): void;
  /** PTY 退出时调用，停止后续 prompt 识别 */
  finish(): void;
}

export function createSshController(init: SshConnectionInit): SshController {
  let buffer = '';
  let promptActive = false;
  let pendingPassword = init.pendingPassword || '';
  let savedPasswordTried = false;
  let passwordSubmitted = false;
  let finished = false;

  async function handleHostKey() {
    promptActive = true;
    try {
      const ok = await requestConfirm({
        title: '信任此 SSH 主机？',
        message: '该服务器尚未在 known_hosts 中。继续连接将信任其指纹。',
        confirmText: '信任并连接',
        cancelText: '中止',
      });
      await api.terminalInput(init.termId, ok ? 'yes\r' : 'no\r');
      buffer = '';
    } finally {
      promptActive = false;
    }
  }

  async function handlePassword() {
    promptActive = true;
    try {
      let password = '';

      if (pendingPassword) {
        password = pendingPassword;
        pendingPassword = '';
      } else if (init.hostId && !savedPasswordTried) {
        savedPasswordTried = true;
        try {
          password = (await api.sshGetPassword(init.hostId)) || '';
        } catch (e) {
          console.warn('[ssh] read saved password failed', e);
        }
      }

      let savedFromPrompt = false;
      if (!password) {
        const allowSave = init.allowSavePrompt !== false;
        const r = await requestPasswordInput({
          title: `SSH Password — ${init.hostName}`,
          message: '请输入远程主机密码',
          allowSave,
        });
        if (!r || !r.password) {
          // 用户放弃；写一个回车结束 prompt 让终端自行重试或退出
          await api.terminalInput(init.termId, '\r');
          buffer = '';
          return;
        }
        password = r.password;
        savedFromPrompt = r.save;
      }

      await api.terminalInput(init.termId, password + '\r');
      passwordSubmitted = true;
      buffer = '';

      if (savedFromPrompt) {
        try {
          await persistPassword(password);
        } catch (e) {
          console.warn('[ssh] save password failed', e);
        }
      }
    } finally {
      promptActive = false;
    }
  }

  async function persistPassword(password: string) {
    const parsed = parseSshCommand(init.command);
    const payload = {
      id: init.hostId ?? undefined,
      name: parsed?.host ? `${parsed.username ? `${parsed.username}@` : ''}${parsed.host}` : init.hostName,
      host: parsed?.host ?? '',
      port: parsed?.port ?? 22,
      username: parsed?.username ?? '',
      command: parsed ? '' : init.command,
      password,
      savePassword: true,
    };
    if (!payload.host && !payload.command) {
      console.warn('[ssh] cannot save password: no host/command detected');
      return;
    }
    const saved = await api.sshSave(payload);
    init.hostId = saved.id;
    await refreshSshHosts();
  }

  return {
    start() {
      // 给 shell 一点时间出 prompt，再发送命令
      setTimeout(() => {
        if (!finished) {
          api.terminalInput(init.termId, init.command + '\r').catch((e) => {
            console.warn('[ssh] start command failed', e);
          });
        }
      }, 100);
    },
    handleData(text: string) {
      if (finished || promptActive || passwordSubmitted) return;
      buffer = (buffer + text).slice(-1000);
      if (isHostKeyPrompt(buffer)) {
        void handleHostKey();
        return;
      }
      if (isPasswordPrompt(buffer)) {
        void handlePassword();
      }
    },
    finish() { finished = true; },
  };
}
