<script lang="ts">
  import {
    MINIMAP_HEIGHT,
    MINIMAP_INSET,
    MINIMAP_WIDTH,
    WORLD_HEIGHT,
    WORLD_WIDTH,
  } from '$lib/constants';
  import { setPan, viewport } from '$lib/stores/viewport.svelte';
  import { windows } from '$lib/stores/windows.svelte';

  interface Props {
    viewportSize: { w: number; h: number };
  }
  let { viewportSize }: Props = $props();

  // 等比缩放：让世界完整放进 minimap
  let mapScale = $derived(
    Math.min(
      (MINIMAP_WIDTH - MINIMAP_INSET * 2) / WORLD_WIDTH,
      (MINIMAP_HEIGHT - MINIMAP_INSET * 2) / WORLD_HEIGHT,
    ),
  );
  let mapW = $derived(WORLD_WIDTH * mapScale);
  let mapH = $derived(WORLD_HEIGHT * mapScale);
  let insetX = $derived((MINIMAP_WIDTH - mapW) / 2);
  let insetY = $derived((MINIMAP_HEIGHT - mapH) / 2);

  // 当前视口在世界中的覆盖范围（左上世界 / 宽高世界）
  let viewWorld = $derived.by(() => {
    const left = (-viewport.panX) / viewport.scale;
    const top = (-viewport.panY) / viewport.scale;
    const w = viewportSize.w / viewport.scale;
    const h = viewportSize.h / viewport.scale;
    return {
      left: insetX + left * mapScale,
      top: insetY + top * mapScale,
      width: w * mapScale,
      height: h * mapScale,
    };
  });

  let dragging = false;

  function jumpTo(clientX: number, clientY: number, el: HTMLElement) {
    const r = el.getBoundingClientRect();
    const mx = clientX - r.left;
    const my = clientY - r.top;
    const worldX = (mx - insetX) / mapScale;
    const worldY = (my - insetY) / mapScale;
    setPan(
      viewportSize.w / 2 - worldX * viewport.scale,
      viewportSize.h / 2 - worldY * viewport.scale,
    );
  }

  function onPointerDown(e: PointerEvent) {
    dragging = true;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    jumpTo(e.clientX, e.clientY, e.currentTarget as HTMLElement);
    e.preventDefault();
  }
  function onPointerMove(e: PointerEvent) {
    if (!dragging) return;
    jumpTo(e.clientX, e.clientY, e.currentTarget as HTMLElement);
  }
  function onPointerUp(e: PointerEvent) {
    dragging = false;
    try { (e.currentTarget as HTMLElement).releasePointerCapture(e.pointerId); } catch { /* ignore */ }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="minimap"
  style:width={`${MINIMAP_WIDTH}px`}
  style:height={`${MINIMAP_HEIGHT}px`}
  onpointerdown={onPointerDown}
  onpointermove={onPointerMove}
  onpointerup={onPointerUp}
  onpointercancel={onPointerUp}
>
  <div
    class="world-bound"
    style:left={`${insetX}px`}
    style:top={`${insetY}px`}
    style:width={`${mapW}px`}
    style:height={`${mapH}px`}
  >
    {#each windows as w (w.id)}
      <div
        class="thumb"
        style:left={`${w.left * mapScale}px`}
        style:top={`${w.top * mapScale}px`}
        style:width={`${Math.max(2, w.width * mapScale)}px`}
        style:height={`${Math.max(2, w.height * mapScale)}px`}
      ></div>
    {/each}
  </div>
  <div
    class="view-rect"
    style:left={`${viewWorld.left}px`}
    style:top={`${viewWorld.top}px`}
    style:width={`${viewWorld.width}px`}
    style:height={`${viewWorld.height}px`}
  ></div>
</div>

<style>
  .minimap {
    position: relative;
    background: rgba(20, 24, 32, 0.85);
    border: 1px solid #2a2f3a;
    border-radius: 6px;
    overflow: hidden;
    cursor: pointer;
    touch-action: none;
    box-shadow: 0 6px 18px rgba(0, 0, 0, 0.4);
  }
  .world-bound {
    position: absolute;
    border: 1px solid rgba(255, 255, 255, 0.05);
    background: rgba(255, 255, 255, 0.02);
  }
  .thumb {
    position: absolute;
    background: rgba(59, 142, 234, 0.55);
    border-radius: 1px;
  }
  .view-rect {
    position: absolute;
    border: 1px solid #3b8eea;
    background: rgba(59, 142, 234, 0.12);
    pointer-events: none;
  }
</style>
