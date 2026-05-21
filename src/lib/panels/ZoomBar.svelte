<script lang="ts">
  import { MAX_SCALE, MIN_SCALE, ZOOM_STEP_BUTTON } from '$lib/constants';
  import { setScale, viewport } from '$lib/stores/viewport.svelte';

  let percent = $derived(`${Math.round(viewport.scale * 100)}%`);

  const protips = [
    'Cmd/Ctrl+S 保存工作区',
    'Shift+拖拽 平移画布',
    '双击空白 创建便签',
    'Cmd/Ctrl+T 新建终端',
  ];
  let protipIndex = $state(0);

  function zoomIn() { setScale(viewport.scale * ZOOM_STEP_BUTTON); }
  function zoomOut() { setScale(viewport.scale / ZOOM_STEP_BUTTON); }
  function nextProtip() { protipIndex = (protipIndex + 1) % protips.length; }
</script>

<div class="zoom-bar">
  <button type="button" onclick={zoomOut} disabled={viewport.scale <= MIN_SCALE + 0.001} title="缩小 15%">-</button>
  <div class="zoom-value">{percent}</div>
  <button type="button" onclick={zoomIn} disabled={viewport.scale >= MAX_SCALE - 0.001} title="放大 15%">+</button>
  <button class="zoom-protip" type="button" onclick={nextProtip} title="切换下一条提示">
    <span class="zoom-protip-label">Protip:</span>
    <span class="zoom-protip-text">{protips[protipIndex]}</span>
  </button>
</div>

<style>
  .zoom-bar {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 6px;
    background: rgba(20, 20, 20, 0.92);
    border-radius: 8px;
    box-shadow: 0 10px 28px rgba(0, 0, 0, 0.28);
  }

  button {
    width: 34px;
    height: 34px;
    border: 0;
    border-radius: 6px;
    background: #262626;
    color: #e6e6e6;
    cursor: pointer;
    font-size: 18px;
    line-height: 1;
    font-family: ui-monospace, Consolas, monospace;
  }

  button:hover:not(:disabled) {
    background: #323232;
  }

  button:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .zoom-value {
    min-width: 62px;
    height: 34px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    padding: 0 10px;
    border-radius: 6px;
    background: #1e1e1e;
    color: #d0d0d0;
    font-size: 12px;
    font-family: ui-monospace, Consolas, monospace;
  }

  .zoom-protip {
    margin-left: 6px;
    width: auto;
    height: auto;
    min-width: 0;
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 0;
    border: 0;
    border-radius: 0;
    background: transparent;
    color: rgba(255, 255, 255, 0.44);
    font-size: 11px;
    line-height: 1.4;
    font-family: ui-monospace, Consolas, monospace;
    white-space: nowrap;
  }

  .zoom-protip-label {
    color: rgba(255, 255, 255, 0.66);
  }

  .zoom-protip-text {
    color: rgba(255, 255, 255, 0.5);
  }

  .zoom-protip:hover .zoom-protip-label,
  .zoom-protip:hover .zoom-protip-text {
    color: rgba(255, 255, 255, 0.82);
  }
</style>
