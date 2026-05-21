/** 世界 / 视口 / 终端窗口的尺寸与缩放常量。
 *  与旧 renderer/config.js 对齐，便于复用旧工作区数据格式。
 */
export const WORLD_WIDTH = 8000;
export const WORLD_HEIGHT = 6000;
export const BASE_GRID_SIZE = 40;

export const MIN_SCALE = 0.35;
export const MAX_SCALE = 2.2;
// 按钮 / 键盘快捷键的离散步长：每次 ±15%
export const ZOOM_STEP_BUTTON = 1.15;
// 滚轮指数底数：单格 deltaY=100 时约 ±10%，跨格连续滚动平滑放缩
export const ZOOM_STEP_WHEEL = 1.1;

export const TERM_MIN_WIDTH = 360;
export const TERM_MIN_HEIGHT = 220;
export const TERM_DEFAULT_WIDTH = 720;
export const TERM_DEFAULT_HEIGHT = 420;

export const MINIMAP_WIDTH = 200;
export const MINIMAP_HEIGHT = 150;
export const MINIMAP_INSET = 4;

export type ToolMode = 'hover' | 'window';
