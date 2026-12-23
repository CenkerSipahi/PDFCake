<script lang="ts">
  import { PenTool, Trash2, Type, Upload, X } from 'lucide-svelte';
  import { t } from '../i18n';
  import {
    addSavedSignature,
    loadSavedSignatures,
    removeSavedSignature,
  } from '../storage';
  import type { SavedSignature } from '../types';

  interface Props {
    open: boolean;
    onClose: () => void;
    onSelectSignature: (dataUrl: string) => void;
  }

  let { open, onClose, onSelectSignature }: Props = $props();

  let mode = $state<'draw' | 'type' | 'upload'>('draw');
  let typedName = $state('');
  let label = $state('');
  let uploadedUrl = $state('');
  let savedList = $state<SavedSignature[]>(loadSavedSignatures());
  let canvasEl = $state<HTMLCanvasElement | null>(null);
  let drawing = $state(false);
  let hasStroke = $state(false);

  $effect(() => {
    if (open) {
      savedList = loadSavedSignatures();
      hasStroke = false;
      uploadedUrl = '';
    }
  });

  function getPos(e: PointerEvent, canvas: HTMLCanvasElement) {
    const r = canvas.getBoundingClientRect();
    return {
      x: ((e.clientX - r.left) / r.width) * canvas.width,
      y: ((e.clientY - r.top) / r.height) * canvas.height,
    };
  }

  function handleDown(e: PointerEvent) {
    if (!canvasEl) return;
    const ctx = canvasEl.getContext('2d');
    if (!ctx) return;
    canvasEl.setPointerCapture(e.pointerId);
    drawing = true;
    hasStroke = true;
    const pt = getPos(e, canvasEl);
    ctx.strokeStyle = '#1f242d';
    ctx.lineWidth = 3;
    ctx.lineCap = 'round';
    ctx.lineJoin = 'round';
    ctx.beginPath();
    ctx.moveTo(pt.x, pt.y);
  }

  function handleMove(e: PointerEvent) {
    if (!drawing || !canvasEl) return;
    const ctx = canvasEl.getContext('2d');
    if (!ctx) return;
    const pt = getPos(e, canvasEl);
    ctx.lineTo(pt.x, pt.y);
    ctx.stroke();
  }

  function handleUp() {
    drawing = false;
  }

  function clearCanvas() {
    if (!canvasEl) return;
    const ctx = canvasEl.getContext('2d');
    ctx?.clearRect(0, 0, canvasEl.width, canvasEl.height);
    hasStroke = false;
  }

  function renderTypedSignature(): string {
    const off = document.createElement('canvas');
    off.width = 480;
    off.height = 140;
    const ctx = off.getContext('2d');
    if (!ctx) return '';
    ctx.clearRect(0, 0, off.width, off.height);
    ctx.fillStyle = '#1f242d';
    ctx.font = 'italic 54px Georgia, "Times New Roman", serif';
    ctx.textBaseline = 'middle';
    ctx.fillText(typedName.trim(), 24, 72, 432);
    return off.toDataURL('image/png');
  }

  function handleUpload(e: Event) {
    const file = (e.currentTarget as HTMLInputElement).files?.[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => {
      if (typeof reader.result === 'string') {
        uploadedUrl = reader.result;
      }
    };
    reader.readAsDataURL(file);
  }

  function handleConfirm() {
    let dataUrl = '';
    if (mode === 'draw' && canvasEl && hasStroke) {
      dataUrl = canvasEl.toDataURL('image/png');
    } else if (mode === 'type' && typedName.trim()) {
      dataUrl = renderTypedSignature();
    } else if (mode === 'upload' && uploadedUrl) {
      dataUrl = uploadedUrl;
    }
    if (!dataUrl) return;
    savedList = addSavedSignature(label || typedName || 'Signature', dataUrl);
    onSelectSignature(dataUrl);
    onClose();
  }

  function handleDeleteSaved(id: string) {
    savedList = removeSavedSignature(id);
  }
</script>

{#if open}
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-4 backdrop-blur-[1px]"
    role="presentation"
    onclick={(e) => {
      if (e.target === e.currentTarget) onClose();
    }}
  >
    <div
      role="dialog"
      aria-modal="true"
      aria-label={$t.signatureTitle}
      class="w-full max-w-[560px] rounded-xl border border-line bg-surface shadow-popover"
    >
      <div class="flex items-center justify-between border-b border-line px-4 py-3">
        <div class="flex items-center gap-2 text-sm font-semibold text-ink">
          <PenTool size={16} class="text-accent" />
          <span>{$t.signatureTitle}</span>
        </div>
        <button
          type="button"
          onclick={onClose}
          class="inline-flex h-7 w-7 items-center justify-center rounded-md text-ink-muted hover:bg-subtle hover:text-ink"
          aria-label={$t.close}
        >
          <X size={15} />
        </button>
      </div>

      <div class="flex border-b border-line px-4 pt-2 text-xs">
        <button
          type="button"
          onclick={() => (mode = 'draw')}
          class={[
            'flex items-center gap-1.5 border-b-2 px-3 pb-2 font-medium transition-colors',
            mode === 'draw' ? 'border-accent text-ink' : 'border-transparent text-ink-muted hover:text-ink',
          ].join(' ')}
        >
          <PenTool size={13} /> {$t.signatureTabDraw}
        </button>
        <button
          type="button"
          onclick={() => (mode = 'type')}
          class={[
            'flex items-center gap-1.5 border-b-2 px-3 pb-2 font-medium transition-colors',
            mode === 'type' ? 'border-accent text-ink' : 'border-transparent text-ink-muted hover:text-ink',
          ].join(' ')}
        >
          <Type size={13} /> {$t.signatureTabType}
        </button>
        <button
          type="button"
          onclick={() => (mode = 'upload')}
          class={[
            'flex items-center gap-1.5 border-b-2 px-3 pb-2 font-medium transition-colors',
            mode === 'upload' ? 'border-accent text-ink' : 'border-transparent text-ink-muted hover:text-ink',
          ].join(' ')}
        >
          <Upload size={13} /> {$t.signatureTabUpload}
        </button>
      </div>

      <div class="space-y-4 p-4">
        {#if mode === 'draw'}
          <div class="relative overflow-hidden rounded-lg border border-dashed border-line bg-white">
            <canvas
              bind:this={canvasEl}
              width="500"
              height="160"
              onpointerdown={handleDown}
              onpointermove={handleMove}
              onpointerup={handleUp}
              onpointercancel={handleUp}
              class="h-[160px] w-full cursor-crosshair touch-none"
            ></canvas>
            <button
              type="button"
              onclick={clearCanvas}
              class="absolute right-2 top-2 rounded border border-neutral-300 bg-white/90 px-2 py-0.5 text-[11px] font-medium text-neutral-700 hover:bg-neutral-100"
            >
              {$t.signatureClear}
            </button>
          </div>
        {:else if mode === 'type'}
          <div class="space-y-2">
            <input
              type="text"
              bind:value={typedName}
              placeholder={$t.signatureNamePlaceholder}
              class="w-full rounded-lg border border-line bg-canvas px-3 py-2 text-sm text-ink focus:border-accent focus:outline-none"
            />
            <div class="flex h-[100px] items-center justify-center rounded-lg border border-line bg-white px-4 font-serif text-4xl italic text-[#1f242d]">
              {typedName.trim() || 'Cenker Sipahi'}
            </div>
          </div>
        {:else}
          <div class="space-y-2">
            <p class="text-xs text-ink-muted">{$t.signatureUploadHint}</p>
            <input
              type="file"
              accept="image/png"
              onchange={handleUpload}
              class="block w-full text-xs text-ink-muted file:mr-3 file:rounded-md file:border file:border-line file:bg-canvas file:px-3 file:py-1.5 file:text-xs file:font-medium file:text-ink hover:file:bg-subtle"
            />
            {#if uploadedUrl}
              <div class="flex h-[100px] items-center justify-center rounded-lg border border-line bg-white p-2">
                <img src={uploadedUrl} alt="Signature preview" class="max-h-full max-w-full object-contain" />
              </div>
            {/if}
          </div>
        {/if}

        <div class="flex items-center gap-2">
          <input
            type="text"
            bind:value={label}
            placeholder={$t.signatureLabelPlaceholder}
            class="min-w-0 flex-1 rounded-lg border border-line bg-canvas px-3 py-1.5 text-xs text-ink focus:border-accent focus:outline-none"
          />
          <button
            type="button"
            onclick={handleConfirm}
            class="inline-flex h-8 shrink-0 items-center gap-1.5 rounded-lg bg-accent-solid px-4 text-xs font-medium text-accent-ink hover:bg-accent-hover"
          >
            {$t.signatureSaveUse}
          </button>
        </div>

        {#if savedList.length > 0}
          <div class="border-t border-line pt-3">
            <p class="mb-2 text-[11px] font-semibold uppercase tracking-wide text-ink-muted">
              {$t.signatureSavedList}
            </p>
            <div class="grid grid-cols-2 gap-2">
              {#each savedList as sig (sig.id)}
                <div class="flex items-center gap-2 rounded-lg border border-line bg-canvas p-1.5">
                  <button
                    type="button"
                    onclick={() => {
                      onSelectSignature(sig.dataUrl);
                      onClose();
                    }}
                    class="flex h-10 min-w-0 flex-1 items-center justify-center rounded bg-white p-1 hover:ring-1 hover:ring-accent"
                    title={$t.signatureUse}
                  >
                    <img src={sig.dataUrl} alt={sig.label} class="max-h-full max-w-full object-contain" />
                  </button>
                  <button
                    type="button"
                    onclick={() => handleDeleteSaved(sig.id)}
                    class="inline-flex h-7 w-7 shrink-0 items-center justify-center rounded text-ink-muted hover:bg-subtle hover:text-accent"
                    title={$t.signatureDelete}
                    aria-label={$t.signatureDelete}
                  >
                    <Trash2 size={13} />
                  </button>
                </div>
              {/each}
            </div>
          </div>
        {/if}
      </div>
    </div>
  </div>
{/if}
