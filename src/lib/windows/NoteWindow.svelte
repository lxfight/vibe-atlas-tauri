<script lang="ts">
  import {
    bringNoteToFront,
    moveNote,
    resizeNote,
    setNoteText,
    MIN_NOTE_HEIGHT,
    MIN_NOTE_WIDTH,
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

  // 自由 resize（右下角）
  let resizeOrigin: { clientX: number; clientY: number; width: number; height: number } | null = null;
  function onResizePointerDown(e: PointerEvent) {
    if (e.button !== 0) return;
    bringNoteToFront(note.id);
    resizeOrigin = { clientX: e.clientX, clientY: e.clientY, width: note.width, height: note.height };
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    e.preventDefault();
    e.stopPropagation();
  }
  function onResizePointerMove(e: PointerEvent) {
    if (!resizeOrigin) return;
    const dx = (e.clientX - resizeOrigin.clientX) / viewport.scale;
    const dy = (e.clientY - resizeOrigin.clientY) / viewport.scale;
    resizeNote(
      note.id,
      Math.max(MIN_NOTE_WIDTH, resizeOrigin.width + dx),
      Math.max(MIN_NOTE_HEIGHT, resizeOrigin.height + dy),
    );
  }
  function onResizePointerUp(e: PointerEvent) {
    if (!resizeOrigin) return;
    resizeOrigin = null;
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
  style:height={`${note.height}px`}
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
  ></textarea>

  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="resize-handle"
    title="拖动调整大小"
    onpointerdown={onResizePointerDown}
    onpointermove={onResizePointerMove}
    onpointerup={onResizePointerUp}
    onpointercancel={onResizePointerUp}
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
    min-height: 80px;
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
    min-height: 0;
    border: none;
    background: transparent;
    color: inherit;
    resize: none;
    padding: 8px 10px;
    font-family: inherit;
    outline: none;
  }
  .resize-handle {
    position: absolute;
    right: 0;
    bottom: 0;
    width: 16px;
    height: 16px;
    cursor: nwse-resize;
    touch-action: none;
    background: linear-gradient(135deg, transparent 50%, rgba(0,0,0,0.18) 50%, rgba(0,0,0,0.18) 70%, transparent 70%);
  }
  .resize-handle:hover {
    background: linear-gradient(135deg, transparent 50%, rgba(0,0,0,0.32) 50%, rgba(0,0,0,0.32) 70%, transparent 70%);
  }
</style>
