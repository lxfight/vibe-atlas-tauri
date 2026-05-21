<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import {
    BASE_GRID_SIZE,
    TERM_MIN_HEIGHT,
    TERM_MIN_WIDTH,
    ZOOM_STEP_WHEEL,
  } from '$lib/constants';
  import {
    setPan,
    setScale,
    toWorldPoint,
    viewport,
  } from '$lib/stores/viewport.svelte';
  import {
    addTerminalAt,
    removeWindow,
    windows,
  } from '$lib/stores/windows.svelte';
  import { addNote, notes, removeNote } from '$lib/stores/notes.svelte';
  import { notifyChange } from '$lib/stores/workspace.svelte';
  import TerminalWindow from '$lib/windows/TerminalWindow.svelte';
  import NoteWindow from '$lib/windows/NoteWindow.svelte';

  let host: HTMLDivElement | undefined = $state();

  let panning = $state(false);
  let panOrigin = { x: 0, y: 0 };

  let selecting = $state({ active: false, sx: 0, sy: 0, ex: 0, ey: 0 });

  let worldTransform = $derived(
    `translate(${viewport.panX}px, ${viewport.panY}px) scale(${viewport.scale})`,
  );
  let gridSize = $derived(BASE_GRID_SIZE * viewport.scale);
  let gridPos = $derived.by(() => {
    const g = gridSize;
    const ox = ((viewport.panX % g) + g) % g;
    const oy = ((viewport.panY % g) + g) % g;
    return `${ox}px ${oy}px`;
  });

  function viewPoint(clientX: number, clientY: number) {
    if (!host) return { x: 0, y: 0 };
    const r = host.getBoundingClientRect();
    return { x: clientX - r.left, y: clientY - r.top };
  }

  function onPointerDown(e: PointerEvent) {
    if (e.target !== host) return;

    const wantsPan =
      e.button === 1 || (e.button === 0 && (viewport.shiftPanMode || e.shiftKey));
    if (wantsPan) {
      panning = true;
      const v = viewPoint(e.clientX, e.clientY);
      panOrigin = { x: v.x - viewport.panX, y: v.y - viewport.panY };
      host?.setPointerCapture(e.pointerId);
      e.preventDefault();
      return;
    }

    if (e.button === 0 && viewport.tool === 'window') {
      const v = viewPoint(e.clientX, e.clientY);
      selecting = { active: true, sx: v.x, sy: v.y, ex: v.x, ey: v.y };
      host?.setPointerCapture(e.pointerId);
      e.preventDefault();
      return;
    }
  }

  function onPointerMove(e: PointerEvent) {
    if (panning) {
      const v = viewPoint(e.clientX, e.clientY);
      setPan(v.x - panOrigin.x, v.y - panOrigin.y);
      return;
    }
    if (selecting.active) {
      const v = viewPoint(e.clientX, e.clientY);
      selecting.ex = v.x;
      selecting.ey = v.y;
    }
  }

  function onPointerUp(e: PointerEvent) {
    if (panning) {
      panning = false;
      try { host?.releasePointerCapture(e.pointerId); } catch { /* ignore */ }
      notifyChange();
      return;
    }
    if (selecting.active) {
      const left = Math.min(selecting.sx, selecting.ex);
      const top = Math.min(selecting.sy, selecting.ey);
      const w = Math.abs(selecting.ex - selecting.sx);
      const h = Math.abs(selecting.ey - selecting.sy);
      selecting = { active: false, sx: 0, sy: 0, ex: 0, ey: 0 };
      try { host?.releasePointerCapture(e.pointerId); } catch { /* ignore */ }

      if (w < 40 || h < 40) return;
      const world = toWorldPoint(left, top);
      const wWorld = Math.max(TERM_MIN_WIDTH, w / viewport.scale);
      const hWorld = Math.max(TERM_MIN_HEIGHT, h / viewport.scale);
      addTerminalAt(world.x, world.y, wWorld, hWorld);
      notifyChange();
    }
  }

  function onDblClick(e: MouseEvent) {
    if (e.target !== host) return;
    if (viewport.tool !== 'hover') return;
    const v = viewPoint(e.clientX, e.clientY);
    const world = toWorldPoint(v.x, v.y);
    addNote(world.x, world.y);
    notifyChange();
  }

  function onWheel(e: WheelEvent) {
    if ((e.target as HTMLElement | null)?.closest('.term-body')) return;
    e.preventDefault();

    if (viewport.shiftPanMode || e.shiftKey) {
      setPan(viewport.panX - e.deltaX, viewport.panY - e.deltaY);
      notifyChange();
      return;
    }
    if (e.ctrlKey || e.metaKey) {
      const factor = Math.pow(ZOOM_STEP_WHEEL, -e.deltaY / 100);
      const origin = viewPoint(e.clientX, e.clientY);
      setScale(viewport.scale * factor, origin);
      notifyChange();
      return;
    }
    setPan(viewport.panX - e.deltaX, viewport.panY - e.deltaY);
    notifyChange();
  }

  function onKeyDown(e: KeyboardEvent) {
    if (e.key === 'Shift') viewport.shiftPanMode = true;
  }
  function onKeyUp(e: KeyboardEvent) {
    if (e.key === 'Shift') viewport.shiftPanMode = false;
  }

  onMount(() => {
    window.addEventListener('keydown', onKeyDown);
    window.addEventListener('keyup', onKeyUp);
  });
  onDestroy(() => {
    window.removeEventListener('keydown', onKeyDown);
    window.removeEventListener('keyup', onKeyUp);
  });

  export function getCenterWorld() {
    if (!host) return { x: 0, y: 0 };
    return toWorldPoint(host.clientWidth / 2, host.clientHeight / 2);
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  bind:this={host}
  class="viewport"
  class:is-panning={panning || viewport.shiftPanMode}
  data-tool={viewport.tool}
  style:background-size={`${gridSize}px ${gridSize}px`}
  style:background-position={gridPos}
  onpointerdown={onPointerDown}
  onpointermove={onPointerMove}
  onpointerup={onPointerUp}
  onpointercancel={onPointerUp}
  ondblclick={onDblClick}
  onwheel={onWheel}
>
  <div class="world" style:transform={worldTransform}>
    {#each windows as w (w.id)}
      <TerminalWindow window={w} onClose={() => { removeWindow(w.id); notifyChange(); }} />
    {/each}
    {#each notes as n (n.id)}
      <NoteWindow note={n} onDelete={() => { removeNote(n.id); notifyChange(); }} />
    {/each}
  </div>

  {#if selecting.active}
    <div
      class="selection"
      style:left={`${Math.min(selecting.sx, selecting.ex)}px`}
      style:top={`${Math.min(selecting.sy, selecting.ey)}px`}
      style:width={`${Math.abs(selecting.ex - selecting.sx)}px`}
      style:height={`${Math.abs(selecting.ey - selecting.sy)}px`}
    ></div>
  {/if}
</div>

<style>
  .viewport {
    position: relative;
    width: 100%;
    height: 100%;
    overflow: hidden;
    background-color: #111111;
    background-image: url("data:image/svg+xml;base64,PHN2ZyB4bWxucz0naHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmcnIHdpZHRoPSc0MCcgaGVpZ2h0PSc0MCcgdmlld0JveD0nMCAwIDQwIDQwJz48bGluZSB4MT0nMCcgeTE9JzAnIHgyPSc0MCcgeTI9JzAnIHN0cm9rZT0nI2ZmZmZmZicgc3Ryb2tlLXdpZHRoPScxJyBvcGFjaXR5PScwLjA2Jy8+PGxpbmUgeDE9JzAnIHkxPScwJyB4Mj0nMCcgeTI9JzQwJyBzdHJva2U9JyNmZmZmZmYnIHN0cm9rZS13aWR0aD0nMScgb3BhY2l0eT0nMC4wNicvPjwvc3ZnPg==");
    background-repeat: repeat;
    cursor: default;
    user-select: none;
  }
  .viewport[data-tool='window'] { cursor: crosshair; }
  .viewport.is-panning { cursor: grabbing; }

  .world {
    position: absolute;
    left: 0;
    top: 0;
    width: 0;
    height: 0;
    transform-origin: 0 0;
    will-change: transform;
  }

  .selection {
    position: absolute;
    border: 1px dashed #3b8eea;
    background: rgba(59, 142, 234, 0.12);
    pointer-events: none;
  }
</style>
