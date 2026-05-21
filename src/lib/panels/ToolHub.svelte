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
    flex-direction: row;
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
    color: #bdbdbd;
    cursor: pointer;
    font-size: 14px;
    line-height: 1;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    transition: background-color 120ms ease, color 120ms ease, transform 120ms ease;
  }

  button .mdi { font-size: 18px; line-height: 1; }

  button:hover {
    background: #323232;
    color: #ededed;
  }

  button.active {
    background: #3a3a3a;
    color: #f2f2f2;
  }

  button:active {
    transform: translateY(1px);
    background: #3a3a3a;
  }

  .tool-hub-divider {
    width: 1px;
    height: 22px;
    align-self: center;
    margin: 0 3px;
    background: rgba(255, 255, 255, 0.14);
  }
</style>
