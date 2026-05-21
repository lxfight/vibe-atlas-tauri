<script lang="ts">
  import { dialog, resolveDialog } from '$lib/stores/dialog.svelte';

  let input: HTMLInputElement | undefined = $state();
  let value = $state('');
  let checked = $state(false);

  $effect(() => {
    if (dialog.open) {
      value = dialog.defaultValue;
      checked = dialog.checkboxValue;
      setTimeout(() => {
        input?.focus();
        if (dialog.inputType !== 'password') input?.select();
      }, 0);
    }
  });

  function confirm() {
    if (dialog.type === 'text') {
      const v = dialog.inputType === 'password' ? value : value.trim();
      resolveDialog(v ? v : null, checked);
    } else {
      resolveDialog('', checked);
    }
  }
  function cancel() { resolveDialog(null); }
  function onKey(e: KeyboardEvent) {
    if (e.key === 'Enter') { e.preventDefault(); confirm(); }
    else if (e.key === 'Escape') { e.preventDefault(); cancel(); }
  }
</script>

{#if dialog.open}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="overlay" onclick={cancel}>
    <div class="card" onclick={(e) => e.stopPropagation()} role="dialog" aria-modal="true" tabindex="-1">
      <div class="title">{dialog.title}</div>
      {#if dialog.message}<div class="message">{dialog.message}</div>{/if}
      {#if dialog.type === 'text'}
        <input
          bind:this={input}
          bind:value
          type={dialog.inputType}
          autocomplete={dialog.inputType === 'password' ? 'new-password' : 'off'}
          spellcheck="false"
          onkeydown={onKey}
        />
      {/if}
      {#if dialog.showCheckbox}
        <label class="check">
          <input type="checkbox" bind:checked />
          <span>{dialog.checkboxLabel}</span>
        </label>
      {/if}
      <div class="actions">
        <button type="button" class="ghost" onclick={cancel}>{dialog.cancelText}</button>
        <button type="button" class="primary" onclick={confirm}>{dialog.confirmText}</button>
      </div>
    </div>
  </div>
{/if}

<style>
  .overlay {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.55);
    z-index: 5000;
    display: grid;
    place-items: center;
  }
  .card {
    width: 360px;
    max-width: calc(100vw - 40px);
    background: #181c24;
    border: 1px solid #2a2f3a;
    border-radius: 10px;
    padding: 18px;
    box-shadow: 0 24px 60px rgba(0, 0, 0, 0.5);
    color: #e4e6eb;
    font-size: 13px;
  }
  .title { font-size: 15px; font-weight: 600; margin-bottom: 8px; }
  .message { opacity: 0.7; margin-bottom: 12px; font-size: 12px; }
  input[type='text'], input[type='password'] {
    width: 100%;
    background: #11141a;
    border: 1px solid #2a2f3a;
    color: #fff;
    padding: 8px 10px;
    border-radius: 6px;
    outline: none;
    font: inherit;
  }
  input[type='text']:focus, input[type='password']:focus { border-color: #3b8eea; }
  .check {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-top: 10px;
    font-size: 12px;
    opacity: 0.85;
    cursor: pointer;
  }
  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 14px;
  }
  .actions button {
    padding: 6px 14px;
    border-radius: 6px;
    border: none;
    cursor: pointer;
    font: inherit;
  }
  .ghost { background: transparent; color: #c5c7cd; border: 1px solid #2a2f3a; }
  .ghost:hover { background: #2a2f3a; color: #fff; }
  .primary { background: #2472c8; color: #fff; }
  .primary:hover { background: #3b8eea; }
</style>
