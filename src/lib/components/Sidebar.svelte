<script lang="ts">
  import { BookOpen, FileText, RotateCw, Scissors, Trash2 } from 'lucide-svelte';
  import { t } from '../i18n';
  import { ByteBudgetLruCache, releaseCanvasMemory } from '../pdf/lruCache';
  import { renderPageToCanvas, type LoadedPdfDocument } from '../pdf/viewerEngine';
  import type { OutlineItem } from '../types';

  interface Props {
    open: boolean;
    pdfDoc: LoadedPdfDocument | null;
    docKey: string;
    pageCount: number;
    currentPage: number;
    outline: OutlineItem[];
    rotationByPage: Record<number, number>;
    onJumpPage: (page: number) => void;
    onRotatePage: (page: number) => void;
    onDeletePage: (page: number) => void;
    onExtractPage: (page: number) => void;
    onReorderPages: (fromPage: number, toPage: number) => void;
  }

  let {
    open,
    pdfDoc,
    docKey,
    pageCount,
    currentPage,
    outline,
    rotationByPage,
    onJumpPage,
    onRotatePage,
    onDeletePage,
    onExtractPage,
    onReorderPages,
  }: Props = $props();

  let activePane = $state<'thumbnails' | 'outline'>('thumbnails');
  let dragFromPage = $state<number | null>(null);
  let dragOverPage = $state<number | null>(null);
  let scrollEl = $state<HTMLDivElement | null>(null);
  let visibleThumbPages = $state<number[]>([]);

  // Strict 6 MB LRU budget for sidebar thumbnail canvases (0px off-screen margin)
  const THUMB_BUDGET_BYTES = 6 * 1024 * 1024;
  const THUMB_SCALE = 0.16;
  const thumbCache = new ByteBudgetLruCache<HTMLCanvasElement>(
    THUMB_BUDGET_BYTES,
    (key, canvas) => {
      releaseCanvasMemory(canvas);
      const match = /:thumb:(\d+):/.exec(key);
      if (match) thumbRenderedSig.delete(Number(match[1]));
    },
  );
  const thumbCanvases = new Map<number, HTMLCanvasElement>();
  const thumbCards = new Map<number, HTMLElement>();
  const thumbRenderedSig = new Map<number, string>();
  const thumbTasks = new Map<number, { cancel: () => void }>();
  const thumbGen = new Map<number, number>();

  const pages = $derived(Array.from({ length: pageCount }, (_, i) => i + 1));

  function cancelAllThumbTasks() {
    for (const task of thumbTasks.values()) {
      try { task.cancel(); } catch { /* ignore */ }
    }
    thumbTasks.clear();
  }

  function registerThumbCanvas(node: HTMLCanvasElement, pageNum: number) {
    thumbCanvases.set(pageNum, node);
    return {
      destroy() {
        const task = thumbTasks.get(pageNum);
        if (task) {
          try { task.cancel(); } catch { /* ignore */ }
          thumbTasks.delete(pageNum);
        }
        releaseCanvasMemory(node);
        thumbCanvases.delete(pageNum);
        thumbRenderedSig.delete(pageNum);
      },
    };
  }

  function registerThumbCard(node: HTMLElement, pageNum: number) {
    thumbCards.set(pageNum, node);
    return {
      destroy() {
        thumbCards.delete(pageNum);
      },
    };
  }

  function computeVisibleThumbs() {
    if (!scrollEl || pageCount === 0) return;
    const containerRect = scrollEl.getBoundingClientRect();
    const next: number[] = [];
    for (const [pageNum, el] of thumbCards.entries()) {
      const r = el.getBoundingClientRect();
      // Strict 1-pixel visibility: render the moment even 1px enters the viewport
      if (r.bottom > containerRect.top && r.top < containerRect.bottom) {
        next.push(pageNum);
      }
    }
    if (next.length > 0) {
      visibleThumbPages = next.sort((a, b) => a - b);
    } else if (thumbCards.size === 0 && pageCount > 0) {
      visibleThumbPages = [1];
    }
  }

  // Clear caches and start with page 1 until cards are measured
  $effect(() => {
    void docKey;
    const count = pageCount;
    cancelAllThumbTasks();
    thumbCache.clear();
    thumbRenderedSig.clear();
    visibleThumbPages = count > 0 ? [1] : [];
    requestAnimationFrame(() => computeVisibleThumbs());
    return () => {
      cancelAllThumbTasks();
      thumbCache.clear();
    };
  });

  // Attach IntersectionObserver cleanly once scrollEl is mounted (0px margin, 0 threshold)
  $effect(() => {
    const root = scrollEl;
    if (!root || activePane !== 'thumbnails' || !pdfDoc) return;
    const observer = new IntersectionObserver(
      () => {
        computeVisibleThumbs();
      },
      { root, rootMargin: '0px', threshold: 0 },
    );
    for (const el of thumbCards.values()) {
      observer.observe(el);
    }
    computeVisibleThumbs();
    return () => observer.disconnect();
  });

  // Paint STRICTLY visible thumbnails & immediately release off-screen canvases
  $effect(() => {
    const doc = pdfDoc;
    const pane = activePane;
    const key = docKey;
    const targets = [...visibleThumbPages];
    const targetSet = new Set(targets);
    const rots = rotationByPage;
    if (!doc || pane !== 'thumbnails' || !open) return;

    // Immediately evict off-screen thumbnail canvases
    for (const [pageNum, canvas] of thumbCanvases.entries()) {
      if (!targetSet.has(pageNum)) {
        const prev = thumbTasks.get(pageNum);
        if (prev) {
          try { prev.cancel(); } catch { /* ignore */ }
          thumbTasks.delete(pageNum);
        }
        thumbGen.set(pageNum, (thumbGen.get(pageNum) ?? 0) + 1);
        const rot = rots[pageNum] ?? 0;
        const cacheKey = `${key}:thumb:${pageNum}:${rot}`;
        if (thumbCache.has(cacheKey)) {
          thumbCache.delete(cacheKey);
        } else {
          releaseCanvasMemory(canvas);
        }
        thumbRenderedSig.delete(pageNum);
      }
    }

    for (const pageNum of targets) {
      const node = thumbCanvases.get(pageNum);
      if (!node) continue;
      const rot = rots[pageNum] ?? 0;
      const cacheKey = `${key}:thumb:${pageNum}:${rot}`;
      const sig = `${key}:${rot}`;
      if (thumbRenderedSig.get(pageNum) === sig && node.width > 0) {
        thumbCache.get(cacheKey);
        continue;
      }

      const prev = thumbTasks.get(pageNum);
      if (prev) {
        try { prev.cancel(); } catch { /* ignore */ }
        thumbTasks.delete(pageNum);
      }

      const gen = (thumbGen.get(pageNum) ?? 0) + 1;
      thumbGen.set(pageNum, gen);

      void renderPageToCanvas(doc, pageNum, node, THUMB_SCALE, rot, (task) => {
        if (thumbGen.get(pageNum) !== gen) {
          try { task.cancel(); } catch { /* ignore */ }
          return;
        }
        thumbTasks.set(pageNum, task);
      })
        .then((result) => {
          if (thumbGen.get(pageNum) !== gen) return;
          thumbTasks.delete(pageNum);
          thumbRenderedSig.set(pageNum, sig);
          thumbCache.set(cacheKey, node, result.byteEstimate);
        })
        .catch(() => {
          if (thumbGen.get(pageNum) === gen) {
            thumbTasks.delete(pageNum);
          }
        });
    }
  });

  function handleDragStart(pageNum: number, event: DragEvent) {
    dragFromPage = pageNum;
    if (event.dataTransfer) {
      event.dataTransfer.effectAllowed = 'move';
      event.dataTransfer.setData('text/plain', String(pageNum));
    }
  }

  function handleDragOver(pageNum: number, event: DragEvent) {
    if (dragFromPage === null || dragFromPage === pageNum) return;
    event.preventDefault();
    if (event.dataTransfer) event.dataTransfer.dropEffect = 'move';
    dragOverPage = pageNum;
  }

  function handleDrop(targetPage: number, event: DragEvent) {
    event.preventDefault();
    const from = dragFromPage;
    dragFromPage = null;
    dragOverPage = null;
    if (from !== null && from !== targetPage) {
      onReorderPages(from, targetPage);
    }
  }

  function handleDragEnd() {
    dragFromPage = null;
    dragOverPage = null;
  }

  function flattenOutline(
    items: OutlineItem[],
    depth = 0,
  ): Array<{ item: OutlineItem; depth: number }> {
    const out: Array<{ item: OutlineItem; depth: number }> = [];
    for (const item of items) {
      out.push({ item, depth });
      if (item.items.length > 0) {
        out.push(...flattenOutline(item.items, depth + 1));
      }
    }
    return out;
  }

  const flatOutline = $derived(flattenOutline(outline));
</script>

{#if open}
  <aside
    data-tour="sidebar"
    class="flex h-full w-[240px] shrink-0 flex-col border-r border-line bg-surface select-none"
    aria-label="Document navigation"
  >
    <!-- Panel tabs -->
    <div class="flex h-9 shrink-0 items-center border-b border-line px-1.5">
      <button
        type="button"
        onclick={() => (activePane = 'thumbnails')}
        class={[
          'flex flex-1 items-center justify-center gap-1.5 rounded-md py-1 text-xs font-medium transition-colors',
          activePane === 'thumbnails' ? 'bg-subtle text-ink' : 'text-ink-muted',
        ].join(' ')}
      >
        <FileText size={13} strokeWidth={1.75} />
        {$t.thumbnails}
      </button>
      <button
        type="button"
        onclick={() => (activePane = 'outline')}
        class={[
          'flex flex-1 items-center justify-center gap-1.5 rounded-md py-1 text-xs font-medium transition-colors',
          activePane === 'outline' ? 'bg-subtle text-ink' : 'text-ink-muted',
        ].join(' ')}
      >
        <BookOpen size={13} strokeWidth={1.75} />
        {$t.outline}
      </button>
    </div>

    <div
      bind:this={scrollEl}
      onscroll={computeVisibleThumbs}
      class="min-h-0 flex-1 overflow-y-auto p-3"
    >
      {#if !pdfDoc}
        <p class="py-8 text-center text-xs text-ink-muted">
          {$t.dropHere}
        </p>
      {:else if activePane === 'thumbnails'}
        <p class="mb-2.5 text-[11px] leading-snug text-ink-muted">
          {$t.reorderHint}
        </p>
        <div class="flex flex-col gap-3">
          {#each pages as pageNum (`${docKey}:${pageNum}`)}
            {@const isCurrent = pageNum === currentPage}
            {@const isDragOver = dragOverPage === pageNum}
            <div
              use:registerThumbCard={pageNum}
              role="listitem"
              draggable="true"
              ondragstart={(e) => handleDragStart(pageNum, e)}
              ondragover={(e) => handleDragOver(pageNum, e)}
              ondrop={(e) => handleDrop(pageNum, e)}
              ondragend={handleDragEnd}
              class={[
                'group relative flex flex-col items-center rounded-none border p-2 transition-colors',
                isCurrent || isDragOver ? 'border-accent' : 'border-line hover:border-ink-muted',
                isDragOver ? 'bg-accent-soft' : isCurrent ? 'bg-canvas' : '',
              ].join(' ')}
            >
              <button
                type="button"
                onclick={() => onJumpPage(pageNum)}
                class="flex min-h-[140px] w-full items-center justify-center overflow-hidden rounded-none bg-white shadow-sm focus:outline-none"
                aria-label={`${$t.pageLabel} ${pageNum}`}
                aria-current={isCurrent ? 'page' : undefined}
              >
                <canvas
                  use:registerThumbCanvas={pageNum}
                  class="block max-h-[190px] w-auto max-w-full bg-white"
                ></canvas>
              </button>

              <!-- Quick action bar on hover -->
              <div class="mt-1.5 flex w-full items-center justify-between gap-1 text-[11px]">
                <span class={['tabular-nums font-medium', isCurrent ? 'text-accent' : 'text-ink-muted'].join(' ')}>
                  {pageNum}
                </span>

                <div class="flex items-center gap-0.5 opacity-0 transition-opacity group-focus-within:opacity-100 group-hover:opacity-100">
                  <button
                    type="button"
                    onclick={() => onRotatePage(pageNum)}
                    class="inline-flex h-5 w-5 items-center justify-center rounded text-ink-muted hover:bg-subtle hover:text-ink"
                    title={$t.rotatePage}
                    aria-label={`${$t.rotatePage} (${$t.pageLabel} ${pageNum})`}
                  >
                    <RotateCw size={12} strokeWidth={1.75} />
                  </button>
                  <button
                    type="button"
                    onclick={() => onExtractPage(pageNum)}
                    class="inline-flex h-5 w-5 items-center justify-center rounded text-ink-muted hover:bg-subtle hover:text-ink"
                    title={$t.extractPage}
                    aria-label={`${$t.extractPage} (${$t.pageLabel} ${pageNum})`}
                  >
                    <Scissors size={12} strokeWidth={1.75} />
                  </button>
                  <button
                    type="button"
                    onclick={() => onDeletePage(pageNum)}
                    disabled={pageCount <= 1}
                    class="inline-flex h-5 w-5 items-center justify-center rounded text-ink-muted hover:bg-subtle hover:text-accent disabled:opacity-30"
                    title={$t.deletePage}
                    aria-label={`${$t.deletePage} (${$t.pageLabel} ${pageNum})`}
                  >
                    <Trash2 size={12} strokeWidth={1.75} />
                  </button>
                </div>
              </div>
            </div>
          {/each}
        </div>
      {:else if flatOutline.length === 0}
        <p class="py-8 text-center text-xs leading-relaxed text-ink-muted">
          {$t.noOutline}
        </p>
      {:else}
        <nav aria-label={$t.outline} class="flex flex-col gap-0.5">
          {#each flatOutline as entry}
            <button
              type="button"
              disabled={entry.item.page === null}
              onclick={() => entry.item.page !== null && onJumpPage(entry.item.page)}
              class="flex w-full items-center justify-between gap-2 rounded-md py-1.5 pr-2 text-left text-xs text-ink transition-colors hover:bg-subtle disabled:cursor-default disabled:text-ink-muted disabled:hover:bg-transparent"
              style={`padding-left: ${8 + Math.min(entry.depth, 4) * 12}px`}
            >
              <span class="truncate">{entry.item.title}</span>
              {#if entry.item.page !== null}
                <span class="tabular-nums shrink-0 text-[11px] text-ink-muted">
                  {entry.item.page}
                </span>
              {/if}
            </button>
          {/each}
        </nav>
      {/if}
    </div>
  </aside>
{/if}
