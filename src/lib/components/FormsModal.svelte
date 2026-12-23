<script lang="ts">
  import { ClipboardList, X } from 'lucide-svelte';
  import { t } from '../i18n';
  import type { FormFieldInfo, PdfTab } from '../types';

  interface Props {
    open: boolean;
    activeTab: PdfTab | null;
    onClose: () => void;
    onBytesUpdated: (tabId: string, nextBytes: Uint8Array) => void;
    onStatus: (message: string, isError?: boolean) => void;
  }

  let { open, activeTab, onClose, onBytesUpdated, onStatus }: Props = $props();

  let fields = $state<FormFieldInfo[]>([]);
  let values = $state<Record<string, string | boolean>>({});
  let flatten = $state(false);
  let loading = $state(false);

  $effect(() => {
    if (!open || !activeTab) return;
    loading = true;
    import('../pdf/webOps')
      .then(({ inspectFormFields }) => inspectFormFields(activeTab.bytes))
      .then((list) => {
        fields = list;
        const map: Record<string, string | boolean> = {};
        for (const f of list) map[f.name] = f.value;
        values = map;
      })
      .catch(() => {
        fields = [];
      })
      .finally(() => {
        loading = false;
      });
  });

  async function handleApply() {
    if (!activeTab) return;
    loading = true;
    try {
      const { fillFormFields } = await import('../pdf/webOps');
      const next = await fillFormFields(activeTab.bytes, values, flatten);
      onBytesUpdated(activeTab.id, next);
      onStatus($t.statusFormsApplied, false);
      onClose();
    } catch {
      onStatus($t.errorForms, true);
    } finally {
      loading = false;
    }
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
      aria-label={$t.formsTitle}
      class="flex max-h-[85vh] w-full max-w-[540px] flex-col rounded-xl border border-line bg-surface shadow-popover"
    >
      <div class="flex items-center justify-between border-b border-line px-4 py-3">
        <div class="flex items-center gap-2 text-sm font-semibold text-ink">
          <ClipboardList size={16} class="text-accent" />
          <span>{$t.formsTitle}</span>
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

      <div class="min-h-0 flex-1 space-y-3 overflow-y-auto p-4 text-xs">
        <p class="leading-relaxed text-ink-muted">{$t.formsDescription}</p>

        {#if loading}
          <p class="py-6 text-center text-ink-muted">{$t.loading}</p>
        {:else if fields.length === 0}
          <div class="rounded-lg border border-dashed border-line bg-canvas px-4 py-8 text-center text-ink-muted">
            {$t.formsEmpty}
          </div>
        {:else}
          <div class="space-y-3">
            {#each fields as field (field.name)}
              <div class="rounded-lg border border-line bg-canvas p-2.5">
                <label class="block font-medium text-ink">
                  <span class="mb-1 flex items-center justify-between">
                    <span>{field.name}</span>
                    <span class="rounded bg-subtle px-1.5 py-0.5 text-[10px] font-normal uppercase text-ink-muted">
                      {field.type}
                    </span>
                  </span>

                  {#if field.type === 'text'}
                    <input
                      type="text"
                      disabled={field.readOnly}
                      value={String(values[field.name] ?? '')}
                      oninput={(e) => {
                        values = { ...values, [field.name]: (e.currentTarget as HTMLInputElement).value };
                      }}
                      class="w-full rounded border border-line bg-surface px-2.5 py-1.5 text-ink focus:border-accent focus:outline-none disabled:opacity-50"
                    />
                  {:else if field.type === 'checkbox'}
                    <span class="mt-1 inline-flex items-center gap-2 text-ink-muted">
                      <input
                        type="checkbox"
                        disabled={field.readOnly}
                        checked={Boolean(values[field.name])}
                        onchange={(e) => {
                          values = { ...values, [field.name]: (e.currentTarget as HTMLInputElement).checked };
                        }}
                        class="accent-[#D95D39]"
                      />
                      {Boolean(values[field.name]) ? 'Checked' : 'Unchecked'}
                    </span>
                  {:else}
                    <select
                      disabled={field.readOnly}
                      value={String(values[field.name] ?? '')}
                      onchange={(e) => {
                        values = { ...values, [field.name]: (e.currentTarget as HTMLSelectElement).value };
                      }}
                      class="w-full rounded border border-line bg-surface px-2.5 py-1.5 text-ink focus:border-accent focus:outline-none disabled:opacity-50"
                    >
                      {#each field.options ?? [] as opt (opt)}
                        <option value={opt}>{opt}</option>
                      {/each}
                    </select>
                  {/if}
                </label>
              </div>
            {/each}
          </div>

          <label class="flex items-center gap-2 pt-1 text-ink">
            <input type="checkbox" bind:checked={flatten} class="accent-[#D95D39]" />
            <span>{$t.formsFlattenLabel}</span>
          </label>
        {/if}
      </div>

      <div class="flex items-center justify-end gap-2 border-t border-line px-4 py-3">
        <button
          type="button"
          onclick={onClose}
          class="h-8 rounded-md border border-line bg-canvas px-3 text-xs font-medium text-ink hover:bg-subtle"
        >
          {$t.cancel}
        </button>
        <button
          type="button"
          disabled={loading || fields.length === 0}
          onclick={() => void handleApply()}
          class="h-8 rounded-md bg-accent-solid px-4 text-xs font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50"
        >
          {$t.formsApplyButton}
        </button>
      </div>
    </div>
  </div>
{/if}
