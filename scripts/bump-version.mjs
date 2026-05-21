#!/usr/bin/env node
// 版本号同步脚本：单点 bump 三处版本 + 收口 CHANGELOG 当前 Unreleased 段
// 用法: node scripts/bump-version.mjs <x.y.z>

import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const REPO_URL = 'https://github.com/lxfight/vibe-atlas-tauri';

const SEMVER_RE = /^\d+\.\d+\.\d+$/;

function fail(msg) {
  console.error(`[bump] ${msg}`);
  process.exit(1);
}

function todayISO() {
  const d = new Date();
  const pad = (n) => String(n).padStart(2, '0');
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

function bumpPackageJson(version) {
  const path = resolve(ROOT, 'package.json');
  const text = readFileSync(path, 'utf8');
  const re = /("version"\s*:\s*)"[^"]+"/;
  if (!re.test(text)) fail('package.json version 字段未找到');
  writeFileSync(path, text.replace(re, `$1"${version}"`), 'utf8');
  console.log(`[bump] package.json -> ${version}`);
}

function bumpTauriConf(version) {
  const path = resolve(ROOT, 'src-tauri', 'tauri.conf.json');
  const text = readFileSync(path, 'utf8');
  const re = /("version"\s*:\s*)"[^"]+"/;
  if (!re.test(text)) fail('tauri.conf.json version 字段未找到');
  writeFileSync(path, text.replace(re, `$1"${version}"`), 'utf8');
  console.log(`[bump] tauri.conf.json -> ${version}`);
}

function bumpCargoToml(version) {
  // 只匹配 [package] 段内的 version，避免误改 [dependencies]
  const path = resolve(ROOT, 'src-tauri', 'Cargo.toml');
  const text = readFileSync(path, 'utf8');
  const re = /(\[package\][^\[]*?\nversion\s*=\s*)"[^"]+"/;
  if (!re.test(text)) fail('Cargo.toml [package] version 字段未找到');
  writeFileSync(path, text.replace(re, `$1"${version}"`), 'utf8');
  console.log(`[bump] Cargo.toml -> ${version}`);
}

function bumpChangelog(version) {
  const path = resolve(ROOT, 'CHANGELOG.md');
  const text = readFileSync(path, 'utf8');

  if (!/^## \[Unreleased\]/m.test(text)) {
    fail('CHANGELOG.md 缺少 `## [Unreleased]` 段，请先补写本次发布内容');
  }
  if (new RegExp(`^## \\[${version.replace(/\./g, '\\.')}\\]`, 'm').test(text)) {
    fail(`CHANGELOG.md 已存在 ## [${version}] 段，不能重复 bump`);
  }

  // 1. 替换 Unreleased 标题为版本号 + 日期
  let next = text.replace(
    /^## \[Unreleased\].*$/m,
    `## [${version}] - ${todayISO()}`,
  );

  // 2. 追加 link 引用到文件末尾
  const link = `[${version}]: ${REPO_URL}/releases/tag/v${version}`;
  if (!next.endsWith('\n')) next += '\n';
  next += `${link}\n`;

  writeFileSync(path, next, 'utf8');
  console.log(`[bump] CHANGELOG.md -> [${version}]`);
}

function main() {
  const version = process.argv[2];
  if (!version) fail('缺少版本号参数，用法: node scripts/bump-version.mjs 0.2.0');
  if (!SEMVER_RE.test(version)) fail(`版本号格式非法: ${version} (期望 x.y.z)`);

  bumpChangelog(version);
  bumpPackageJson(version);
  bumpTauriConf(version);
  bumpCargoToml(version);

  console.log('');
  console.log(`[bump] 完成。下一步:`);
  console.log(`  git add -A`);
  console.log(`  git commit -m "chore: release v${version}"`);
  console.log(`  git tag v${version}`);
  console.log(`  git push && git push --tags`);
}

main();
