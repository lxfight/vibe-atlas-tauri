<script lang="ts">
  /**
   * 全局上下文菜单浮层。
   * - position: fixed，挂在 App 顶层，不受画布 zoom 影响
   * - 自动避免越界：右/下溢出时翻转锚点
   * - 点击外部 / Esc / scroll / resize 自动关闭
   */
  import { onMount, tick } from 'svelte';
  import {
    contextMenu,
    closeContextMenu,
    type ContextMenuItem,
  } from '$lib/stores/contextmenu.svelte';

  let menuEl: HTMLDivElement | undefined = $state();
  let posX = $state(0);
  let posY = $state(0);

  $effect(() => {
    if (!contextMenu.open) return;
    posX = contextMenu.x;
    posY = contextMenu.y;
    tick().then(() => {
      if (!menuEl) return;
      const r = menuEl.getBoundingClientRect();
      const vw = window.innerWidth;
      const vh = window.innerHeight;
      if (posX + r.width > vw - 4) posX = Math.max(4, vw - r.width - 4);
      if (posY + r.height > vh - 4) posY = Math.max(4, vh - r.height - 4);
    });
  });

  function onDocPointerDown(e: PointerEvent) {
    if (!contextMenu.open) return;
    if (menuEl && menuEl.contains(e.target as Node)) return;
    closeContextMenu();
  }
  function onKey(e: KeyboardEvent) {
    if (e.key === 'Escape' && contextMenu.open) {
      e.preventDefault();
      closeContextMenu();
    }
  }
  function onScrollOrResize() {
    if (contextMenu.open) closeContextMenu();
  }

  function pickItem(item: ContextMenuItem) {
    if (item.type === 'separator') return;
    if (item.disabled) return;
    closeContextMenu();
    void item.onSelect();
  }

  // 阻止菜单自身的 contextmenu 行为，避免在菜单上再次右键又出系统菜单
  function onMenuContext(e: MouseEvent) {
    e.preventDefault();
  }

  onMount(() => {
    window.addEventListener('pointerdown', onDocPointerDown, true);
    window.addEventListener('keydown', onKey);
    window.addEventListener('scroll', onScrollOrResize, true);
    window.addEventListener('resize', onScrollOrResize);
    return () => {
      window.removeEventListener('pointerdown', onDocPointerDown, true);
      window.removeEventListener('keydown', onKey);
      window.removeEventListener('scroll', onScrollOrResize, true);
      window.removeEventListener('resize', onScrollOrResize);
    };
  });
</script>

{#if contextMenu.open}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div
    bind:this={menuEl}
    class="context-menu"
    role="menu"
    tabindex="-1"
    style:left={`${posX}px`}
    style:top={`${posY}px`}
    oncontextmenu={onMenuContext}
  >
    {#each contextMenu.items as item, i (i)}
      {#if item.type === 'separator'}
        <div class="separator" role="separator"></div>
      {:else}
        <button
          type="button"
          class="item"
          class:danger={item.danger}
          disabled={item.disabled}
          role="menuitem"
          onclick={() => pickItem(item)}
        >
          <span class="label">{item.label}</span>
          {#if item.shortcut}<span class="shortcut">{item.shortcut}</span>{/if}
        </button>
      {/if}
    {/each}
  </div>
{/if}

<style>
  .context-menu {
    position: fixed;
    z-index: 10000;
    min-width: 180px;
    padding: 4px;
    background: rgba(20, 24, 32, 0.96);
    border: 1px solid #2a2f3a;
    border-radius: 6px;
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.5);
    color: #c5c7cd;
    font-size: 12px;
    user-select: none;
  }
  .item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 24px;
    width: 100%;
    padding: 6px 10px;
    background: transparent;
    border: 0;
    border-radius: 4px;
    color: inherit;
    text-align: left;
    cursor: pointer;
    font: inherit;
  }
  .item:hover:not(:disabled) {
    background: #2a2f3a;
    color: #fff;
  }
  .item:disabled {
    color: #555;
    cursor: not-allowed;
  }
  .item.danger { color: #f5a8a8; }
  .item.danger:hover:not(:disabled) {
    background: #4a1d22;
    color: #fff;
  }
  .label { flex: 1; }
  .shortcut {
    opacity: 0.55;
    font-size: 11px;
    font-family: ui-monospace, Consolas, monospace;
  }
  .separator {
    height: 1px;
    margin: 4px 6px;
    background: #2a2f3a;
  }
</style>
