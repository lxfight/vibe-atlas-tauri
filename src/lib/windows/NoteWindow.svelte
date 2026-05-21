<script lang="ts">
  import {
    bringNoteToFront,
    moveNote,
    resizeNoteWidth,
    setNoteText,
    type NoteView,
  } from '$lib/stores/notes.svelte';
  import { viewport } from '$lib/stores/viewport.svelte';
  import { notifyChange } from '$lib/stores/workspace.svelte';

  interface Props {
    note: NoteView;
    onDelete?: () => void;
  }
  let { note, onDelete }: Props = $props();

  // 拖动
  let dragOrigin: { clientX: number; clientY: number; left: number; top: number } | null = null;

  function onHeaderPointerDown(e: PointerEvent) {
    if (e.button !== 0) return;
    if ((e.target as HTMLElement).closest('.note-close')) return;
    bringNoteToFront(note.id);
    dragOrigin = {
      clientX: e.clientX,
      clientY: e.clientY,
      left: note.left,
      top: note.top,
    };
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    e.preventDefault();
    e.stopPropagation();
  }
  function onHeaderPointerMove(e: PointerEvent) {
    if (!dragOrigin) return;
    const dx = (e.clientX - dragOrigin.clientX) / viewport.scale;
    const dy = (e.clientY - dragOrigin.clientY) / viewport.scale;
    moveNote(note.id, dragOrigin.left + dx, dragOrigin.top + dy);
  }
  function onHeaderPointerUp(e: PointerEvent) {
    if (!dragOrigin) return;
    dragOrigin = null;
    try { (e.currentTarget as HTMLElement).releasePointerCapture(e.pointerId); } catch { /* ignore */ }
    notifyChange();
  }

  // 宽度 resize（右下角）
  let widthOrigin: { clientX: number; width: number } | null = null;
  function onWidthPointerDown(e: PointerEvent) {
    if (e.button !== 0) return;
    bringNoteToFront(note.id);
    widthOrigin = { clientX: e.clientX, width: note.width };
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    e.preventDefault();
    e.stopPropagation();
  }
  function onWidthPointerMove(e: PointerEvent) {
    if (!widthOrigin) return;
    const dx = (e.clientX - widthOrigin.clientX) / viewport.scale;
    resizeNoteWidth(note.id, widthOrigin.width + dx);
  }
  function onWidthPointerUp(e: PointerEvent) {
    if (!widthOrigin) return;
    widthOrigin = null;
    try { (e.currentTarget as HTMLElement).releasePointerCapture(e.pointerId); } catch { /* ignore */ }
    notifyChange();
  }

  function onTextInput(e: Event) {
    const v = (e.target as HTMLTextAreaElement).value;
    setNoteText(note.id, v);
  }
  function onTextBlur() {
    notifyChange();
  }
  function onClick() { bringNoteToFront(note.id); }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="note"
  style:left={`${note.left}px`}
  style:top={`${note.top}px`}
  style:width={`${note.width}px`}
  style:z-index={note.zIndex}
  style:background-color={note.color}
  onpointerdown={onClick}
>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="note-header"
    onpointerdown={onHeaderPointerDown}
    onpointermove={onHeaderPointerMove}
    onpointerup={onHeaderPointerUp}
    onpointercancel={onHeaderPointerUp}
  >
    <button class="note-close" type="button" onclick={onDelete} title="删除便签">×</button>
  </div>

  <textarea
    class="note-text"
    style:font-size={`${note.fontSize}px`}
    value={note.text}
    oninput={onTextInput}
    onblur={onTextBlur}
    placeholder="输入内容…"
    rows="3"
  ></textarea>

  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="width-handle"
    title="拖动调整宽度"
    onpointerdown={onWidthPointerDown}
    onpointermove={onWidthPointerMove}
    onpointerup={onWidthPointerUp}
    onpointercancel={onWidthPointerUp}
  ></div>
</div>

<style>
  .note {
    position: absolute;
    display: flex;
    flex-direction: column;
    border-radius: 6px;
    color: #1e1e1e;
    box-shadow: 0 6px 18px rgba(0, 0, 0, 0.25);
    overflow: hidden;
    min-width: 120px;
  }
  .note-header {
    flex: 0 0 auto;
    display: flex;
    align-items: center;
    justify-content: flex-end;
    padding: 4px 6px;
    background: rgba(0, 0, 0, 0.06);
    cursor: grab;
    touch-action: none;
    user-select: none;
  }
  .note-header:active { cursor: grabbing; }
  .note-close {
    background: transparent;
    border: none;
    color: rgba(0, 0, 0, 0.6);
    width: 18px;
    height: 18px;
    border-radius: 3px;
    cursor: pointer;
    font-size: 14px;
    line-height: 1;
  }
  .note-close:hover { background: rgba(0, 0, 0, 0.12); color: #000; }
  .note-text {
    flex: 1 1 auto;
    min-height: 60px;
    border: none;
    background: transparent;
    color: inherit;
    resize: vertical;
    padding: 8px 10px;
    font-family: inherit;
    outline: none;
  }
  .width-handle {
    position: absolute;
    right: 0;
    bottom: 0;
    width: 14px;
    height: 14px;
    cursor: ew-resize;
    touch-action: none;
    background: linear-gradient(135deg, transparent 50%, rgba(0,0,0,0.18) 50%, rgba(0,0,0,0.18) 70%, transparent 70%);
  }
</style>
