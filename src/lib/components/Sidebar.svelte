<script lang="ts">
  import { untrack } from 'svelte';
  import { ArrowDown, ArrowUp, BookOpen, FileText, GripVertical, RotateCw, Save, Scissors, Trash2 } from 'lucide-svelte';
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
    organizeMode?: boolean;
    onSaveOrganize?: (order: number[]) => void;
    onApplyPageOrder?: (order: number[]) => void;
    onJumpPage: (page: number) => void;
    onRotatePage: (page: number) => void;
    onDeletePage: (page: number) => void;
    onExtractPage: (page: number) => void;
    onReorderPages?: (fromPage: number, toPage: number) => void;
  }

  let {
    open,
    pdfDoc,
    docKey,
    pageCount,
    currentPage,
    outline,
    rotationByPage,
    organizeMode = false,
    onSaveOrganize,
    onApplyPageOrder,
    onJumpPage,
    onRotatePage,
    onDeletePage,
    onExtractPage,
    onReorderPages,
  }: Props = $props();

  let activePane = $state<'thumbnails' | 'outline'>('thumbnails');
  let draftOrder = $state<number[]>([]);
  let draggingOrigPage = $state<number | null>(null);
  let suppressClickUntil = 0;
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

  $effect(() => {
    void docKey;
    const count = pageCount;
    const organizing = organizeMode;
    const currentLen = untrack(() => draftOrder.length);
    if (!organizing || currentLen !== count) {
      draftOrder = Array.from({ length: count }, (_, i) => i + 1);
    }
  });

  // Auto-scroll thumbnail sidebar smoothly to follow the active page
  $effect(() => {
    const targetPage = currentPage;
    if (!open || activePane !== 'thumbnails' || draggingOrigPage !== null || !scrollEl) return;
    const card = thumbCards.get(targetPage);
    if (!card) return;
    const cardRect = card.getBoundingClientRect();
    const scrollRect = scrollEl.getBoundingClientRect();
    if (cardRect.top < scrollRect.top + 8 || cardRect.bottom > scrollRect.bottom - 8) {
      const targetTop = Math.max(
        0,
        scrollEl.scrollTop +
          (cardRect.top - scrollRect.top) -
          scrollRect.height / 2 +
          cardRect.height / 2,
      );
      scrollEl.scrollTo({ top: targetTop, behavior: 'smooth' });
      requestAnimationFrame(() => computeVisibleThumbs());
    }
  });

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

  function moveDraftIndex(fromIdx: number, toIdx: number) {
    if (
      fromIdx === toIdx ||
      fromIdx < 0 ||
      toIdx < 0 ||
      fromIdx >= draftOrder.length ||
      toIdx >= draftOrder.length
    ) {
      return;
    }
    const next = [...draftOrder];
    const [moved] = next.splice(fromIdx, 1);
    next.splice(toIdx, 0, moved);
    draftOrder = next;
  }

  function startCardPointerDrag(e: PointerEvent, origPage: number) {
    if (!organizeMode || e.button !== 0) return;
    const target = e.target as HTMLElement | null;
    if (target?.closest('[data-thumb-action]')) return;

    e.preventDefault();
    const startY = e.clientY;
    let hasMoved = false;
    let swapLocked = false;

    const onMove = (ev: PointerEvent) => {
      if (!hasMoved && Math.abs(ev.clientY - startY) > 6) {
        hasMoved = true;
        draggingOrigPage = origPage;
      }
      if (!hasMoved || !scrollEl) return;

      // Gentle auto-scroll near top/bottom edges of the thumbnail list
      const listRect = scrollEl.getBoundingClientRect();
      let scrolled = false;
      if (ev.clientY < listRect.top + 36) {
        scrollEl.scrollTop -= 12;
        scrolled = true;
      } else if (ev.clientY > listRect.bottom - 36) {
        scrollEl.scrollTop += 12;
        scrolled = true;
      }
      if (scrolled) {
        requestAnimationFrame(() => computeVisibleThumbs());
      }

      if (swapLocked) return;

      const fromIdx = draftOrder.indexOf(origPage);
      if (fromIdx === -1) return;

      const cardEls = Array.from(scrollEl.querySelectorAll<HTMLElement>('[data-thumb-page]'));
      if (cardEls.length === 0) return;

      // Continuous midpoint scan across all cards (works smoothly across gaps)
      let targetIdx = cardEls.length - 1;
      for (let i = 0; i < cardEls.length; i++) {
        const rect = cardEls[i].getBoundingClientRect();
        if (ev.clientY < rect.top + rect.height / 2) {
          targetIdx = i;
          break;
        }
      }

      if (targetIdx !== fromIdx) {
        swapLocked = true;
        moveDraftIndex(fromIdx, targetIdx);
        requestAnimationFrame(() => {
          swapLocked = false;
          computeVisibleThumbs();
        });
      }
    };

    const onUp = () => {
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', onUp);
      window.removeEventListener('pointercancel', onUp);
      draggingOrigPage = null;

      if (hasMoved) {
        suppressClickUntil = Date.now() + 250;
        const changed = draftOrder.some((p, idx) => p !== idx + 1);
        if (!organizeMode && changed) {
          if (onApplyPageOrder) {
            onApplyPageOrder([...draftOrder]);
          } else if (onReorderPages) {
            // fallback if caller only wired legacy handler
            onReorderPages(origPage, draftOrder.indexOf(origPage) + 1);
          }
        }
      }
    };

    window.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', onUp);
    window.addEventListener('pointercancel', onUp);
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
      {#if organizeMode && pdfDoc}
        <div class="mb-3 rounded-[2px] border border-accent bg-accent-soft p-2.5 text-[11px] text-ink">
          <p class="leading-snug">{$t.organizeBanner}</p>
          <button
            type="button"
            onclick={() => onSaveOrganize?.([...draftOrder])}
            class="mt-2 inline-flex h-7 w-full items-center justify-center gap-1.5 rounded-[2px] bg-accent-solid px-2.5 text-[11px] font-semibold text-accent-ink hover:bg-accent-hover"
          >
            <Save size={12} /> {$t.save}
          </button>
        </div>
      {/if}
      {#if !pdfDoc}
        <p class="py-8 text-center text-xs text-ink-muted">
          {$t.dropHere}
        </p>
      {:else if activePane === 'thumbnails'}
        <div class="flex flex-col gap-3">
          {#each draftOrder as origPage, displayIdx (`${docKey}:${origPage}`)}
            {@const isCurrent = origPage === currentPage}
            {@const isDragging = draggingOrigPage === origPage}
            <div
              use:registerThumbCard={origPage}
              data-thumb-page={origPage}
              role="listitem"
              onpointerdown={(e) => startCardPointerDrag(e, origPage)}
              class={[
                'group relative flex flex-col items-center rounded-none border p-2 transition-colors',
                organizeMode ? 'touch-none' : '',
                isDragging
                  ? 'scale-[1.02] z-10 cursor-grabbing border-accent bg-accent-soft opacity-95 ring-2 ring-accent shadow-lg'
                  : organizeMode
                    ? 'cursor-grab'
                    : 'cursor-pointer',
                !isDragging && isCurrent ? 'border-accent bg-canvas' : !isDragging ? 'border-line hover:border-ink-muted' : '',
              ].join(' ')}
            >
              <button
                type="button"
                onclick={() => {
                  if (Date.now() < suppressClickUntil) return;
                  onJumpPage(origPage);
                }}
                class="flex min-h-[140px] w-full cursor-[inherit] items-center justify-center overflow-hidden rounded-none bg-white shadow-sm focus:outline-none"
                aria-label={`${$t.pageLabel} ${displayIdx + 1}`}
                aria-current={isCurrent ? 'page' : undefined}
              >
                <canvas
                  use:registerThumbCanvas={origPage}
                  class="block max-h-[190px] w-auto max-w-full bg-white"
                ></canvas>
              </button>

              <!-- Quick action bar on hover -->
              <div class="mt-1.5 flex w-full items-center justify-between gap-1 text-[11px]">
                <span class={['tabular-nums inline-flex items-center gap-1 font-medium', isCurrent ? 'text-accent' : 'text-ink-muted'].join(' ')}>
                  {#if organizeMode}<GripVertical size={11} class="text-ink-muted" />{/if}
                  {displayIdx + 1}
                </span>

                <div
                  data-thumb-action
                  class={['flex items-center gap-0.5 transition-opacity', organizeMode ? 'opacity-100' : 'opacity-0 group-focus-within:opacity-100 group-hover:opacity-100'].join(' ')}
                >
                  {#if organizeMode}
                    <button
                      type="button"
                      disabled={displayIdx === 0}
                      onclick={() => moveDraftIndex(displayIdx, displayIdx - 1)}
                      class="inline-flex h-5 w-5 items-center justify-center rounded text-ink hover:bg-subtle disabled:opacity-30"
                      title="Move up"
                      aria-label="Move page up"
                    >
                      <ArrowUp size={11} />
                    </button>
                    <button
                      type="button"
                      disabled={displayIdx === draftOrder.length - 1}
                      onclick={() => moveDraftIndex(displayIdx, displayIdx + 1)}
                      class="inline-flex h-5 w-5 items-center justify-center rounded text-ink hover:bg-subtle disabled:opacity-30"
                      title="Move down"
                      aria-label="Move page down"
                    >
                      <ArrowDown size={11} />
                    </button>
                  {/if}
                  <button
                    type="button"
                    onclick={() => onRotatePage(origPage)}
                    class="inline-flex h-5 w-5 items-center justify-center rounded text-ink-muted hover:bg-subtle hover:text-ink"
                    title={$t.rotatePage}
                    aria-label={`${$t.rotatePage} (${$t.pageLabel} ${displayIdx + 1})`}
                  >
                    <RotateCw size={12} strokeWidth={1.75} />
                  </button>
                  <button
                    type="button"
                    onclick={() => onExtractPage(origPage)}
                    class="inline-flex h-5 w-5 items-center justify-center rounded text-ink-muted hover:bg-subtle hover:text-ink"
                    title={$t.extractPage}
                    aria-label={`${$t.extractPage} (${$t.pageLabel} ${displayIdx + 1})`}
                  >
                    <Scissors size={12} strokeWidth={1.75} />
                  </button>
                  <button
                    type="button"
                    onclick={() => onDeletePage(origPage)}
                    disabled={pageCount <= 1}
                    class="inline-flex h-5 w-5 items-center justify-center rounded text-ink-muted hover:bg-subtle hover:text-accent disabled:opacity-30"
                    title={$t.deletePage}
                    aria-label={`${$t.deletePage} (${$t.pageLabel} ${displayIdx + 1})`}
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
