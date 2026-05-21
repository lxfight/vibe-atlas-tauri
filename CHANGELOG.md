# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

### Changed

### Fixed

## [0.1.0] - 2026-05-21

### Added

- 初始版本发布
- 多终端管理 - 在画布上自由放置和组织终端窗口
- 便签系统 - 支持自定义颜色和字体
- 工作区持久化 - 自动保存（1.5s 防抖）
- 剪贴板中心 - 自动捕获复制内容
- SSH 主机管理 - 密码存储到系统钥匙串
- 小地图导航
- Legacy 数据导入 - 从 Electron 版本迁移数据

### Technical

- 使用 Rust + Tauri 2.0 替代 Electron
- 基于 portable-pty 的跨平台 PTY 实现
- Svelte 5 响应式 UI
- xterm.js 终端模拟器

### Performance

相比 Electron 版本：
- 安装包大小：-97% (~150MB → ~5MB)
- 内存占用：-75% (~200MB → ~50MB)
- 启动时间：-67% (~3s → ~1s)

### Contributors

- [@lxfight](https://github.com/lxfight) - Tauri 重构实现

### Credits

本项目基于 [@Soulter](https://github.com/Soulter) 的 [vibe-atlas](https://github.com/Soulter/vibe-atlas) 重构。

[0.1.0]: https://github.com/lxfight/vibe-atlas-tauri/releases/tag/v0.1.0
