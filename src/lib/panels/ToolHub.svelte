<script lang="ts">
  import { resetViewport, setTool, viewport } from '$lib/stores/viewport.svelte';

  interface Props {
    minimapVisible: boolean;
    onToggleMinimap: () => void;
  }
  let { minimapVisible, onToggleMinimap }: Props = $props();
</script>

<div class="tool-hub">
  <button
    type="button"
    class:active={viewport.tool === 'hover'}
    onclick={() => setTool('hover')}
    title="Hover：可拖动窗口"
  >Hover</button>
  <button
    type="button"
    class:active={viewport.tool === 'window'}
    onclick={() => setTool('window')}
    title="Window：框选创建终端"
  >Window</button>
  <span class="divider" aria-hidden="true"></span>
  <button type="button" onclick={resetViewport} title="复位视图（pan 40,40 / scale 1）">Reset</button>
  <button
    type="button"
    class:active={minimapVisible}
    onclick={onToggleMinimap}
    title="切换 Minimap"
  >Map</button>
</div>

<style>
  .tool-hub {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 4px;
    background: rgba(20, 24, 32, 0.85);
    border: 1px solid #2a2f3a;
    border-radius: 8px;
    box-shadow: 0 6px 18px rgba(0, 0, 0, 0.4);
  }
  button {
    background: transparent;
    border: none;
    color: #c5c7cd;
    padding: 4px 10px;
    border-radius: 6px;
    cursor: pointer;
    font-size: 12px;
    transition: background 0.12s;
  }
  button:hover { background: #2a2f3a; color: #fff; }
  button.active { background: #2472c8; color: #fff; }
  .divider {
    width: 1px;
    height: 16px;
    background: #2a2f3a;
    margin: 0 2px;
  }
</style>
