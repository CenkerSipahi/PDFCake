<script lang="ts">
  import { ShieldOff, X } from 'lucide-svelte';
  import { t } from '../i18n';
  import { getMetadata, savePdfBytes, stripMetadata } from '../pdf/bridge';
  import type { PdfMetadata, PdfTab } from '../types';

  interface Props {
    open: boolean;
    activeTab: PdfTab | null;
    onClose: () => void;
    onMetadataStripped: (tabId: string, cleanBytes: Uint8Array) => void;
    onStatus: (message: string, isError?: boolean) => void;
  }

  let { open, activeTab, onClose, onMetadataStripped, onStatus }: Props = $props();

  let metadata = $state<PdfMetadata | null>(null);
  let loading = $state(false);
  let stripping = $state(false);
  let errorMsg = $state('');

  $effect(() => {
    if (open && activeTab) {
      errorMsg = '';
      loading = true;
      void getMetadata({ bytes: activeTab.bytes, filePath: activeTab.filePath })
        .then((res) => {
          metadata = res;
        })
        .catch(() => {
          errorMsg = $t.errorMetadata;
        })
        .finally(() => {
          loading = false;
        });
    } else if (!open) {
      metadata = null;
    }
  });

  function handleKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      event.preventDefault();
      onClose();
    }
  }

  async function handleStripAndSave() {
    if (!activeTab) return;
    stripping = true;
    errorMsg = '';
    try {
      const clean = await stripMetadata({
        bytes: activeTab.bytes,
        filePath: activeTab.filePath,
      });
      const stem = activeTab.title.replace(/\.pdf$/i, '');
      const saved = await savePdfBytes(clean, `${stem}-clean.pdf`);
      if (saved) {
        onMetadataStripped(activeTab.id, clean);
        metadata = await getMetadata({ bytes: clean });
        onStatus($t.statusStripped);
      }
    } catch {
      errorMsg = $t.errorMetadata;
    } finally {
      stripping = false;
    }
  }

  const rows = $derived.by(() => {
    if (!metadata) return [];
    return [
      { label: $t.metaTitle, value: metadata.title },
      { label: $t.metaAuthor, value: metadata.author },
      { label: $t.metaSubject, value: metadata.subject },
      { label: $t.metaKeywords, value: metadata.keywords },
      { label: $t.metaCreator, value: metadata.creator },
      { label: $t.metaProducer, value: metadata.producer },
      { label: $t.metaPages, value: String(metadata.pageCount) },
    ];
  });
</script>

{#if open}
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/30 p-4 backdrop-blur-[1px]"
    role="presentation"
    onclick={(e) => {
      if (e.target === e.currentTarget) onClose();
    }}
    onkeydown={handleKeydown}
  >
    <div
      role="dialog"
      aria-modal="true"
      aria-label={$t.metadataTitle}
      class="flex w-full max-w-[460px] flex-col overflow-hidden rounded-xl border border-line bg-surface shadow-popover"
    >
      <div class="flex items-center justify-between border-b border-line px-4 py-3">
        <h2 class="text-sm font-semibold text-ink">{$t.metadataTitle}</h2>
        <button
          type="button"
          onclick={onClose}
          class="inline-flex h-7 w-7 items-center justify-center rounded-md text-ink-muted hover:bg-subtle hover:text-ink"
          aria-label={$t.close}
        >
          <X size={16} strokeWidth={1.75} />
        </button>
      </div>

      <div class="p-4">
        {#if errorMsg}
          <div
            class="mb-3 rounded-md border border-accent/40 bg-accent-soft px-3 py-2 text-xs text-ink"
            role="alert"
          >
            {errorMsg}
          </div>
        {/if}

        {#if loading}
          <p class="py-8 text-center text-xs text-ink-muted">{$t.loading}</p>
        {:else if metadata}
          <dl class="divide-y divide-line rounded-lg border border-line bg-canvas">
            {#each rows as row}
              <div class="grid grid-cols-[128px_1fr] gap-3 px-3 py-2 text-xs">
                <dt class="font-medium text-ink-muted">{row.label}</dt>
                <dd
                  class="break-words text-ink"
                  class:italic={!row.value}
                  class:text-ink-muted={!row.value}
                  class:tabular-nums={row.label === $t.metaPages}
                >
                  {row.value || $t.metaEmpty}
                </dd>
              </div>
            {/each}
          </dl>

          <p class="mt-3 text-[11px] leading-relaxed text-ink-muted">
            {$t.stripMetadataHelp}
          </p>

          <div class="mt-4 flex items-center justify-between gap-2">
            <button
              type="button"
              disabled={stripping}
              onclick={handleStripAndSave}
              class="inline-flex h-8 items-center gap-1.5 rounded-md bg-accent-solid px-3 text-xs font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50"
            >
              <ShieldOff size={13} strokeWidth={2} />
              {stripping ? $t.loading : $t.stripMetadataButton}
            </button>

            <button
              type="button"
              onclick={onClose}
              class="h-8 rounded-md border border-line px-3 text-xs font-medium text-ink-muted hover:bg-subtle hover:text-ink"
            >
              {$t.close}
            </button>
          </div>
        {/if}
      </div>
    </div>
  </div>
{/if}
