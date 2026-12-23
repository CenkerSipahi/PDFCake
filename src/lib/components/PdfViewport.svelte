<script lang="ts">
  import {
    ChevronDown,
    ChevronUp,
    FilePlus2,
    FolderOpen,
    Highlighter,
    Info,
    Layers,
    MousePointer2,
    Pencil,
    Search,
    StickyNote,
    Trash2,
    Type,
    Undo2,
    X,
  } from 'lucide-svelte';
  import { t } from '../i18n';
  import { ByteBudgetLruCache, releaseCanvasMemory } from '../pdf/lruCache';
  import {
    getPageDimensions,
    renderPageToCanvas,
    searchPdfText,
    type LoadedPdfDocument,
  } from '../pdf/viewerEngine';
  import type {
    AnnotationItem,
    AnnotationTool,
    NormalizedPoint,
    PdfTab,
    ReadingFilter,
    SearchMatch,
  } from '../types';

  interface Props {
    activeTab: PdfTab | null;
    pdfDoc: LoadedPdfDocument | null;
    readingFilter: ReadingFilter;
    searchOpen: boolean;
    onCloseSearch: () => void;
    onCurrentPageChange: (page: number) => void;
    onOpenFiles: () => void;
    onOpenSample: () => void;
    onOpenTools: () => void;
    onOpenMetadata: () => void;
    onAddAnnotation: (item: AnnotationItem) => void;
    onUndoAnnotation: () => void;
    onClearPageAnnotations: (page: number) => void;
    onDropFiles: (files: File[]) => void;
  }

  let {
    activeTab,
    pdfDoc,
    readingFilter,
    searchOpen,
    onCloseSearch,
    onCurrentPageChange,
    onOpenFiles,
    onOpenSample,
    onOpenTools,
    onOpenMetadata,
    onAddAnnotation,
    onUndoAnnotation,
    onClearPageAnnotations,
    onDropFiles,
  }: Props = $props();

  let scrollEl = $state<HTMLDivElement | null>(null);
  let dragOverViewport = $state(false);
  let activeTool = $state<AnnotationTool>('cursor');

  // Search state
  let searchQuery = $state('');
  let searchInputEl = $state<HTMLInputElement | null>(null);
  let searchMatches = $state<SearchMatch[]>([]);
  let searchIndex = $state(0);
  let searching = $state(false);
  let searchTimer: ReturnType<typeof setTimeout> | null = null;

  // Virtualization state: visible pages ±1 buffer
  let visiblePages = $state<number[]>([1, 2]);
  let defaultPageSize = $state<{ width: number; height: number }>({ width: 595, height: 842 });
  let pageSizeMap = $state<Record<number, { width: number; height: number }>>({});
  const pageElements = new Map<number, HTMLDivElement>();
  const canvasElements = new Map<number, HTMLCanvasElement>();

  // Strict 96 MB LRU cache for rendered main viewport canvases
  const PAGE_CACHE_BUDGET = 96 * 1024 * 1024;
  const pageCache = new ByteBudgetLruCache<HTMLCanvasElement>(
    PAGE_CACHE_BUDGET,
    (_key, canvas) => {
      releaseCanvasMemory(canvas);
    },
  );
  const renderedSignature = new Map<string, string>();
  const renderGeneration = new Map<number, number>();

  // Annotation drafting state
  let highlightDraft = $state<{
    page: number;
    startX: number;
    startY: number;
    currX: number;
    currY: number;
  } | null>(null);
  let drawDraft = $state<{ page: number; points: NormalizedPoint[] } | null>(null);
  let inlineDraft = $state<{
    page: number;
    type: 'note' | 'text';
    x: number;
    y: number;
    value: string;
  } | null>(null);

  const filterClass = $derived(
    readingFilter === 'sepia'
      ? 'pdf-filter-sepia'
      : readingFilter === 'soft-invert'
        ? 'pdf-filter-soft-invert'
        : 'pdf-filter-original',
  );

  const pages = $derived(
    activeTab ? Array.from({ length: activeTab.pageCount }, (_, i) => i + 1) : [],
  );

  // Focus search input whenever opened
  $effect(() => {
    if (searchOpen) {
      setTimeout(() => searchInputEl?.focus(), 0);
    }
  });

  // Reset caches & measure default page dimensions when active document changes
  $effect(() => {
    const doc = pdfDoc;
    const tabId = activeTab?.id ?? '';
    pageCache.clear();
    renderedSignature.clear();
    visiblePages = [1, 2];
    searchMatches = [];
    searchIndex = 0;
    inlineDraft = null;
    highlightDraft = null;
    drawDraft = null;

    if (doc && tabId) {
      void getPageDimensions(doc, 1).then((dims) => {
        defaultPageSize = dims;
      });
    }

    return () => {
      pageCache.clear();
      renderedSignature.clear();
    };
  });

  // Re-render visible pages + ±1 buffer whenever zoom, rotations, or visible set change
  $effect(() => {
    const doc = pdfDoc;
    const tab = activeTab;
    if (!doc || !tab) return;

    const zoom = tab.zoom;
    const rotations = tab.rotationByPage;
    const targetSet = new Set<number>();

    for (const p of visiblePages) {
      for (let d = -1; d <= 1; d++) {
        const candidate = p + d;
        if (candidate >= 1 && candidate <= tab.pageCount) {
          targetSet.add(candidate);
        }
      }
    }

    // Evict canvases outside visible ±1 window to keep RAM bounded
    for (const [pageNum, canvas] of canvasElements.entries()) {
      if (!targetSet.has(pageNum)) {
        const cacheKey = `${tab.id}:p:${pageNum}`;
        if (pageCache.has(cacheKey)) {
          pageCache.delete(cacheKey);
        } else {
          releaseCanvasMemory(canvas);
        }
        renderedSignature.delete(cacheKey);
      }
    }

    for (const pageNum of targetSet) {
      const canvas = canvasElements.get(pageNum);
      if (!canvas) continue;
      const rotation = rotations[pageNum] ?? 0;
      const cacheKey = `${tab.id}:p:${pageNum}`;
      const sig = `${zoom.toFixed(2)}:${rotation}`;
      if (renderedSignature.get(cacheKey) === sig && canvas.width > 0) {
        pageCache.get(cacheKey);
        continue;
      }

      const gen = (renderGeneration.get(pageNum) ?? 0) + 1;
      renderGeneration.set(pageNum, gen);

      void renderPageToCanvas(doc, pageNum, canvas, zoom, rotation)
        .then((res) => {
          if (renderGeneration.get(pageNum) !== gen) return;
          pageCache.set(cacheKey, canvas, res.byteEstimate);
          renderedSignature.set(cacheKey, sig);
          pageSizeMap = {
            ...pageSizeMap,
            [pageNum]: {
              width: Math.round(res.width / zoom),
              height: Math.round(res.height / zoom),
            },
          };
        })
        .catch(() => {
          // Ignore cancelled renders during rapid zoom/scroll
        });
    }
  });

  export function scrollToPage(pageNum: number): void {
    const el = pageElements.get(pageNum);
    if (el) {
      el.scrollIntoView({ behavior: 'smooth', block: 'start' });
    }
    if (!visiblePages.includes(pageNum)) {
      visiblePages = [pageNum];
    }
  }

  export function getContainerWidth(): number {
    return scrollEl ? Math.max(320, scrollEl.clientWidth - 64) : 760;
  }

  function getEstimatedSize(pageNum: number, zoom: number, rotation: number): { width: number; height: number } {
    const base = pageSizeMap[pageNum] ?? defaultPageSize;
    const swapped = rotation === 90 || rotation === 270;
    const w = swapped ? base.height : base.width;
    const h = swapped ? base.width : base.height;
    return {
      width: Math.round(w * zoom),
      height: Math.round(h * zoom),
    };
  }

  function pageObserverAction(node: HTMLDivElement, pageNum: number) {
    pageElements.set(pageNum, node);

    const observer = new IntersectionObserver(
      (entries) => {
        const current = new Set(visiblePages);
        let bestRatio = 0;
        let bestPage: number | null = null;

        for (const entry of entries) {
          if (entry.isIntersecting) {
            current.add(pageNum);
            if (entry.intersectionRatio > bestRatio) {
              bestRatio = entry.intersectionRatio;
              bestPage = pageNum;
            }
          } else {
            current.delete(pageNum);
          }
        }

        if (current.size > 0) {
          visiblePages = Array.from(current).sort((a, b) => a - b);
        }
        if (bestPage !== null && activeTab && bestPage !== activeTab.currentPage) {
          onCurrentPageChange(bestPage);
        }
      },
      {
        root: scrollEl,
        rootMargin: '120px 0px',
        threshold: [0, 0.25, 0.6],
      },
    );

    observer.observe(node);

    return {
      destroy() {
        observer.disconnect();
        pageElements.delete(pageNum);
      },
    };
  }

  function registerCanvas(node: HTMLCanvasElement, pageNum: number) {
    canvasElements.set(pageNum, node);
    return {
      destroy() {
        releaseCanvasMemory(node);
        canvasElements.delete(pageNum);
      },
    };
  }

  function handleSearchInput() {
    if (searchTimer) clearTimeout(searchTimer);
    const q = searchQuery.trim();
    if (!pdfDoc || !q) {
      searchMatches = [];
      searchIndex = 0;
      return;
    }
    searching = true;
    searchTimer = setTimeout(async () => {
      try {
        if (!pdfDoc) return;
        const found = await searchPdfText(pdfDoc, q);
        searchMatches = found;
        searchIndex = 0;
        if (found.length > 0) {
          scrollToPage(found[0].page);
          onCurrentPageChange(found[0].page);
        }
      } finally {
        searching = false;
      }
    }, 180);
  }

  function stepSearch(delta: -1 | 1) {
    if (searchMatches.length === 0) return;
    searchIndex = (searchIndex + delta + searchMatches.length) % searchMatches.length;
    const match = searchMatches[searchIndex];
    scrollToPage(match.page);
    onCurrentPageChange(match.page);
  }

  function getNormCoords(event: PointerEvent, el: HTMLElement): NormalizedPoint {
    const rect = el.getBoundingClientRect();
    const x = Math.min(1, Math.max(0, (event.clientX - rect.left) / Math.max(1, rect.width)));
    const y = Math.min(1, Math.max(0, (event.clientY - rect.top) / Math.max(1, rect.height)));
    return { x, y };
  }

  function handleOverlayPointerDown(pageNum: number, event: PointerEvent) {
    if (activeTool === 'cursor') return;
    const el = event.currentTarget as HTMLElement;
    const pt = getNormCoords(event, el);

    if (activeTool === 'highlight') {
      el.setPointerCapture(event.pointerId);
      highlightDraft = {
        page: pageNum,
        startX: pt.x,
        startY: pt.y,
        currX: pt.x,
        currY: pt.y,
      };
    } else if (activeTool === 'draw') {
      el.setPointerCapture(event.pointerId);
      drawDraft = { page: pageNum, points: [pt] };
    } else if (activeTool === 'note' || activeTool === 'text') {
      inlineDraft = {
        page: pageNum,
        type: activeTool,
        x: pt.x,
        y: pt.y,
        value: '',
      };
    }
  }

  function handleOverlayPointerMove(pageNum: number, event: PointerEvent) {
    const el = event.currentTarget as HTMLElement;
    if (highlightDraft && highlightDraft.page === pageNum) {
      const pt = getNormCoords(event, el);
      highlightDraft = { ...highlightDraft, currX: pt.x, currY: pt.y };
    } else if (drawDraft && drawDraft.page === pageNum) {
      const pt = getNormCoords(event, el);
      const prev = drawDraft.points[drawDraft.points.length - 1];
      if (!prev || Math.hypot(pt.x - prev.x, pt.y - prev.y) > 0.004) {
        drawDraft = { page: pageNum, points: [...drawDraft.points, pt] };
      }
    }
  }

  function handleOverlayPointerUp(pageNum: number) {
    if (highlightDraft && highlightDraft.page === pageNum) {
      const x = Math.min(highlightDraft.startX, highlightDraft.currX);
      const y = Math.min(highlightDraft.startY, highlightDraft.currY);
      const width = Math.abs(highlightDraft.currX - highlightDraft.startX);
      const height = Math.max(0.022, Math.abs(highlightDraft.currY - highlightDraft.startY));
      highlightDraft = null;
      if (width > 0.015) {
        onAddAnnotation({
          id: `ann-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
          page: pageNum,
          type: 'highlight',
          color: '#F5C451',
          x,
          y,
          width,
          height,
          createdAt: Date.now(),
        });
      }
    } else if (drawDraft && drawDraft.page === pageNum) {
      const pts = drawDraft.points;
      drawDraft = null;
      if (pts.length >= 2) {
        onAddAnnotation({
          id: `ann-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
          page: pageNum,
          type: 'draw',
          color: '#D95D39',
          x: pts[0].x,
          y: pts[0].y,
          points: pts,
          createdAt: Date.now(),
        });
      }
    }
  }

  function commitInlineDraft() {
    if (!inlineDraft) return;
    const text = inlineDraft.value.trim();
    if (text) {
      onAddAnnotation({
        id: `ann-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
        page: inlineDraft.page,
        type: inlineDraft.type,
        color: inlineDraft.type === 'note' ? '#D99B26' : '#D95D39',
        x: inlineDraft.x,
        y: inlineDraft.y,
        text,
        createdAt: Date.now(),
      });
    }
    inlineDraft = null;
  }

  function handleDragOver(event: DragEvent) {
    if (!event.dataTransfer?.types.includes('Files')) return;
    event.preventDefault();
    dragOverViewport = true;
  }

  function handleDragLeave(event: DragEvent) {
    if (event.currentTarget === event.target) {
      dragOverViewport = false;
    }
  }

  function handleDrop(event: DragEvent) {
    event.preventDefault();
    dragOverViewport = false;
    const files = Array.from(event.dataTransfer?.files ?? []).filter(
      (f) => f.type === 'application/pdf' || f.name.toLowerCase().endsWith('.pdf'),
    );
    if (files.length > 0) {
      onDropFiles(files);
    }
  }

  const tools = $derived<Array<{ id: AnnotationTool; label: string; icon: typeof MousePointer2 }>>([
    { id: 'cursor', label: $t.toolCursor, icon: MousePointer2 },
    { id: 'highlight', label: $t.toolHighlight, icon: Highlighter },
    { id: 'note', label: $t.toolNote, icon: StickyNote },
    { id: 'draw', label: $t.toolDraw, icon: Pencil },
    { id: 'text', label: $t.toolText, icon: Type },
  ]);

  function toolHint(tool: AnnotationTool): string {
    if (tool === 'highlight') return $t.annotationHintHighlight;
    if (tool === 'note') return $t.annotationHintNote;
    if (tool === 'draw') return $t.annotationHintDraw;
    if (tool === 'text') return $t.annotationHintText;
    return '';
  }

  function pointsToSvg(points: NormalizedPoint[]): string {
    return points.map((p) => `${(p.x * 100).toFixed(2)},${(p.y * 100).toFixed(2)}`).join(' ');
  }
</script>

<main
  class="relative flex min-w-0 flex-1 flex-col overflow-hidden bg-canvas"
  ondragover={handleDragOver}
  ondragleave={handleDragLeave}
  ondrop={handleDrop}
>
  {#if dragOverViewport}
    <div
      class="pointer-events-none fixed inset-0 z-40 flex items-center justify-center bg-canvas/85 backdrop-blur-[1px]"
    >
      <div class="rounded-xl border-2 border-dashed border-accent bg-surface px-8 py-6 text-sm font-medium text-ink shadow-popover">
        {$t.dropHere}
      </div>
    </div>
  {/if}

  {#if !activeTab || !pdfDoc}
    <!-- Quiet editorial empty state -->
    <div class="flex flex-1 flex-col items-center justify-center px-6 py-12 text-center">
      <div class="max-w-[440px]">
        <img
          src="/brand/logo-horizontal.svg"
          alt="PDFCake"
          class="mx-auto mb-6 h-8 w-auto dark:hidden"
          draggable="false"
        />
        <img
          src="/brand/logo-horizontal-dark.svg"
          alt="PDFCake"
          class="mx-auto mb-6 hidden h-8 w-auto dark:block"
          draggable="false"
        />

        <h1 class="text-2xl font-semibold tracking-tight text-ink">
          {$t.welcomeTitle}
        </h1>
        <p class="mt-2.5 text-sm leading-relaxed text-ink-muted">
          {$t.welcomeSubtitle}
        </p>

        <div class="mt-6 flex flex-wrap items-center justify-center gap-2.5">
          <button
            type="button"
            onclick={onOpenFiles}
            class="inline-flex h-9 items-center gap-2 rounded-lg bg-accent-solid px-4 text-sm font-medium text-accent-ink transition-colors hover:bg-accent-hover"
          >
            <FolderOpen size={15} strokeWidth={2} />
            {$t.openPdf}
          </button>
          <button
            type="button"
            onclick={onOpenSample}
            class="inline-flex h-9 items-center gap-2 rounded-lg border border-line bg-surface px-4 text-sm font-medium text-ink transition-colors hover:bg-subtle"
          >
            <FilePlus2 size={15} strokeWidth={1.75} />
            {$t.openSample}
          </button>
        </div>

        <p class="mt-4 text-xs text-ink-muted">{$t.localOnlyNote}</p>

        <!-- Minimal shortcut reference -->
        <div
          class="mt-8 grid grid-cols-2 gap-x-6 gap-y-2 rounded-lg border border-line bg-surface px-4 py-3.5 text-left text-xs"
        >
          <div class="flex items-center justify-between gap-2">
            <span class="text-ink-muted">{$t.shortcutOpen}</span>
            <kbd class="rounded border border-line bg-canvas px-1.5 py-0.5 font-mono text-[10px] text-ink">Ctrl+O</kbd>
          </div>
          <div class="flex items-center justify-between gap-2">
            <span class="text-ink-muted">{$t.shortcutPalette}</span>
            <kbd class="rounded border border-line bg-canvas px-1.5 py-0.5 font-mono text-[10px] text-ink">Ctrl+K</kbd>
          </div>
          <div class="flex items-center justify-between gap-2">
            <span class="text-ink-muted">{$t.shortcutSidebar}</span>
            <kbd class="rounded border border-line bg-canvas px-1.5 py-0.5 font-mono text-[10px] text-ink">Ctrl+B</kbd>
          </div>
          <div class="flex items-center justify-between gap-2">
            <span class="text-ink-muted">{$t.shortcutFilter}</span>
            <kbd class="rounded border border-line bg-canvas px-1.5 py-0.5 font-mono text-[10px] text-ink">Shift+I</kbd>
          </div>
        </div>
      </div>
    </div>
  {:else}
    <!-- Contextual slim annotation toolbar -->
    <div
      class="flex h-9 shrink-0 items-center justify-between gap-2 border-b border-line bg-surface/90 px-3"
    >
      <div class="flex items-center gap-0.5">
        {#each tools as tool (tool.id)}
          {@const Icon = tool.icon}
          {@const selected = activeTool === tool.id}
          <button
            type="button"
            onclick={() => {
              activeTool = tool.id;
              inlineDraft = null;
            }}
            class="inline-flex h-7 items-center gap-1 rounded-md px-2 text-xs font-medium transition-colors"
            class:bg-accent-soft={selected}
            class:text-accent={selected}
            class:text-ink-muted={!selected}
            class:hover:bg-subtle={!selected}
            class:hover:text-ink={!selected}
            title={tool.label}
            aria-label={tool.label}
            aria-pressed={selected}
          >
            <Icon size={14} strokeWidth={1.75} />
            <span class="hidden md:inline">{tool.label}</span>
          </button>
        {/each}

        <div class="mx-1.5 h-4 w-px bg-line"></div>

        <button
          type="button"
          disabled={activeTab.annotations.length === 0}
          onclick={onUndoAnnotation}
          class="inline-flex h-7 w-7 items-center justify-center rounded-md text-ink-muted transition-colors hover:bg-subtle hover:text-ink disabled:opacity-35"
          title={$t.undoAnnotation}
          aria-label={$t.undoAnnotation}
        >
          <Undo2 size={14} strokeWidth={1.75} />
        </button>

        <button
          type="button"
          disabled={!activeTab.annotations.some((a) => a.page === activeTab.currentPage)}
          onclick={() => onClearPageAnnotations(activeTab.currentPage)}
          class="inline-flex h-7 w-7 items-center justify-center rounded-md text-ink-muted transition-colors hover:bg-subtle hover:text-accent disabled:opacity-35"
          title={$t.clearAnnotations}
          aria-label={$t.clearAnnotations}
        >
          <Trash2 size={14} strokeWidth={1.75} />
        </button>
      </div>

      <div class="flex items-center gap-2">
        {#if toolHint(activeTool)}
          <span class="hidden text-[11px] text-ink-muted lg:inline">{toolHint(activeTool)}</span>
        {/if}

        <button
          type="button"
          onclick={onOpenTools}
          class="inline-flex h-7 items-center gap-1 rounded-md px-2 text-xs text-ink-muted transition-colors hover:bg-subtle hover:text-ink xl:hidden"
          title={$t.tools}
        >
          <Layers size={14} strokeWidth={1.75} />
          <span class="hidden sm:inline">{$t.tools}</span>
        </button>

        <button
          type="button"
          onclick={onOpenMetadata}
          class="inline-flex h-7 items-center gap-1 rounded-md px-2 text-xs text-ink-muted transition-colors hover:bg-subtle hover:text-ink xl:hidden"
          title={$t.metadata}
        >
          <Info size={14} strokeWidth={1.75} />
        </button>
      </div>
    </div>

    <!-- Inline Ctrl+F search bar -->
    {#if searchOpen}
      <div
        class="absolute right-5 top-12 z-30 flex items-center gap-1.5 rounded-lg border border-line bg-surface px-2.5 py-1.5 shadow-popover"
      >
        <Search size={14} class="shrink-0 text-ink-muted" strokeWidth={1.75} />
        <input
          bind:this={searchInputEl}
          type="text"
          bind:value={searchQuery}
          oninput={handleSearchInput}
          onkeydown={(e) => {
            if (e.key === 'Escape') {
              onCloseSearch();
            } else if (e.key === 'Enter') {
              e.preventDefault();
              stepSearch(e.shiftKey ? -1 : 1);
            }
          }}
          placeholder={$t.searchPlaceholder}
          class="w-44 bg-transparent text-xs text-ink placeholder:text-ink-muted focus:outline-none"
        />
        <span class="tabular-nums min-w-[44px] text-center text-[11px] text-ink-muted">
          {#if searching}
            ...
          {:else if searchQuery.trim() && searchMatches.length === 0}
            0 / 0
          {:else if searchMatches.length > 0}
            {searchIndex + 1} / {searchMatches.length}
          {/if}
        </span>
        <button
          type="button"
          disabled={searchMatches.length === 0}
          onclick={() => stepSearch(-1)}
          class="inline-flex h-6 w-6 items-center justify-center rounded text-ink-muted hover:bg-subtle hover:text-ink disabled:opacity-35"
          aria-label={$t.searchPrev}
        >
          <ChevronUp size={14} />
        </button>
        <button
          type="button"
          disabled={searchMatches.length === 0}
          onclick={() => stepSearch(1)}
          class="inline-flex h-6 w-6 items-center justify-center rounded text-ink-muted hover:bg-subtle hover:text-ink disabled:opacity-35"
          aria-label={$t.searchNext}
        >
          <ChevronDown size={14} />
        </button>
        <button
          type="button"
          onclick={onCloseSearch}
          class="inline-flex h-6 w-6 items-center justify-center rounded text-ink-muted hover:bg-subtle hover:text-ink"
          aria-label={$t.searchClose}
        >
          <X size={13} />
        </button>
      </div>
    {/if}

    <!-- Virtualized scrollable page canvas -->
    <div bind:this={scrollEl} class="min-h-0 flex-1 overflow-auto px-6 py-6">
      <div class="mx-auto flex flex-col items-center gap-6">
        {#each pages as pageNum (pageNum)}
          {@const rot = activeTab.rotationByPage[pageNum] ?? 0}
          {@const est = getEstimatedSize(pageNum, activeTab.zoom, rot)}
          {@const pageAnns = activeTab.annotations.filter((a) => a.page === pageNum)}
          {@const hasSearchHit = searchMatches.some((m) => m.page === pageNum)}
          <div
            use:pageObserverAction={pageNum}
            class="relative shrink-0 overflow-hidden rounded-[2px] bg-white shadow-page dark:shadow-page-dark"
            class:ring-2={hasSearchHit}
            class:ring-accent={hasSearchHit}
            style={`width: ${est.width}px; min-height: ${est.height}px;`}
          >
            <canvas
              use:registerCanvas={pageNum}
              class={`block h-auto w-full bg-white ${filterClass}`}
            ></canvas>

            <!-- Annotation overlay -->
            <div
              class="absolute inset-0 select-none"
              class:pointer-events-none={activeTool === 'cursor'}
              class:cursor-crosshair={activeTool === 'highlight' || activeTool === 'draw'}
              class:cursor-text={activeTool === 'text'}
              class:cursor-copy={activeTool === 'note'}
              role="presentation"
              onpointerdown={(e) => handleOverlayPointerDown(pageNum, e)}
              onpointermove={(e) => handleOverlayPointerMove(pageNum, e)}
              onpointerup={() => handleOverlayPointerUp(pageNum)}
            >
              <!-- Saved highlights -->
              {#each pageAnns as ann (ann.id)}
                {#if ann.type === 'highlight'}
                  <div
                    class="pointer-events-none absolute rounded-[2px]"
                    style={`left: ${ann.x * 100}%; top: ${ann.y * 100}%; width: ${(ann.width ?? 0.2) * 100}%; height: ${(ann.height ?? 0.03) * 100}%; background: ${ann.color}; opacity: 0.34; mix-blend-mode: multiply;`}
                  ></div>
                {:else if ann.type === 'note'}
                  <div
                    class="group pointer-events-auto absolute -translate-x-1/2 -translate-y-1/2"
                    style={`left: ${ann.x * 100}%; top: ${ann.y * 100}%;`}
                  >
                    <div
                      class="flex h-5 w-5 items-center justify-center rounded border border-amber-700/60 bg-amber-200 text-[10px] font-semibold text-amber-950 shadow-sm"
                      title={ann.text}
                    >
                      N
                    </div>
                    {#if ann.text}
                      <div
                        class="pointer-events-none absolute left-6 top-0 z-10 hidden w-44 rounded border border-line bg-surface px-2 py-1 text-[11px] leading-snug text-ink shadow-popover group-hover:block"
                      >
                        {ann.text}
                      </div>
                    {/if}
                  </div>
                {:else if ann.type === 'text'}
                  <div
                    class="pointer-events-none absolute rounded border border-accent/60 bg-white/90 px-1.5 py-0.5 text-xs font-medium text-[#1F242D] shadow-sm"
                    style={`left: ${ann.x * 100}%; top: ${ann.y * 100}%;`}
                  >
                    {ann.text}
                  </div>
                {/if}
              {/each}

              <!-- Saved & draft freehand polylines -->
              <svg
                class="pointer-events-none absolute inset-0 h-full w-full"
                viewBox="0 0 100 100"
                preserveAspectRatio="none"
              >
                {#each pageAnns as ann (ann.id)}
                  {#if ann.type === 'draw' && ann.points && ann.points.length >= 2}
                    <polyline
                      points={pointsToSvg(ann.points)}
                      fill="none"
                      stroke={ann.color}
                      stroke-width="0.45"
                      stroke-linecap="round"
                      stroke-linejoin="round"
                    />
                  {/if}
                {/each}
                {#if drawDraft && drawDraft.page === pageNum && drawDraft.points.length >= 2}
                  <polyline
                    points={pointsToSvg(drawDraft.points)}
                    fill="none"
                    stroke="#D95D39"
                    stroke-width="0.45"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                  />
                {/if}
              </svg>

              <!-- Highlight preview while dragging -->
              {#if highlightDraft && highlightDraft.page === pageNum}
                {@const lx = Math.min(highlightDraft.startX, highlightDraft.currX)}
                {@const ty = Math.min(highlightDraft.startY, highlightDraft.currY)}
                {@const lw = Math.abs(highlightDraft.currX - highlightDraft.startX)}
                {@const lh = Math.max(0.022, Math.abs(highlightDraft.currY - highlightDraft.startY))}
                <div
                  class="pointer-events-none absolute rounded-[2px] border border-amber-500/70 bg-amber-300/35"
                  style={`left: ${lx * 100}%; top: ${ty * 100}%; width: ${lw * 100}%; height: ${lh * 100}%;`}
                ></div>
              {/if}

              <!-- Inline note / text composer -->
              {#if inlineDraft && inlineDraft.page === pageNum}
                <div
                  class="pointer-events-auto absolute z-20 flex items-center gap-1 rounded-md border border-line bg-surface p-1 shadow-popover"
                  style={`left: ${Math.min(72, inlineDraft.x * 100)}%; top: ${Math.min(88, inlineDraft.y * 100)}%;`}
                  role="presentation"
                  onpointerdown={(e) => e.stopPropagation()}
                >
                  <input
                    type="text"
                    bind:value={inlineDraft.value}
                    placeholder={inlineDraft.type === 'note' ? $t.notePrompt : $t.textPrompt}
                    onkeydown={(e) => {
                      if (e.key === 'Enter') {
                        e.preventDefault();
                        commitInlineDraft();
                      } else if (e.key === 'Escape') {
                        e.preventDefault();
                        inlineDraft = null;
                      }
                    }}
                    class="h-7 w-44 rounded bg-canvas px-2 text-xs text-ink focus:outline-none"
                  />
                  <button
                    type="button"
                    onclick={commitInlineDraft}
                    class="h-7 rounded bg-accent-solid px-2 text-[11px] font-medium text-accent-ink"
                  >
                    OK
                  </button>
                </div>
              {/if}
            </div>

            <!-- Subtle page number badge -->
            <span
              class="tabular-nums pointer-events-none absolute bottom-2 right-2 rounded bg-black/50 px-1.5 py-0.5 text-[10px] font-medium text-white opacity-0 transition-opacity hover:opacity-100"
            >
              {pageNum}
            </span>
          </div>
        {/each}
      </div>
    </div>
  {/if}
</main>
