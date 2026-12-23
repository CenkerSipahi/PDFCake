<script lang="ts">
  import { Layers3, Plus, Trash2, X } from 'lucide-svelte';
  import { t } from '../i18n';
  import {
    addWatermark,
    compressPdf,
    encryptPdf,
    isTauri,
    openPdfFiles,
    pickOutputDirectory,
    savePdfBytes,
    stripMetadata,
    writeBytesToPath,
  } from '../pdf/bridge';
  import type { PdfTab } from '../types';

  interface Props {
    open: boolean;
    tabs: PdfTab[];
    onClose: () => void;
    onStatus: (message: string, isError?: boolean) => void;
  }

  let { open, tabs, onClose, onStatus }: Props = $props();

  interface BatchItem {
    id: string;
    name: string;
    bytes: Uint8Array;
    filePath?: string;
    status: 'pending' | 'ok' | 'error';
    detail: string;
  }

  let items = $state<BatchItem[]>([]);
  let action = $state<'compress' | 'strip' | 'watermark' | 'encrypt'>('compress');
  let wmText = $state('CONFIDENTIAL');
  let encPassword = $state('');
  let running = $state(false);
  let doneCount = $state(0);

  async function addFiles() {
    const files = await openPdfFiles(true);
    items = [
      ...items,
      ...files.map((f, i) => ({
        id: `${Date.now()}-${i}-${Math.random().toString(36).slice(2, 6)}`,
        name: f.name,
        bytes: f.bytes,
        filePath: f.filePath,
        status: 'pending' as const,
        detail: '',
      })),
    ];
  }

  function addOpenTabs() {
    items = [
      ...items,
      ...tabs.map((tab, i) => ({
        id: `${Date.now()}-tab-${i}-${tab.id}`,
        name: tab.title,
        bytes: tab.bytes,
        filePath: tab.filePath,
        status: 'pending' as const,
        detail: '',
      })),
    ];
  }

  async function runBatch() {
    if (items.length === 0) return;
    running = true;
    doneCount = 0;
    const outDir = isTauri() ? await pickOutputDirectory() : null;
    if (isTauri() && !outDir) {
      running = false;
      return;
    }

    for (let i = 0; i < items.length; i++) {
      const it = items[i];
      const stem = it.name.replace(/\.pdf$/i, '');
      const suffix =
        action === 'compress' ? 'compressed' : action === 'strip' ? 'clean' : action === 'watermark' ? 'watermarked' : 'encrypted';
      const outName = `${stem}-${suffix}.pdf`;
      try {
        if (action === 'encrypt') {
          if (!isTauri() || !it.filePath || !outDir || !encPassword.trim()) {
            throw new Error('Requires desktop file path, output folder & password');
          }
          const sep = outDir.includes('\\') ? '\\' : '/';
          await encryptPdf(it.filePath, `${outDir}${sep}${outName}`, encPassword, encPassword);
          items[i] = { ...it, status: 'ok', detail: outName };
        } else {
          let outBytes: Uint8Array;
          let detail = outName;
          if (action === 'compress') {
            const r = await compressPdf({ bytes: it.bytes, filePath: it.filePath }, 'web');
            outBytes = r.bytes;
            detail = `-${r.result.savedPercent}%`;
          } else if (action === 'strip') {
            outBytes = await stripMetadata({ bytes: it.bytes, filePath: it.filePath });
          } else {
            const sep = outDir ? (outDir.includes('\\') ? '\\' : '/') : '/';
            const rustOut = outDir && isTauri() && it.filePath ? `${outDir}${sep}${outName}` : undefined;
            outBytes = await addWatermark(
              { bytes: it.bytes, filePath: it.filePath },
              { text: wmText, opacity: 0.22, angle: 45 },
              rustOut,
            );
            if (rustOut) {
              items[i] = { ...it, status: 'ok', detail: outName };
              doneCount = i + 1;
              continue;
            }
          }
          if (outDir && isTauri()) {
            const sep = outDir.includes('\\') ? '\\' : '/';
            await writeBytesToPath(`${outDir}${sep}${outName}`, outBytes);
          } else {
            await savePdfBytes(outBytes, outName);
          }
          items[i] = { ...it, status: 'ok', detail };
        }
      } catch (err) {
        items[i] = { ...it, status: 'error', detail: String(err) };
      }
      doneCount = i + 1;
    }
    running = false;
    onStatus(`${$t.batchDone} (${doneCount}/${items.length})`);
  }
</script>

{#if open}
  <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-4 " role="presentation" onclick={(e) => { if (e.target === e.currentTarget) onClose(); }}>
    <div role="dialog" aria-modal="true" aria-label={$t.batchTitle} class="flex max-h-[86vh] w-full max-w-[600px] flex-col rounded-[4px] border border-line bg-surface shadow-popover">
      <div class="flex items-center justify-between border-b border-line px-4 py-3">
        <div class="flex items-center gap-2 text-sm font-semibold text-ink"><Layers3 size={16} class="text-accent" /><span>{$t.batchTitle}</span></div>
        <button type="button" onclick={onClose} class="inline-flex h-7 w-7 items-center justify-center rounded-md text-ink-muted hover:bg-subtle hover:text-ink" aria-label={$t.close}><X size={15} /></button>
      </div>

      <div class="min-h-0 flex-1 space-y-3 overflow-y-auto p-4 text-xs">
        <p class="text-ink-muted">{$t.batchDescription}</p>
        <div class="flex flex-wrap gap-2">
          <button type="button" onclick={() => void addFiles()} class="inline-flex h-8 items-center gap-1.5 rounded-md border border-line bg-canvas px-3 text-ink hover:bg-subtle"><Plus size={13} /> {$t.batchAddFiles}</button>
          <button type="button" disabled={tabs.length === 0} onclick={addOpenTabs} class="inline-flex h-8 items-center gap-1.5 rounded-md border border-line bg-canvas px-3 text-ink hover:bg-subtle disabled:opacity-40">{$t.batchAddOpenTabs}</button>
          <select bind:value={action} class="ml-auto h-8 rounded-md border border-line bg-canvas px-2.5 text-ink">
            <option value="compress">{$t.batchActionCompress}</option>
            <option value="strip">{$t.batchActionStrip}</option>
            <option value="watermark">{$t.batchActionWatermark}</option>
            <option value="encrypt">{$t.batchActionEncrypt}</option>
          </select>
        </div>

        {#if action === 'watermark'}
          <input type="text" bind:value={wmText} placeholder={$t.watermarkTextLabel} class="w-full rounded border border-line bg-canvas px-2.5 py-1.5 text-ink" />
        {:else if action === 'encrypt'}
          <input type="password" bind:value={encPassword} placeholder={$t.passwordPlaceholder} class="w-full rounded border border-line bg-canvas px-2.5 py-1.5 text-ink" />
        {/if}

        {#if items.length > 0}
          <div class="divide-y divide-line rounded-lg border border-line bg-canvas">
            {#each items as item, idx (item.id)}
              <div class="flex items-center justify-between gap-2 px-3 py-2">
                <span class="min-w-0 flex-1 truncate font-medium text-ink">{item.name}</span>
                <span class={item.status === 'ok' ? 'text-emerald-600 dark:text-emerald-400' : item.status === 'error' ? 'text-red-600 dark:text-red-400' : 'text-ink-muted'}>
                  {item.detail || item.status}
                </span>
                <button type="button" onclick={() => (items = items.filter((_, i) => i !== idx))} class="text-ink-muted hover:text-accent"><Trash2 size={13} /></button>
              </div>
            {/each}
          </div>
          {#if running}
            <div class="h-1.5 overflow-hidden rounded-full bg-subtle">
              <div class="h-full bg-accent-solid transition-all" style={`width: ${Math.round((doneCount / items.length) * 100)}%`}></div>
            </div>
          {/if}
        {/if}
      </div>

      <div class="flex justify-end gap-2 border-t border-line px-4 py-3">
        <button type="button" onclick={onClose} class="h-8 rounded-md border border-line px-3 text-xs text-ink hover:bg-subtle">{$t.close}</button>
        <button type="button" disabled={running || items.length === 0} onclick={() => void runBatch()} class="h-8 rounded-md bg-accent-solid px-4 text-xs font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50">
          {running ? `${doneCount}/${items.length}...` : $t.batchRunBtn}
        </button>
      </div>
    </div>
  </div>
{/if}
