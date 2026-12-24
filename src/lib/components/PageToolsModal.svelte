<script lang="ts">
  import {
    ArrowDown,
    ArrowUp,
    Crop,
    FileArchive,
    Hash,
    Image,
    Layers,
    LayoutGrid,
    Plus,
    Scissors,
    Trash2,
    X,
  } from 'lucide-svelte';
  import { t } from '../i18n';
  import {
    compressPdf,
    mergePdfs,
    openPdfFiles,
    saveImageBlob,
    savePdfBytes,
    splitPdf,
  } from '../pdf/bridge';
  import { exportPageToImageBlob, type LoadedPdfDocument } from '../pdf/viewerEngine';
  import type { CompressProfile, CompressResult, PdfTab } from '../types';

  export type ToolsTab = 'merge' | 'split' | 'compress' | 'export' | 'numbers' | 'crop' | 'layout';

  interface Props {
    open: boolean;
    initialTab: ToolsTab;
    activeTab: PdfTab | null;
    pdfDoc: LoadedPdfDocument | null;
    onClose: () => void;
    onOpenExtractedTab: (name: string, bytes: Uint8Array) => void;
    onStatus: (message: string, isError?: boolean) => void;
  }

  let {
    open,
    initialTab,
    activeTab,
    pdfDoc,
    onClose,
    onOpenExtractedTab,
    onStatus,
  }: Props = $props();

  let currentTab = $state<ToolsTab>('merge');
  let busy = $state(false);
  let errorMsg = $state('');

  // Merge state
  interface MergeEntry {
    id: string;
    name: string;
    bytes: Uint8Array;
    filePath?: string;
  }
  let mergeList = $state<MergeEntry[]>([]);

  // Split state
  let splitRange = $state('1');
  let openSplitInNewTab = $state(true);

  // Export state
  let exportPage = $state(1);
  let exportFormat = $state<'png' | 'jpeg'>('png');
  let exportScale = $state(2);

  // Compress state
  let compressProfile = $state<CompressProfile>('balanced');
  let compressStats = $state<CompressResult | null>(null);

  // Page numbers state
  let numPosition = $state<'bottom-center' | 'bottom-right' | 'bottom-left' | 'top-center' | 'top-right'>('bottom-center');
  let numFormat = $state<'n' | 'n-of-total' | 'page-n'>('n-of-total');
  let numStartAt = $state(1);
  let numFontSize = $state(10);

  // Crop state (points trimmed per edge)
  let cropTop = $state(24);
  let cropRight = $state(24);
  let cropBottom = $state(24);
  let cropLeft = $state(24);
  let cropRange = $state('');

  async function runPageNumbers() {
    if (!activeTab) return;
    busy = true;
    errorMsg = '';
    try {
      const { addPageNumbersToPdf } = await import('../pdf/webOps');
      const next = await addPageNumbersToPdf(activeTab.bytes, {
        position: numPosition,
        format: numFormat,
        startAt: numStartAt,
        fontSize: numFontSize,
      });
      const stem = activeTab.title.replace(/\.pdf$/i, '');
      onOpenExtractedTab(`${stem}-numbered.pdf`, next);
      onStatus($t.statusNumbered);
      onClose();
    } catch (err) {
      errorMsg = String(err);
    } finally {
      busy = false;
    }
  }

  async function runCropPages() {
    if (!activeTab) return;
    busy = true;
    errorMsg = '';
    try {
      const { cropPdfPages } = await import('../pdf/webOps');
      const next = await cropPdfPages(activeTab.bytes, {
        top: cropTop,
        right: cropRight,
        bottom: cropBottom,
        left: cropLeft,
        pageRange: cropRange,
      });
      const stem = activeTab.title.replace(/\.pdf$/i, '');
      onOpenExtractedTab(`${stem}-cropped.pdf`, next);
      onStatus($t.statusCropped);
      onClose();
    } catch (err) {
      errorMsg = String(err);
    } finally {
      busy = false;
    }
  }

  async function runGrayscale() {
    if (!activeTab || !pdfDoc) return;
    busy = true;
    errorMsg = '';
    try {
      const { convertPdfToGrayscale } = await import('../pdf/webOps');
      const next = await convertPdfToGrayscale(activeTab.pageCount, async (pageNum) => {
        const blob = await exportPageToImageBlob(pdfDoc!, pageNum, 'png', 2, activeTab!.rotationByPage[pageNum] ?? 0);
        const bmp = await createImageBitmap(blob);
        const canvas = document.createElement('canvas');
        canvas.width = bmp.width;
        canvas.height = bmp.height;
        const ctx = canvas.getContext('2d')!;
        ctx.filter = 'grayscale(100%)';
        ctx.drawImage(bmp, 0, 0);
        bmp.close();
        const grayBlob = await new Promise<Blob>((res, rej) =>
          canvas.toBlob((b) => (b ? res(b) : rej(new Error('Grayscale PNG failed'))), 'image/png'),
        );
        canvas.width = 0;
        canvas.height = 0;
        return new Uint8Array(await grayBlob.arrayBuffer());
      });
      const stem = activeTab.title.replace(/\.pdf$/i, '');
      onOpenExtractedTab(`${stem}-grayscale.pdf`, next);
      onStatus($t.statusGrayscale);
      onClose();
    } catch (err) {
      errorMsg = String(err);
    } finally {
      busy = false;
    }
  }

  async function runTwoUp() {
    if (!activeTab) return;
    busy = true;
    errorMsg = '';
    try {
      const { nupPdfPages } = await import('../pdf/webOps');
      const next = await nupPdfPages(activeTab.bytes);
      const stem = activeTab.title.replace(/\.pdf$/i, '');
      onOpenExtractedTab(`${stem}-2up.pdf`, next);
      onStatus($t.statusTwoUp);
      onClose();
    } catch (err) {
      errorMsg = String(err);
    } finally {
      busy = false;
    }
  }

  $effect(() => {
    if (open) {
      currentTab = initialTab;
      errorMsg = '';
      compressStats = null;
      if (activeTab) {
        splitRange = activeTab.pageCount > 1 ? `1-${Math.min(2, activeTab.pageCount)}` : '1';
        exportPage = activeTab.currentPage;
      } else {
        splitRange = '1';
        exportPage = 1;
      }
    }
  });

  function formatBytes(bytes: number): string {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
  }

  async function runCompress() {
    if (!activeTab) return;
    errorMsg = '';
    busy = true;
    try {
      const { bytes, result } = await compressPdf(
        { bytes: activeTab.bytes, filePath: activeTab.filePath },
        compressProfile,
      );
      compressStats = result;
      const stem = activeTab.title.replace(/\.pdf$/i, '');
      const saved = await savePdfBytes(bytes, `${stem}-compressed.pdf`);
      if (saved) {
        onStatus(`${$t.statusCompressed} (${result.savedPercent}%)`, false);
      }
    } catch {
      errorMsg = $t.errorCompress;
    } finally {
      busy = false;
    }
  }

  function handleKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      event.preventDefault();
      onClose();
    }
  }

  async function addMergeFiles() {
    errorMsg = '';
    try {
      const files = await openPdfFiles(true);
      const next: MergeEntry[] = files.map((file, idx) => ({
        id: `${Date.now()}-${idx}-${Math.random().toString(36).slice(2, 7)}`,
        name: file.name,
        bytes: file.bytes,
        filePath: file.filePath,
      }));
      mergeList = [...mergeList, ...next];
    } catch {
      errorMsg = $t.errorOpen;
    }
  }

  function addCurrentDocToMerge() {
    if (!activeTab) return;
    mergeList = [
      ...mergeList,
      {
        id: `${Date.now()}-current-${Math.random().toString(36).slice(2, 7)}`,
        name: activeTab.title,
        bytes: activeTab.bytes,
        filePath: activeTab.filePath,
      },
    ];
  }

  function moveMergeItem(index: number, delta: -1 | 1) {
    const target = index + delta;
    if (target < 0 || target >= mergeList.length) return;
    const copy = [...mergeList];
    const [item] = copy.splice(index, 1);
    copy.splice(target, 0, item);
    mergeList = copy;
  }

  function removeMergeItem(index: number) {
    mergeList = mergeList.filter((_, i) => i !== index);
  }

  async function runMerge() {
    if (mergeList.length < 2) {
      errorMsg = $t.mergeEmpty;
      return;
    }
    busy = true;
    errorMsg = '';
    try {
      const merged = await mergePdfs(
        mergeList.map((m) => ({ bytes: m.bytes, filePath: m.filePath })),
      );
      const saved = await savePdfBytes(merged, 'merged.pdf');
      if (saved) {
        onStatus($t.statusMerged);
        mergeList = [];
        onClose();
      }
    } catch {
      errorMsg = $t.errorMerge;
    } finally {
      busy = false;
    }
  }

  async function runSplit() {
    if (!activeTab) return;
    errorMsg = '';
    let pages: number[];
    try {
      const { parsePageRange } = await import('../pdf/webOps');
      pages = parsePageRange(splitRange, activeTab.pageCount);
    } catch {
      errorMsg = $t.errorInvalidRange;
      return;
    }

    busy = true;
    try {
      const extracted = await splitPdf(
        { bytes: activeTab.bytes, filePath: activeTab.filePath },
        pages,
      );
      const stem = activeTab.title.replace(/\.pdf$/i, '');
      const outName = `${stem}-pages.pdf`;
      if (openSplitInNewTab) {
        onOpenExtractedTab(outName, extracted);
      }
      const saved = await savePdfBytes(extracted, outName);
      if (saved || openSplitInNewTab) {
        onStatus($t.statusExtracted);
        onClose();
      }
    } catch {
      errorMsg = $t.errorSplit;
    } finally {
      busy = false;
    }
  }

  async function runExport() {
    if (!activeTab || !pdfDoc) return;
    const pageNum = Number(exportPage);
    if (!Number.isInteger(pageNum) || pageNum < 1 || pageNum > activeTab.pageCount) {
      errorMsg = $t.errorInvalidPage;
      return;
    }

    busy = true;
    errorMsg = '';
    try {
      const rotation = activeTab.rotationByPage[pageNum] ?? 0;
      const blob = await exportPageToImageBlob(pdfDoc, pageNum, exportFormat, exportScale, rotation);
      const stem = activeTab.title.replace(/\.pdf$/i, '');
      const ext = exportFormat === 'jpeg' ? 'jpg' : 'png';
      const saved = await saveImageBlob(blob, `${stem}-p${pageNum}.${ext}`, exportFormat);
      if (saved) {
        onStatus($t.statusExported);
        onClose();
      }
    } catch {
      errorMsg = $t.errorExport;
    } finally {
      busy = false;
    }
  }
</script>

{#if open}
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/30 p-4 "
    role="presentation"
    onclick={(e) => {
      if (e.target === e.currentTarget) onClose();
    }}
    onkeydown={handleKeydown}
  >
    <div
      role="dialog"
      aria-modal="true"
      aria-label={$t.toolsTitle}
      class="flex w-full max-w-[540px] flex-col overflow-hidden rounded-[4px] border border-line bg-surface shadow-popover"
    >
      <!-- Header -->
      <div class="flex items-center justify-between border-b border-line px-4 py-3">
        <h2 class="text-sm font-semibold text-ink">{$t.toolsTitle}</h2>
        <button
          type="button"
          onclick={onClose}
          class="inline-flex h-7 w-7 items-center justify-center rounded-md text-ink-muted hover:bg-subtle hover:text-ink"
          aria-label={$t.close}
        >
          <X size={16} strokeWidth={1.75} />
        </button>
      </div>

      <!-- Tabs -->
      <div class="flex overflow-x-auto border-b border-line bg-canvas px-4 pt-2 [scrollbar-width:none]">
        <button
          type="button"
          onclick={() => {
            currentTab = 'merge';
            errorMsg = '';
          }}
          class="flex items-center gap-1.5 border-b-2 px-3 pb-2 text-xs font-medium transition-colors"
          class:border-accent={currentTab === 'merge'}
          class:text-ink={currentTab === 'merge'}
          class:border-transparent={currentTab !== 'merge'}
          class:text-ink-muted={currentTab !== 'merge'}
        >
          <Layers size={13} strokeWidth={1.75} />
          {$t.tabMerge}
        </button>
        <button
          type="button"
          disabled={!activeTab}
          onclick={() => {
            currentTab = 'split';
            errorMsg = '';
          }}
          class="flex items-center gap-1.5 border-b-2 px-3 pb-2 text-xs font-medium transition-colors disabled:opacity-40"
          class:border-accent={currentTab === 'split'}
          class:text-ink={currentTab === 'split'}
          class:border-transparent={currentTab !== 'split'}
          class:text-ink-muted={currentTab !== 'split'}
        >
          <Scissors size={13} strokeWidth={1.75} />
          {$t.tabSplit}
        </button>
        <button
          type="button"
          disabled={!activeTab}
          onclick={() => {
            currentTab = 'compress';
            errorMsg = '';
          }}
          class="flex items-center gap-1.5 border-b-2 px-3 pb-2 text-xs font-medium transition-colors disabled:opacity-40"
          class:border-accent={currentTab === 'compress'}
          class:text-ink={currentTab === 'compress'}
          class:border-transparent={currentTab !== 'compress'}
          class:text-ink-muted={currentTab !== 'compress'}
        >
          <FileArchive size={13} strokeWidth={1.75} />
          {$t.tabCompress}
        </button>
        <button
          type="button"
          disabled={!activeTab}
          onclick={() => {
            currentTab = 'export';
            errorMsg = '';
          }}
          class="flex shrink-0 items-center gap-1.5 border-b-2 px-3 pb-2 text-xs font-medium transition-colors disabled:opacity-40"
          class:border-accent={currentTab === 'export'}
          class:text-ink={currentTab === 'export'}
          class:border-transparent={currentTab !== 'export'}
          class:text-ink-muted={currentTab !== 'export'}
        >
          <Image size={13} strokeWidth={1.75} />
          {$t.tabExport}
        </button>
        <button
          type="button"
          disabled={!activeTab}
          onclick={() => { currentTab = 'numbers'; errorMsg = ''; }}
          class={['flex shrink-0 items-center gap-1.5 border-b-2 px-3 pb-2 text-xs font-medium transition-colors disabled:opacity-40', currentTab === 'numbers' ? 'border-accent text-ink' : 'border-transparent text-ink-muted'].join(' ')}
        >
          <Hash size={13} strokeWidth={1.75} />
          {$t.tabNumbers}
        </button>
        <button
          type="button"
          disabled={!activeTab}
          onclick={() => { currentTab = 'crop'; errorMsg = ''; }}
          class={['flex shrink-0 items-center gap-1.5 border-b-2 px-3 pb-2 text-xs font-medium transition-colors disabled:opacity-40', currentTab === 'crop' ? 'border-accent text-ink' : 'border-transparent text-ink-muted'].join(' ')}
        >
          <Crop size={13} strokeWidth={1.75} />
          {$t.tabCrop}
        </button>
        <button
          type="button"
          disabled={!activeTab}
          onclick={() => { currentTab = 'layout'; errorMsg = ''; }}
          class={['flex shrink-0 items-center gap-1.5 border-b-2 px-3 pb-2 text-xs font-medium transition-colors disabled:opacity-40', currentTab === 'layout' ? 'border-accent text-ink' : 'border-transparent text-ink-muted'].join(' ')}
        >
          <LayoutGrid size={13} strokeWidth={1.75} />
          {$t.tabLayout}
        </button>
      </div>

      <!-- Body -->
      <div class="p-4">
        {#if errorMsg}
          <div
            class="mb-3 rounded-md border border-accent/40 bg-accent-soft px-3 py-2 text-xs text-ink"
            role="alert"
          >
            {errorMsg}
          </div>
        {/if}

        {#if currentTab === 'merge'}
          <p class="mb-3 text-xs leading-relaxed text-ink-muted">
            {$t.mergeDescription}
          </p>

          <div class="mb-3 flex flex-wrap gap-2">
            <button
              type="button"
              onclick={addMergeFiles}
              class="inline-flex h-8 items-center gap-1.5 rounded-md border border-line bg-canvas px-3 text-xs font-medium text-ink hover:bg-subtle"
            >
              <Plus size={14} strokeWidth={1.75} />
              {$t.addFiles}
            </button>
            {#if activeTab}
              <button
                type="button"
                onclick={addCurrentDocToMerge}
                class="inline-flex h-8 items-center gap-1.5 rounded-md border border-line bg-surface px-3 text-xs font-medium text-ink-muted hover:bg-subtle hover:text-ink"
              >
                {$t.includeCurrentDoc}
              </button>
            {/if}
          </div>

          {#if mergeList.length === 0}
            <div class="rounded-lg border border-dashed border-line bg-canvas py-8 text-center text-xs text-ink-muted">
              {$t.mergeEmpty}
            </div>
          {:else}
            <ul class="max-h-[220px] divide-y divide-line overflow-y-auto rounded-lg border border-line bg-canvas">
              {#each mergeList as item, idx (item.id)}
                <li class="flex items-center justify-between gap-2 px-3 py-2 text-xs">
                  <div class="flex min-w-0 items-center gap-2">
                    <span class="tabular-nums w-4 text-ink-muted">{idx + 1}.</span>
                    <span class="truncate font-medium text-ink">{item.name}</span>
                  </div>
                  <div class="flex shrink-0 items-center gap-0.5">
                    <button
                      type="button"
                      disabled={idx === 0}
                      onclick={() => moveMergeItem(idx, -1)}
                      class="inline-flex h-6 w-6 items-center justify-center rounded text-ink-muted hover:bg-subtle hover:text-ink disabled:opacity-30"
                      aria-label={$t.moveUp}
                    >
                      <ArrowUp size={13} />
                    </button>
                    <button
                      type="button"
                      disabled={idx === mergeList.length - 1}
                      onclick={() => moveMergeItem(idx, 1)}
                      class="inline-flex h-6 w-6 items-center justify-center rounded text-ink-muted hover:bg-subtle hover:text-ink disabled:opacity-30"
                      aria-label={$t.moveDown}
                    >
                      <ArrowDown size={13} />
                    </button>
                    <button
                      type="button"
                      onclick={() => removeMergeItem(idx)}
                      class="inline-flex h-6 w-6 items-center justify-center rounded text-ink-muted hover:bg-subtle hover:text-accent"
                      aria-label={$t.removeFile}
                    >
                      <Trash2 size={13} />
                    </button>
                  </div>
                </li>
              {/each}
            </ul>
          {/if}

          <div class="mt-4 flex justify-end gap-2">
            <button
              type="button"
              onclick={onClose}
              class="h-8 rounded-md border border-line px-3 text-xs font-medium text-ink-muted hover:bg-subtle hover:text-ink"
            >
              {$t.cancel}
            </button>
            <button
              type="button"
              disabled={busy || mergeList.length < 2}
              onclick={runMerge}
              class="h-8 rounded-md bg-accent-solid px-3.5 text-xs font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50"
            >
              {busy ? $t.loading : $t.mergeButton}
            </button>
          </div>
        {:else if currentTab === 'split' && activeTab}
          <p class="mb-3 text-xs leading-relaxed text-ink-muted">
            {$t.splitDescription}
          </p>

          <label for="split-range-input" class="mb-1.5 block text-xs font-medium text-ink">
            {$t.splitRangeLabel}
            <span class="tabular-nums ml-1 font-normal text-ink-muted">
              (1–{activeTab.pageCount})
            </span>
          </label>
          <input
            id="split-range-input"
            type="text"
            bind:value={splitRange}
            placeholder={$t.splitRangePlaceholder}
            class="h-9 w-full rounded-md border border-line bg-canvas px-3 text-sm text-ink placeholder:text-ink-muted focus:border-accent focus:outline-none"
          />
          <p class="mt-1.5 text-[11px] text-ink-muted">{$t.splitRangeHelp}</p>

          <label class="mt-3 flex items-center gap-2 text-xs text-ink">
            <input
              type="checkbox"
              bind:checked={openSplitInNewTab}
              class="h-3.5 w-3.5 rounded border-line accent-accent"
            />
            <span>{$t.splitOpenNewTab}</span>
          </label>

          <div class="mt-4 flex justify-end gap-2">
            <button
              type="button"
              onclick={onClose}
              class="h-8 rounded-md border border-line px-3 text-xs font-medium text-ink-muted hover:bg-subtle hover:text-ink"
            >
              {$t.cancel}
            </button>
            <button
              type="button"
              disabled={busy}
              onclick={runSplit}
              class="h-8 rounded-md bg-accent-solid px-3.5 text-xs font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50"
            >
              {busy ? $t.loading : $t.splitButton}
            </button>
          </div>
        {:else if currentTab === 'compress' && activeTab}
          <p class="mb-3 text-xs leading-relaxed text-ink-muted">
            {$t.compressDescription}
          </p>

          <div class="space-y-2 text-xs">
            {#each [
              { id: 'web' as const, title: $t.compressProfileWeb, hint: $t.compressProfileWebHint },
              { id: 'balanced' as const, title: $t.compressProfileBalanced, hint: $t.compressProfileBalancedHint },
              { id: 'print' as const, title: $t.compressProfilePrint, hint: $t.compressProfilePrintHint },
            ] as p (p.id)}
              <label
                class={[
                  'flex cursor-pointer items-start gap-2.5 rounded-lg border p-2.5 transition-colors',
                  compressProfile === p.id ? 'border-accent bg-accent-soft/50' : 'border-line bg-canvas hover:bg-subtle',
                ].join(' ')}
              >
                <input
                  type="radio"
                  name="compress-profile"
                  value={p.id}
                  bind:group={compressProfile}
                  class="mt-0.5 accent-[#D95D39]"
                />
                <span>
                  <span class="block font-medium text-ink">{p.title}</span>
                  <span class="block text-[11px] text-ink-muted">{p.hint}</span>
                </span>
              </label>
            {/each}
          </div>

          {#if compressStats}
            <div class="mt-3 flex items-center justify-between rounded-lg border border-line bg-canvas px-3 py-2 text-xs">
              <span class="text-ink-muted">
                {formatBytes(compressStats.originalBytes)} → <strong class="text-ink">{formatBytes(compressStats.compressedBytes)}</strong>
              </span>
              <span class="rounded-full bg-accent-soft px-2 py-0.5 font-semibold text-accent">
                {$t.compressSaved}: {compressStats.savedPercent}%
              </span>
            </div>
          {/if}

          <div class="mt-5 flex justify-end gap-2">
            <button
              type="button"
              onclick={onClose}
              class="h-8 rounded-md border border-line px-3 text-xs font-medium text-ink-muted hover:bg-subtle hover:text-ink"
            >
              {$t.cancel}
            </button>
            <button
              type="button"
              disabled={busy}
              onclick={() => void runCompress()}
              class="h-8 rounded-md bg-accent-solid px-3.5 text-xs font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50"
            >
              {busy ? $t.loading : $t.compressButton}
            </button>
          </div>
        {:else if currentTab === 'export' && activeTab}
          <p class="mb-3 text-xs leading-relaxed text-ink-muted">
            {$t.exportDescription}
          </p>

          <div class="grid grid-cols-1 gap-3 sm:grid-cols-3">
            <div>
              <label for="export-page-input" class="mb-1 block text-xs font-medium text-ink">
                {$t.exportPageLabel}
              </label>
              <input
                id="export-page-input"
                type="number"
                min="1"
                max={activeTab.pageCount}
                bind:value={exportPage}
                class="tabular-nums h-9 w-full rounded-md border border-line bg-canvas px-2.5 text-sm text-ink focus:border-accent focus:outline-none"
              />
            </div>

            <div>
              <label for="export-format-select" class="mb-1 block text-xs font-medium text-ink">
                {$t.exportFormatLabel}
              </label>
              <select
                id="export-format-select"
                bind:value={exportFormat}
                class="h-9 w-full rounded-md border border-line bg-canvas px-2.5 text-sm text-ink focus:border-accent focus:outline-none"
              >
                <option value="png">PNG</option>
                <option value="jpeg">JPEG</option>
              </select>
            </div>

            <div>
              <label for="export-scale-select" class="mb-1 block text-xs font-medium text-ink">
                {$t.exportScaleLabel}
              </label>
              <select
                id="export-scale-select"
                bind:value={exportScale}
                class="tabular-nums h-9 w-full rounded-md border border-line bg-canvas px-2.5 text-sm text-ink focus:border-accent focus:outline-none"
              >
                <option value={1}>1x</option>
                <option value={1.5}>1.5x</option>
                <option value={2}>2x</option>
                <option value={3}>3x</option>
              </select>
            </div>
          </div>

          <div class="mt-5 flex justify-end gap-2">
            <button
              type="button"
              onclick={onClose}
              class="h-8 rounded-md border border-line px-3 text-xs font-medium text-ink-muted hover:bg-subtle hover:text-ink"
            >
              {$t.cancel}
            </button>
            <button
              type="button"
              disabled={busy}
              onclick={runExport}
              class="h-8 rounded-md bg-accent-solid px-3.5 text-xs font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50"
            >
              {busy ? $t.loading : $t.exportButton}
            </button>
          </div>
        {:else if currentTab === 'numbers'}
          <p class="mb-3 text-xs text-ink-muted">{$t.numbersDesc}</p>
          <div class="grid grid-cols-2 gap-3 text-xs">
            <label class="block">
              <span class="mb-1 block font-medium text-ink">{$t.positionLabel}</span>
              <select bind:value={numPosition} class="h-9 w-full rounded-[2px] border border-line bg-canvas px-2 text-ink">
                <option value="bottom-center">Bottom center</option>
                <option value="bottom-right">Bottom right</option>
                <option value="bottom-left">Bottom left</option>
                <option value="top-center">Top center</option>
                <option value="top-right">Top right</option>
              </select>
            </label>
            <label class="block">
              <span class="mb-1 block font-medium text-ink">{$t.formatLabel}</span>
              <select bind:value={numFormat} class="h-9 w-full rounded-[2px] border border-line bg-canvas px-2 text-ink">
                <option value="n-of-total">1 / N</option>
                <option value="n">1, 2, 3...</option>
                <option value="page-n">Page 1</option>
              </select>
            </label>
            <label class="block">
              <span class="mb-1 block font-medium text-ink">{$t.startAtLabel}</span>
              <input type="number" min="1" bind:value={numStartAt} class="h-9 w-full rounded-[2px] border border-line bg-canvas px-2 text-ink" />
            </label>
            <label class="block">
              <span class="mb-1 block font-medium text-ink">Font size (pt)</span>
              <input type="number" min="7" max="36" bind:value={numFontSize} class="h-9 w-full rounded-[2px] border border-line bg-canvas px-2 text-ink" />
            </label>
          </div>
          <div class="mt-5 flex justify-end gap-2">
            <button type="button" onclick={onClose} class="h-8 rounded-[2px] border border-line px-3 text-xs text-ink-muted hover:bg-subtle">{$t.cancel}</button>
            <button type="button" disabled={busy} onclick={() => void runPageNumbers()} class="h-8 rounded-[2px] bg-accent-solid px-4 text-xs font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50">{busy ? $t.loading : $t.applyBtn}</button>
          </div>
        {:else if currentTab === 'crop'}
          <p class="mb-3 text-xs text-ink-muted">{$t.cropDesc}</p>
          <div class="grid grid-cols-2 gap-3 text-xs sm:grid-cols-4">
            <label class="block"><span class="mb-1 block text-ink">Top (pt)</span><input type="number" min="0" bind:value={cropTop} class="h-9 w-full rounded-[2px] border border-line bg-canvas px-2 text-ink" /></label>
            <label class="block"><span class="mb-1 block text-ink">Right (pt)</span><input type="number" min="0" bind:value={cropRight} class="h-9 w-full rounded-[2px] border border-line bg-canvas px-2 text-ink" /></label>
            <label class="block"><span class="mb-1 block text-ink">Bottom (pt)</span><input type="number" min="0" bind:value={cropBottom} class="h-9 w-full rounded-[2px] border border-line bg-canvas px-2 text-ink" /></label>
            <label class="block"><span class="mb-1 block text-ink">Left (pt)</span><input type="number" min="0" bind:value={cropLeft} class="h-9 w-full rounded-[2px] border border-line bg-canvas px-2 text-ink" /></label>
          </div>
          <label class="mt-3 block text-xs">
            <span class="mb-1 block text-ink">Pages (blank = all, e.g. 1-3, 5)</span>
            <input type="text" bind:value={cropRange} placeholder="All pages" class="h-9 w-full rounded-[2px] border border-line bg-canvas px-2 text-ink" />
          </label>
          <div class="mt-5 flex justify-end gap-2">
            <button type="button" onclick={onClose} class="h-8 rounded-[2px] border border-line px-3 text-xs text-ink-muted hover:bg-subtle">{$t.cancel}</button>
            <button type="button" disabled={busy} onclick={() => void runCropPages()} class="h-8 rounded-[2px] bg-accent-solid px-4 text-xs font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50">{busy ? $t.loading : $t.applyBtn}</button>
          </div>
        {:else if currentTab === 'layout'}
          <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
            <div class="flex flex-col justify-between rounded-[2px] border border-line bg-canvas p-3.5 text-xs">
              <div>
                <h4 class="font-semibold text-ink">{$t.grayscaleBtn}</h4>
                <p class="mt-1 text-ink-muted">{$t.grayscaleDesc}</p>
              </div>
              <button type="button" disabled={busy} onclick={() => void runGrayscale()} class="mt-3 h-8 rounded-[2px] bg-accent-solid px-3 font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50">
                {busy ? $t.loading : $t.grayscaleBtn}
              </button>
            </div>
            <div class="flex flex-col justify-between rounded-[2px] border border-line bg-canvas p-3.5 text-xs">
              <div>
                <h4 class="font-semibold text-ink">{$t.twoUpBtn}</h4>
                <p class="mt-1 text-ink-muted">{$t.twoUpDesc}</p>
              </div>
              <button type="button" disabled={busy} onclick={() => void runTwoUp()} class="mt-3 h-8 rounded-[2px] bg-accent-solid px-3 font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50">
                {busy ? $t.loading : $t.twoUpBtn}
              </button>
            </div>
          </div>
        {/if}
      </div>
    </div>
  </div>
{/if}
