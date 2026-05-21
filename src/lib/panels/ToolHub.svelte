<script lang="ts">
  import { resetViewport, setTool, viewport } from '$lib/stores/viewport.svelte';

  interface Props {
    minimapVisible: boolean;
    onToggleMinimap: () => void;
    clipboardVisible?: boolean;
    onToggleClipboard?: () => void;
    sshVisible?: boolean;
    onToggleSsh?: () => void;
  }
  let { minimapVisible, onToggleMinimap, clipboardVisible = true, onToggleClipboard, sshVisible = false, onToggleSsh }: Props = $props();
</script>

<div class="tool-hub">
  <button type="button" onclick={resetViewport} title="复位视图" aria-label="复位视图">
    <span class="mdi mdi-crop-free" aria-hidden="true"></span>
  </button>
  <button
    type="button"
    class:active={viewport.tool === 'hover'}
    onclick={() => setTool('hover')}
    title="hover（拖拽窗口）"
    aria-label="hover"
  >
    <span class="mdi mdi-cursor-move" aria-hidden="true"></span>
  </button>
  <button
    type="button"
    class:active={viewport.tool === 'window'}
    onclick={() => setTool('window')}
    title="窗口（框选创建）"
    aria-label="窗口"
  >
    <span class="mdi mdi-window-maximize" aria-hidden="true"></span>
  </button>
  <span class="tool-hub-divider" aria-hidden="true"></span>
  {#if onToggleSsh}
    <button
      type="button"
      class:active={sshVisible}
      onclick={onToggleSsh}
      title="SSH servers"
      aria-label="SSH servers"
      aria-pressed={sshVisible}
    >
      <span class="mdi mdi-server-network" aria-hidden="true"></span>
    </button>
  {/if}
  <button
    type="button"
    class:active={minimapVisible}
    onclick={onToggleMinimap}
    title="显示/隐藏预览"
    aria-label="显示/隐藏预览"
    aria-pressed={minimapVisible}
  >
    <span class="mdi mdi-map-outline" aria-hidden="true"></span>
  </button>
  {#if onToggleClipboard}
    <button
      type="button"
      class:active={clipboardVisible}
      onclick={onToggleClipboard}
      title="显示/隐藏剪贴板"
      aria-label="显示/隐藏剪贴板"
      aria-pressed={clipboardVisible}
    >
      <span class="mdi mdi-clipboard-text-outline" aria-hidden="true"></span>
    </button>
  {/if}
</div>

<style>
  .tool-hub {
    display: inline-flex;
    flex-direction: column;
    gap: 2px;
    padding: 6px;
    background: rgba(20, 20, 20, 0.92);
    border-radius: 8px;
    box-shadow: 0 10px 28px rgba(0, 0, 0, 0.28);
  }

  button {
    width: 38px;
    height: 38px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: rgba(255, 255, 255, 0.62);
    cursor: pointer;
    font-size: 20px;
    line-height: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    transition: background-color 120ms ease, color 120ms ease;
  }

  button:hover {
    background: rgba(255, 255, 255, 0.08);
    color: rgba(255, 255, 255, 0.92);
  }

  button.active {
    background: rgba(59, 142, 234, 0.18);
    color: #3b8eea;
  }

  button:active {
    transform: scale(0.96);
  }

  .tool-hub-divider {
    width: 100%;
    height: 1px;
    background: rgba(255, 255, 255, 0.08);
    margin: 4px 0;
  }
</style>
