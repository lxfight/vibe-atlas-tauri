# Vibe Atlas (Tauri)

<div align="center">

基于 Canvas 的多终端工作区管理工具 - Tauri 重构版

[![License: AGPL v3](https://img.shields.io/badge/License-AGPL%20v3-blue.svg)](https://www.gnu.org/licenses/agpl-3.0)
[![Rust](https://img.shields.io/badge/Rust-1.77+-orange.svg)](https://www.rust-lang.org/)
[![Tauri](https://img.shields.io/badge/Tauri-2.0-24C8DB.svg)](https://tauri.app/)
[![Svelte](https://img.shields.io/badge/Svelte-5.0-FF3E00.svg)](https://svelte.dev/)

</div>

## 关于本项目

本项目是 [vibe-atlas](https://github.com/Soulter/vibe-atlas) 的 Rust/Tauri 重构版本。

**原项目作者：** [Soulter](https://github.com/Soulter)  
**原项目地址：** https://github.com/Soulter/vibe-atlas

### 重构目标

- ✅ 使用 Rust + Tauri 替代 Electron，显著降低内存占用
- ✅ 保持原有功能完整性
- ✅ 支持从旧版 Electron 版本一键迁移数据
- ✅ 跨平台支持（Windows / macOS / Linux）

### 性能对比

| 指标 | Electron 版本 | Tauri 版本 | 改善 |
|------|--------------|-----------|------|
| 安装包大小 | ~150MB | ~5MB | **-97%** |
| 内存占用（空闲） | ~200MB | ~50MB | **-75%** |
| 启动时间 | ~3s | ~1s | **-67%** |

## 功能特性

<img width="600" alt="Vibe Atlas Screenshot" src="https://github.com/user-attachments/assets/86bc5e90-2d4c-489c-a1aa-c2d9f7a7440f" />

### 核心功能

- 🖥️ **多终端管理** - 在画布上自由放置和组织多个终端窗口
- 📝 **便签系统** - 双击空白处创建便签，支持自定义颜色和字体
- 💾 **工作区持久化** - 保存和恢复完整的工作区布局
- 📋 **剪贴板中心** - 自动捕获应用内复制内容
- 🔐 **SSH 主机管理** - 保存 SSH 连接配置，密码存储到系统钥匙串
- 🗺️ **小地图导航** - 快速浏览和定位画布内容
- 🔄 **数据迁移** - 一键从旧版 Electron 导入工作区和 SSH 配置

### 快捷键

- `Ctrl/Cmd + T` - 新建终端
- `Ctrl/Cmd + S` - 保存工作区
- `Ctrl/Cmd + Shift + S` - 另存为
- `Ctrl/Cmd + +/-` - 缩放画布
- `Shift + 拖拽` - 平移画布
- `双击空白` - 创建便签

## 技术栈

### 后端
- **Rust** - 系统编程语言
- **Tauri 2.0** - 跨平台桌面应用框架
- **portable-pty** - 跨平台 PTY 实现
- **keyring** - 系统钥匙串集成

### 前端
- **Svelte 5** - 响应式 UI 框架
- **TypeScript** - 类型安全
- **Vite** - 构建工具
- **xterm.js** - 终端模拟器

## 快速开始

### 环境要求

- Node.js 18+
- Rust 1.77+
- 系统依赖：
  - **Windows**: Visual Studio Build Tools
  - **macOS**: Xcode Command Line Tools
  - **Linux**: `build-essential`, `libwebkit2gtk-4.1-dev`, `libssl-dev`

### 开发模式

```bash
# 安装依赖
npm install

# 启动开发服务器
npm run tauri:dev
```

### 构建发布版

```bash
# 构建应用
npm run tauri:build

# 输出位置
# Windows: src-tauri/target/release/bundle/
# macOS: src-tauri/target/release/bundle/dmg/
# Linux: src-tauri/target/release/bundle/appimage/
```

## 从旧版迁移

如果你之前使用 Electron 版本的 vibe-atlas：

1. 启动 Tauri 版本
2. 点击左上角 ☰ 菜单
3. 点击"导入旧版数据"
4. 确认并执行导入

**注意：** SSH 密码无法自动迁移（加密算法不兼容），需要在 SSH 面板中重新输入。

## 项目结构

```
vibe-atlas-tauri/
├── src/                    # 前端代码（Svelte）
│   ├── lib/
│   │   ├── canvas/        # 画布组件
│   │   ├── panels/        # 面板组件
│   │   ├── stores/        # 状态管理
│   │   └── pty/           # PTY 控制器
│   └── App.svelte         # 主应用
├── src-tauri/             # 后端代码（Rust）
│   └── src/
│       ├── pty/           # PTY 模块
│       ├── ssh/           # SSH 管理
│       ├── workspace/     # 工作区管理
│       └── legacy.rs      # 数据迁移
└── M6-LEGACY-IMPORT.md    # 迁移功能文档
```

## 开发里程碑

- [x] **M1** - PTY 终端基础实现
- [x] **M2** - 画布交互与窗口管理
- [x] **M3** - 便签系统
- [x] **M4** - 工作区持久化
- [x] **M5** - SSH 主机管理
- [x] **M6** - 旧版数据导入

## 贡献指南

欢迎提交 Issue 和 Pull Request！

### 开发规范

- 后端代码遵循 Rust 标准风格（`cargo fmt`）
- 前端代码使用 TypeScript strict 模式
- 提交信息遵循 [Conventional Commits](https://www.conventionalcommits.org/)

### 本地测试

```bash
# 类型检查
npm run check

# Rust 测试
cd src-tauri && cargo test

# 构建验证
npm run build
```

## 许可证

本项目采用 [GNU Affero General Public License v3.0](LICENSE) 开源协议。

**原项目许可：** 原 vibe-atlas 项目同样采用 AGPL-3.0 协议。

## 致谢

- 感谢 [Soulter](https://github.com/Soulter) 创建了原始的 vibe-atlas 项目
- 感谢 Tauri 团队提供优秀的跨平台框架
- 感谢所有开源贡献者

## 相关链接

- 原项目：https://github.com/Soulter/vibe-atlas
- Tauri 官网：https://tauri.app/
- 问题反馈：[GitHub Issues](https://github.com/YOUR_USERNAME/vibe-atlas-tauri/issues)

---

<div align="center">

**如果这个项目对你有帮助，请给原项目和本项目一个 ⭐️**

Made with ❤️ using Rust and Svelte

</div>
