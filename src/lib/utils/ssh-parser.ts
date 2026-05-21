/**
 * SSH 命令字符串解析与构造。翻译自旧 renderer.js:526-639。
 */

export interface ParsedSshCommand {
  command: string;
  username: string;
  host: string;
  port: number;
}

export function shellQuote(value: string): string {
  const text = String(value || '');
  if (/^[A-Za-z0-9_@%+=:,./-]+$/.test(text)) return text;
  return `'${text.replace(/'/g, `'\\''`)}'`;
}

function tokenize(value: string): string[] {
  const tokens: string[] = [];
  const pattern = /"((?:\\.|[^"\\])*)"|'((?:\\.|[^'\\])*)'|(\S+)/g;
  let m: RegExpExecArray | null;
  while ((m = pattern.exec(String(value || ''))) !== null) {
    const token = m[1] ?? m[2] ?? m[3] ?? '';
    tokens.push(token.replace(/\\(["'\\\s])/g, '$1'));
  }
  return tokens;
}

const OPTIONS_WITH_ARGS = new Set([
  '-B', '-b', '-c', '-D', '-E', '-e', '-F', '-I', '-i', '-J', '-L', '-l',
  '-m', '-O', '-o', '-p', '-Q', '-R', '-S', '-W', '-w',
]);

export function parseSshCommand(value: string): ParsedSshCommand | null {
  const tokens = tokenize(value);
  if (!tokens.length || tokens[0] !== 'ssh') return null;

  let username = '';
  let host = '';
  let port = 22;
  let target = '';

  for (let i = 1; i < tokens.length; i += 1) {
    const t = tokens[i];
    if (t === '-p') {
      const n = Number(tokens[i + 1]);
      if (Number.isFinite(n)) port = Math.max(1, Math.min(65535, Math.floor(n)));
      i += 1;
      continue;
    }
    if (t.startsWith('-p') && t.length > 2) {
      const n = Number(t.slice(2));
      if (Number.isFinite(n)) port = Math.max(1, Math.min(65535, Math.floor(n)));
      continue;
    }
    if (t === '-l') {
      username = String(tokens[i + 1] || '');
      i += 1;
      continue;
    }
    if (t.startsWith('-l') && t.length > 2) {
      username = t.slice(2);
      continue;
    }
    if (OPTIONS_WITH_ARGS.has(t)) {
      i += 1;
      continue;
    }
    if (t.startsWith('-')) continue;
    if (!target) target = t;
  }

  if (target.includes('@')) {
    const parts = target.split('@');
    username = username || parts.slice(0, -1).join('@');
    host = parts.at(-1) || '';
  } else {
    host = target;
  }

  return { command: tokens.map(shellQuote).join(' '), username, host, port };
}

export function normalizeSshCommand(value: string): string {
  const trimmed = String(value || '').trim();
  if (!trimmed) throw new Error('SSH command is required');
  if (!/^ssh(?:\s|$)/.test(trimmed)) throw new Error('SSH command must start with ssh');
  const parsed = parseSshCommand(trimmed);
  return parsed?.command || trimmed;
}

export interface BuildableHost {
  host?: string;
  port?: number;
  username?: string;
  command?: string;
}

export function buildSshCommand(host: BuildableHost): string {
  const cmd = (host.command || '').trim();
  if (cmd) return cmd;
  const target = host.host?.trim();
  if (!target) return '';
  const parts = ['ssh'];
  if (host.username) parts.push(`${host.username}@${target}`);
  else parts.push(target);
  if (host.port && host.port !== 22) parts.push('-p', String(host.port));
  return parts.join(' ');
}
