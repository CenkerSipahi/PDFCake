<script lang="ts">
  import { GitCompare, Upload, X } from 'lucide-svelte';
  import { t } from '../i18n';
  import { comparePdfsRust, openPdfFiles } from '../pdf/bridge';
  import { extractAllPagesText, loadPdfDocument, type LoadedPdfDocument } from '../pdf/viewerEngine';
  import type { PageDiffResult, PdfTab } from '../types';

  interface Props {
    open: boolean;
    activeTab: PdfTab | null;
    activeDoc: LoadedPdfDocument | null;
    tabs: PdfTab[];
    onClose: () => void;
    onStatus: (message: string, isError?: boolean) => void;
  }

  let { open, activeTab, activeDoc, tabs, onClose, onStatus }: Props = $props();

  let otherName = $state('');
  let otherBytes = $state<Uint8Array | null>(null);
  let otherPath = $state<string | undefined>(undefined);
  let running = $state(false);
  let diffs = $state<PageDiffResult[]>([]);
  let hasRun = $state(false);

  const otherTabs = $derived(tabs.filter((item) => item.id !== activeTab?.id));
  const changedPages = $derived(diffs.filter((d) => d.additions > 0 || d.deletions > 0));
  const totalAdd = $derived(diffs.reduce((s, d) => s + d.additions, 0));
  const totalDel = $derived(diffs.reduce((s, d) => s + d.deletions, 0));

  async function pickOtherFile() {
    try {
      const files = await openPdfFiles(false);
      if (files[0]) {
        otherName = files[0].name;
        otherBytes = files[0].bytes;
        otherPath = files[0].filePath;
        hasRun = false;
      }
    } catch {
      onStatus($t.errorOpen, true);
    }
  }

  function selectOtherTab(id: string) {
    const found = tabs.find((x) => x.id === id);
    if (!found) return;
    otherName = found.title;
    otherBytes = found.bytes;
    otherPath = found.filePath;
    hasRun = false;
  }

  async function runCompare() {
    if (!activeDoc || !otherBytes) return;
    running = true;
    diffs = [];
    try {
      const rustDiff = await comparePdfsRust(activeTab?.filePath, otherPath);
      if (rustDiff) {
        diffs = rustDiff;
        hasRun = true;
        return;
      }
      const otherDoc = await loadPdfDocument(otherBytes);
      const [pagesA, pagesB] = await Promise.all([
        extractAllPagesText(activeDoc),
        extractAllPagesText(otherDoc),
      ]);
      void otherDoc.destroy();
      const { computeLineDiff } = await import('../pdf/webOps');
      const maxPages = Math.max(pagesA.length, pagesB.length);
      const out: PageDiffResult[] = [];
      for (let i = 0; i < maxPages; i++) {
        const res = computeLineDiff(pagesA[i] ?? '', pagesB[i] ?? '');
        out.push({ page: i + 1, ...res });
      }
      diffs = out;
      hasRun = true;
    } catch (err) {
      onStatus(String(err), true);
    } finally {
      running = false;
    }
  }
</script>

{#if open}
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/45 p-4 "
    role="presentation"
    onclick={(e) => { if (e.target === e.currentTarget) onClose(); }}
  >
    <div role="dialog" aria-modal="true" aria-label={$t.compareTitle} class="flex max-h-[88vh] w-full max-w-[780px] flex-col rounded-[4px] border border-line bg-surface shadow-popover">
      <div class="flex items-center justify-between border-b border-line px-4 py-3">
        <div class="flex items-center gap-2 text-sm font-semibold text-ink">
          <GitCompare size={16} class="text-accent" />
          <span>{$t.compareTitle}</span>
        </div>
        <button type="button" onclick={onClose} class="inline-flex h-7 w-7 items-center justify-center rounded-md text-ink-muted hover:bg-subtle hover:text-ink" aria-label={$t.close}>
          <X size={15} />
        </button>
      </div>

      <div class="space-y-3 border-b border-line bg-canvas px-4 py-3 text-xs">
        <p class="font-medium text-ink">{$t.compareSelectLabel} <span class="text-accent">{activeTab?.title ?? '-'}</span></p>
        <div class="flex flex-wrap items-center gap-2">
          <button type="button" onclick={() => void pickOtherFile()} class="inline-flex h-8 items-center gap-1.5 rounded-md border border-line bg-surface px-3 text-ink hover:bg-subtle">
            <Upload size={13} /> {$t.comparePickFile}
          </button>
          {#if otherTabs.length > 0}
            <select onchange={(e) => selectOtherTab((e.currentTarget as HTMLSelectElement).value)} class="h-8 rounded-md border border-line bg-surface px-2.5 text-ink">
              <option value="">-- Open tab --</option>
              {#each otherTabs as ot (ot.id)}
                <option value={ot.id}>{ot.title}</option>
              {/each}
            </select>
          {/if}
          {#if otherName}
            <span class="rounded bg-subtle px-2 py-1 font-medium text-ink">{otherName}</span>
          {/if}
          <button type="button" disabled={running || !otherBytes || !activeDoc} onclick={() => void runCompare()} class="ml-auto inline-flex h-8 items-center gap-1.5 rounded-md bg-accent-solid px-4 font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50">
            <GitCompare size={13} /> {running ? $t.loading : $t.compareRunBtn}
          </button>
        </div>
      </div>

      <div class="min-h-0 flex-1 overflow-y-auto p-4 text-xs">
        {#if hasRun}
          <div class="mb-3 flex flex-wrap items-center gap-2">
            <span class="rounded bg-subtle px-2 py-1 font-medium text-ink">
              {$t.compareChangedPages}: {changedPages.length} / {diffs.length}
            </span>
            <span class="rounded bg-emerald-500/15 px-2 py-1 font-semibold text-emerald-700 dark:text-emerald-300">+{totalAdd}</span>
            <span class="rounded bg-red-500/15 px-2 py-1 font-semibold text-red-700 dark:text-red-300">-{totalDel}</span>
          </div>

          {#if changedPages.length === 0}
            <div class="rounded-lg border border-dashed border-line bg-canvas p-6 text-center text-ink-muted">
              {$t.compareNoDiff}
            </div>
          {:else}
            <div class="space-y-3">
              {#each changedPages as pg (pg.page)}
                <div class="overflow-hidden rounded-lg border border-line">
                  <div class="flex items-center justify-between bg-canvas px-3 py-1.5 font-medium text-ink">
                    <span>{$t.pageLabel} {pg.page}</span>
                    <span class="text-[11px] text-ink-muted">+{pg.additions} / -{pg.deletions}</span>
                  </div>
                  <div class="max-h-56 overflow-y-auto font-mono text-[11px]">
                    {#each pg.lines as line, idx (idx)}
                      <div
                        class={[
                          'px-3 py-0.5 whitespace-pre-wrap break-words',
                          line.type === 'add' ? 'bg-emerald-500/15 text-emerald-900 dark:text-emerald-200' : '',
                          line.type === 'del' ? 'bg-red-500/15 text-red-900 dark:text-red-200 line-through' : '',
                          line.type === 'same' ? 'text-ink-muted' : '',
                        ].join(' ')}
                      >{line.type === 'add' ? '+ ' : line.type === 'del' ? '- ' : '  '}{line.text}</div>
                    {/each}
                  </div>
                </div>
              {/each}
            </div>
          {/if}
        {:else}
          <p class="py-8 text-center text-ink-muted">{$t.compareSelectLabel} {otherName || '...'}</p>
        {/if}
      </div>
    </div>
  </div>
{/if}
