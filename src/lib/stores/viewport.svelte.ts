/**
 * 视口状态：平移 panX/panY、缩放 scale、工具模式、Shift 拖动模式。
 * 用 Svelte 5 Runes 暴露响应式对象 + 操作函数。
 */
import { MAX_SCALE, MIN_SCALE, type ToolMode } from '$lib/constants';

export const viewport = $state({
  panX: 40,
  panY: 40,
  scale: 1,
  tool: 'hover' as ToolMode,
  shiftPanMode: false,
});

export function setPan(x: number, y: number) {
  viewport.panX = x;
  viewport.panY = y;
}

export function setScale(
  next: number,
  originView?: { x: number; y: number },
) {
  const clamped = Math.max(MIN_SCALE, Math.min(MAX_SCALE, Number(next) || 1));
  if (originView) {
    // 以光标为锚点缩放：保持光标下世界点不动
    const worldX = (originView.x - viewport.panX) / viewport.scale;
    const worldY = (originView.y - viewport.panY) / viewport.scale;
    viewport.panX = originView.x - worldX * clamped;
    viewport.panY = originView.y - worldY * clamped;
  }
  viewport.scale = clamped;
}

export function resetViewport() {
  viewport.scale = 1;
  setPan(40, 40);
}

export function setTool(tool: ToolMode) {
  viewport.tool = tool;
}

export function setShiftPanMode(active: boolean) {
  viewport.shiftPanMode = active;
}

/** 屏幕（视口本地）坐标 → 世界坐标 */
export function toWorldPoint(viewX: number, viewY: number) {
  return {
    x: (viewX - viewport.panX) / viewport.scale,
    y: (viewY - viewport.panY) / viewport.scale,
  };
}

/** 世界坐标 → 屏幕（视口本地）坐标 */
export function toScreenPoint(worldX: number, worldY: number) {
  return {
    x: worldX * viewport.scale + viewport.panX,
    y: worldY * viewport.scale + viewport.panY,
  };
}
