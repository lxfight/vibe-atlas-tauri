# M6 阶段：Legacy 数据导入

## 功能概述

从旧版 Electron 版本（vibe-atlas）一次性导入工作区和 SSH 主机数据到新版 Tauri 版本。

## 实现内容

### 后端 (Rust)

**文件：** `src-tauri/src/legacy.rs`

**命令：**
- `legacy_check` - 检测旧版数据是否存在
- `legacy_import` - 执行导入操作

**旧版数据路径：**
- Windows: `%APPDATA%\vibe-atlas\`
- macOS: `~/Library/Application Support/vibe-atlas/`
- Linux: `$XDG_CONFIG_HOME/vibe-atlas/` 或 `~/.config/vibe-atlas/`

**导入策略：**
1. **工作区** (`workspaces/*.json`)
   - 直接复制到新目录
   - 同 ID 已存在则跳过（不覆盖）

2. **SSH 主机** (`ssh-hosts.json`)
   - 移除 `encryptedPassword` 字段（Electron safeStorage 加密算法不兼容）
   - 设置 `has_password=false`, `legacy_encrypted=true` 标记
   - 提示用户重新输入密码

3. **应用状态** (`app-state.json`)
   - 复制 `lastOpenedWorkspaceId`（仍可用）

### 前端 (Svelte)

**新增组件：** `src/lib/panels/LegacyImport.svelte`

**功能流程：**
1. 打开应用菜单（左上角 ☰）
2. 点击"导入旧版数据"按钮
3. 自动检测旧版数据
4. 显示统计信息（工作区数量、SSH 主机数量、源路径）
5. 点击"开始导入"执行导入
6. 显示导入结果（导入数量、跳过数量）

**UI 特性：**
- 模态对话框设计
- 实时状态反馈（检测中、导入中、完成）
- 错误提示
- SSH 密码迁移警告

### API 扩展

**bridge.ts 新增类型：**
```typescript
interface LegacyAvailability {
  available: boolean;
  workspaceCount: number;
  sshHostCount: number;
  sourcePath: string;
}

interface LegacyImportResult {
  workspacesImported: number;
  workspacesSkipped: number;
  sshHostsImported: number;
  sshHostsSkipped: number;
}
```

**新增 API 方法：**
```typescript
api.legacyCheck() -> LegacyAvailability
api.legacyImport() -> LegacyImportResult
```

## 编译修复

### 问题 1：tokio time feature 缺失
**文件：** `src-tauri/Cargo.toml`
```toml
tokio = { version = "1", features = ["rt-multi-thread", "macros", "sync", "time"] }
```

### 问题 2：NewSshHost 缺少 Deserialize
**文件：** `src-tauri/src/legacy.rs:228`
```rust
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct NewSshHost { ... }
```

## 测试步骤

### 1. 准备测试数据
确保旧版 vibe-atlas 有数据：
```bash
# Windows
dir %APPDATA%\vibe-atlas\workspaces
type %APPDATA%\vibe-atlas\ssh-hosts.json
```

### 2. 启动开发模式
```bash
npm run tauri:dev
```

### 3. 测试导入流程
1. 点击左上角 ☰ 菜单
2. 点击"导入旧版数据"
3. 确认检测到的数据数量
4. 点击"开始导入"
5. 验证导入结果

### 4. 验证导入结果
- 工作区列表中出现导入的工作区
- SSH 面板中出现导入的主机（标记 `legacy_encrypted=true`）
- 尝试加载导入的工作区，终端和便签正常恢复

### 5. 测试边界情况
- 无旧版数据时显示"未检测到旧版数据"
- 重复导入时跳过已存在的项
- SSH 密码需要重新输入

## 构建验证

```bash
# 类型检查
npm run check
# ✓ COMPLETED 128 FILES 0 ERRORS 0 WARNINGS

# 前端构建
npm run build
# ✓ built in 1.96s

# 后端构建
cd src-tauri && cargo build --release
# ✓ Finished `release` profile
```

## 注意事项

1. **SSH 密码不可迁移**
   - Electron safeStorage 使用平台特定加密（Windows DPAPI / macOS Keychain）
   - Tauri 使用 keyring crate（不同的加密方案）
   - 用户必须在 SSH 面板中重新输入密码

2. **幂等性保证**
   - 多次导入不会覆盖已存在的数据
   - 安全可重复执行

3. **数据完整性**
   - 工作区的 viewport、windows、notes、clipboardEntries 完整保留
   - SSH 主机的所有元数据（除密码外）完整保留

## 后续优化建议

1. 导入完成后自动刷新 SSH 主机列表
2. 添加导入进度条（当前是一次性操作）
3. 支持选择性导入（勾选要导入的工作区/主机）
4. 导入后自动打开最后使用的工作区
