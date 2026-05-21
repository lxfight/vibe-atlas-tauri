<script lang="ts">
  import { MAX_SCALE, MIN_SCALE, ZOOM_STEP } from '$lib/constants';
  import { setScale, viewport } from '$lib/stores/viewport.svelte';

  let percent = $derived(`${Math.round(viewport.scale * 100)}%`);

  function zoomIn() { setScale(viewport.scale * ZOOM_STEP); }
  function zoomOut() { setScale(viewport.scale / ZOOM_STEP); }
</script>

<div class="zoom-bar">
  <button type="button" onclick={zoomOut} disabled={viewport.scale <= MIN_SCALE + 0.001} title="缩小">-</button>
  <span class="value">{percent}</span>
  <button type="button" onclick={zoomIn} disabled={viewport.scale >= MAX_SCALE - 0.001} title="放大">+</button>
</div>

<style>
  .zoom-bar {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    padding: 4px;
    background: rgba(20, 24, 32, 0.85);
    border: 1px solid #2a2f3a;
    border-radius: 8px;
    box-shadow: 0 6px 18px rgba(0, 0, 0, 0.4);
    color: #c5c7cd;
    font-size: 12px;
  }
  .value {
    min-width: 44px;
    text-align: center;
    font-variant-numeric: tabular-nums;
  }
  button {
    background: transparent;
    border: none;
    color: #c5c7cd;
    width: 24px;
    height: 24px;
    border-radius: 4px;
    cursor: pointer;
    font-size: 14px;
    line-height: 1;
  }
  button:hover:not(:disabled) { background: #2a2f3a; color: #fff; }
  button:disabled { opacity: 0.3; cursor: not-allowed; }
</style>
