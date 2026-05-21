# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2026-05-21

### Added

- 系统托盘支持 - 关闭窗口时最小化到托盘，点击托盘图标恢复
- 缩放粒度细化 - 按钮 / 快捷键单档 ±15%，滚轮单格 ±10%
- Material Design Icons 图标体系
- ZoomBar Protip 滚动提示
- 发版工具链 - `npm run bump` 同步三处版本号，CI 从 CHANGELOG 自动注入 release 描述，draft 模式留人工 review 窗口

### Changed

- UI 布局回归原版分布 - App Brand 改右上，Tool Hub 改顶部居中横向，剪贴板 / SSH 面板重新避让
- 按钮风格统一 - 全部对齐 #262626 底 / 34×34 规范，蓝色 active 态改深灰
- ClipboardHub 面板重设计 - 300×320，去边框，#1e1e1e 配色
- 终端字体回退链改为 Windows 优先（Cascadia Mono → Consolas → ui-monospace）
- 空状态页重设计 - 大号品牌 + 操作按钮
- 代码清理 - 移除 M3/M4 开发标记，版本号改从 package.json 动态读取

### Fixed

- 高 DPI 缩放下终端字体模糊 - 跨屏拖动或系统缩放变化时重建 WebGL 字符纹理图集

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
[0.2.0]: https://github.com/lxfight/vibe-atlas-tauri/releases/tag/v0.2.0
