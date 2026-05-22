/**
 * 全局上下文菜单 store + 函数式 API。
 * - 以 fixed 定位，clientX/Y 直接使用屏幕坐标
 * - 不受画布 zoom / transform 影响
 */
export type ContextMenuItem =
  | {
      type?: 'item';
      label: string;
      shortcut?: string;
      disabled?: boolean;
      danger?: boolean;
      onSelect: () => void | Promise<void>;
    }
  | { type: 'separator' };

export const contextMenu = $state({
  open: false,
  x: 0,
  y: 0,
  items: [] as ContextMenuItem[],
});

export function requestContextMenu(opts: {
  x: number;
  y: number;
  items: ContextMenuItem[];
}) {
  contextMenu.x = opts.x;
  contextMenu.y = opts.y;
  contextMenu.items = opts.items;
  contextMenu.open = true;
}

export function closeContextMenu() {
  contextMenu.open = false;
  contextMenu.items = [];
}
