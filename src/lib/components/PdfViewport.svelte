<script lang="ts">
  import {
    BookOpen,
    ChevronDown,
    ChevronUp,
    Clock,
    Eraser,
    FilePlus2,
    FolderOpen,
    Highlighter,
    Info,
    Layers,
    Maximize2,
    MousePointer2,
    PanelLeft,
    PenTool,
    Pencil,
    RotateCw,
    Search,
    StickyNote,
    Trash2,
    Type,
    Undo2,
    X,
    ZoomIn,
    ZoomOut,
  } from 'lucide-svelte';
  import { t } from '../i18n';
  import { isTauri } from '../pdf/bridge';
  import { ByteBudgetLruCache, releaseCanvasMemory } from '../pdf/lruCache';
  import {
    getPageDimensions,
    renderPageTextLayer,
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
    RecentFileEntry,
    SearchMatch,
  } from '../types';

  interface Props {
    activeTab: PdfTab | null;
    pdfDoc: LoadedPdfDocument | null;
    showingHome: boolean;
    recentFiles: RecentFileEntry[];
    hasSessionToRestore: boolean;
    readingFilter: ReadingFilter;
    searchOpen: boolean;
    activeTool: AnnotationTool;
    activeSignatureUrl: string;
    sidebarOpen: boolean;
    bookView: boolean;
    onToggleBookView: () => void;
    onToolChange: (tool: AnnotationTool) => void;
    onCloseSearch: () => void;
    onCurrentPageChange: (page: number) => void;
    onJumpPage: (page: number) => void;
    onZoomChange: (zoom: number) => void;
    onFitWidth: () => void;
    onRotateCurrent: () => void;
    onToggleSidebar: () => void;
    onOpenFiles: () => void;
    onOpenSample: () => void;
    onOpenRecent: (entry: RecentFileEntry) => void;
    onClearRecents: () => void;
    onRestoreSession: () => void;
    onOpenTools: () => void;
    onOpenMetadata: () => void;
    onOpenSignature: () => void;
    onApplyRedactions: () => void;
    onAddAnnotation: (item: AnnotationItem) => void;
    onUndoAnnotation: () => void;
    onClearPageAnnotations: (page: number) => void;
    onDropFiles: (files: File[]) => void;
  }

  let {
    activeTab,
    pdfDoc,
    showingHome,
    recentFiles,
    hasSessionToRestore,
    readingFilter,
    searchOpen,
    activeTool,
    activeSignatureUrl,
    sidebarOpen,
    bookView,
    onToggleBookView,
    onToolChange,
    onCloseSearch,
    onCurrentPageChange,
    onJumpPage,
    onZoomChange,
    onFitWidth,
    onRotateCurrent,
    onToggleSidebar,
    onOpenFiles,
    onOpenSample,
    onOpenRecent,
    onClearRecents,
    onRestoreSession,
    onOpenTools,
    onOpenMetadata,
    onOpenSignature,
    onApplyRedactions,
    onAddAnnotation,
    onUndoAnnotation,
    onClearPageAnnotations,
    onDropFiles,
  }: Props = $props();

  let scrollEl = $state<HTMLDivElement | null>(null);
  let dragOverViewport = $state(false);
  let pageInput = $state('1');

  $effect(() => {
    if (activeTab) {
      pageInput = String(activeTab.currentPage);
    }
  });

  function commitPageInput() {
    if (!activeTab) return;
    const parsed = parseInt(pageInput, 10);
    if (Number.isFinite(parsed) && parsed >= 1 && parsed <= activeTab.pageCount) {
      onJumpPage(parsed);
    } else {
      pageInput = String(activeTab.currentPage);
    }
  }

  // Non-passive Ctrl + Mouse Wheel zoom listener
  $effect(() => {
    const el = scrollEl;
    if (!el) return;
    const handler = (event: WheelEvent) => {
      if (!(event.ctrlKey || event.metaKey) || !activeTab) return;
      event.preventDefault();
      const step = event.deltaY < 0 ? 0.12 : -0.12;
      const next = Number(Math.min(3, Math.max(0.4, activeTab.zoom + step)).toFixed(2));
      onZoomChange(next);
    };
    el.addEventListener('wheel', handler, { passive: false });
    return () => el.removeEventListener('wheel', handler);
  });

  // Search state
  let searchQuery = $state('');
  let searchInputEl = $state<HTMLInputElement | null>(null);
  let searchMatches = $state<SearchMatch[]>([]);
  let searchIndex = $state(0);
  let searching = $state(false);
  let searchTimer: ReturnType<typeof setTimeout> | null = null;

  // Strict 1-pixel visibility virtualization (zero off-screen buffer)
  let visiblePages = $state<number[]>([1]);
  let defaultPageSize = $state<{ width: number; height: number }>({ width: 595, height: 842 });
  let pageSizeMap = $state<Record<number, { width: number; height: number }>>({});
  const pageElements = new Map<number, HTMLDivElement>();
  const canvasElements = new Map<number, HTMLCanvasElement>();
  const textLayerElements = new Map<number, HTMLDivElement>();

  // Tight 36 MB LRU cache for rendered main viewport canvases
  const PAGE_CACHE_BUDGET = 36 * 1024 * 1024;
  const pageCache = new ByteBudgetLruCache<HTMLCanvasElement>(
    PAGE_CACHE_BUDGET,
    (key, canvas) => {
      releaseCanvasMemory(canvas);
      renderedSignature.delete(key);
    },
  );
  const renderedSignature = new Map<string, string>();
  const textRenderedSignature = new Map<string, string>();
  const renderGeneration = new Map<number, number>();
  const activeRenderTasks = new Map<number, { cancel: () => void }>();
  let scrollRafId = 0;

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

  function recomputeVisiblePages() {
    if (!scrollEl || !activeTab) return;
    const cr = scrollEl.getBoundingClientRect();
    const next: number[] = [];
    let bestPage: number | null = null;
    let bestOverlap = 0;

    for (const [pageNum, el] of pageElements.entries()) {
      const r = el.getBoundingClientRect();
      const overlapX = Math.min(r.right, cr.right) - Math.max(r.left, cr.left);
      const overlapY = Math.min(r.bottom, cr.bottom) - Math.max(r.top, cr.top);
      if (overlapX > 0 && overlapY > 0) {
        next.push(pageNum);
        const area = overlapX * overlapY;
        if (area > bestOverlap) {
          bestOverlap = area;
          bestPage = pageNum;
        }
      }
    }

    next.sort((a, b) => a - b);
    if (next.length > 0) {
      const changed =
        next.length !== visiblePages.length || next.some((p, i) => p !== visiblePages[i]);
      if (changed) visiblePages = next;
      if (bestPage !== null && bestPage !== activeTab.currentPage) {
        onCurrentPageChange(bestPage);
      }
    } else if (activeTab.pageCount > 0 && visiblePages.length === 0) {
      visiblePages = [Math.min(Math.max(1, activeTab.currentPage), activeTab.pageCount)];
    }
  }

  function scheduleRecomputeVisible() {
    if (scrollRafId) return;
    scrollRafId = requestAnimationFrame(() => {
      scrollRafId = 0;
      recomputeVisiblePages();
    });
  }

  // Reset caches & measure default page dimensions when active document changes
  $effect(() => {
    const doc = pdfDoc;
    const tabId = activeTab?.id ?? '';
    pageCache.clear();
    renderedSignature.clear();
    textRenderedSignature.clear();
    for (const task of activeRenderTasks.values()) {
      try { task.cancel(); } catch { /* ignore */ }
    }
    activeRenderTasks.clear();
    for (const el of textLayerElements.values()) {
      el.innerHTML = '';
    }
    visiblePages = [1];
    searchMatches = [];
    searchIndex = 0;
    inlineDraft = null;
    highlightDraft = null;
    drawDraft = null;

    if (doc && tabId) {
      void getPageDimensions(doc, 1).then((dims) => {
        defaultPageSize = dims;
        scheduleRecomputeVisible();
      });
    }

    return () => {
      if (scrollRafId) {
        cancelAnimationFrame(scrollRafId);
        scrollRafId = 0;
      }
      pageCache.clear();
      renderedSignature.clear();
      textRenderedSignature.clear();
    };
  });

  // Recompute visible pages whenever zoom or book view changes (zero layout drift)
  $effect(() => {
    void activeTab?.zoom;
    void bookView;
    void activeTab?.pageCount;
    scheduleRecomputeVisible();
  });

  // Render STRICTLY visible pages (>=1 pixel inside scroll viewport) & immediately evict off-screen pages
  $effect(() => {
    const doc = pdfDoc;
    const tab = activeTab;
    if (!doc || !tab) return;

    const zoom = tab.zoom;
    const rotations = tab.rotationByPage;
    const targetSet = new Set<number>(visiblePages.filter((p) => p >= 1 && p <= tab.pageCount));

    // Evict canvases & text layers outside visible viewport to keep RAM minimal
    for (const [pageNum, canvas] of canvasElements.entries()) {
      if (!targetSet.has(pageNum)) {
        const prevTask = activeRenderTasks.get(pageNum);
        if (prevTask) {
          try { prevTask.cancel(); } catch { /* ignore */ }
          activeRenderTasks.delete(pageNum);
        }
        renderGeneration.set(pageNum, (renderGeneration.get(pageNum) ?? 0) + 1);
        const cacheKey = `${tab.id}:p:${pageNum}`;
        if (pageCache.has(cacheKey)) {
          pageCache.delete(cacheKey);
        } else {
          releaseCanvasMemory(canvas);
        }
        renderedSignature.delete(cacheKey);
        const textEl = textLayerElements.get(pageNum);
        if (textEl) textEl.innerHTML = '';
        textRenderedSignature.delete(cacheKey);
      }
    }

    for (const pageNum of targetSet) {
      const canvas = canvasElements.get(pageNum);
      if (!canvas) continue;
      const rotation = rotations[pageNum] ?? 0;
      const cacheKey = `${tab.id}:p:${pageNum}`;
      const sig = `${zoom.toFixed(2)}:${rotation}`;
      const needsCanvas = renderedSignature.get(cacheKey) !== sig || canvas.width === 0;
      const textEl = textLayerElements.get(pageNum);
      const needsText = Boolean(textEl) && textRenderedSignature.get(cacheKey) !== sig;

      if (!needsCanvas && !needsText) {
        pageCache.get(cacheKey);
        continue;
      }

      const prevTask = activeRenderTasks.get(pageNum);
      if (prevTask) {
        try { prevTask.cancel(); } catch { /* ignore */ }
        activeRenderTasks.delete(pageNum);
      }

      const gen = (renderGeneration.get(pageNum) ?? 0) + 1;
      renderGeneration.set(pageNum, gen);

      if (needsCanvas) {
        void renderPageToCanvas(doc, pageNum, canvas, zoom, rotation, (task) => {
          if (renderGeneration.get(pageNum) !== gen) {
            try { task.cancel(); } catch { /* ignore */ }
            return;
          }
          activeRenderTasks.set(pageNum, task);
        })
          .then((res) => {
            if (renderGeneration.get(pageNum) !== gen) return;
            activeRenderTasks.delete(pageNum);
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
            if (renderGeneration.get(pageNum) === gen) {
              activeRenderTasks.delete(pageNum);
            }
          });
      }

      if (needsText && textEl) {
        void renderPageTextLayer(doc, pageNum, textEl, zoom, rotation)
          .then(() => {
            if (renderGeneration.get(pageNum) !== gen) return;
            textRenderedSignature.set(cacheKey, sig);
          })
          .catch(() => {
            // Ignore cancelled or text-less page text layer errors
          });
      }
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
      () => {
        scheduleRecomputeVisible();
      },
      {
        root: scrollEl ?? undefined,
        rootMargin: '0px',
        threshold: 0,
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

  function registerTextLayer(node: HTMLDivElement, pageNum: number) {
    textLayerElements.set(pageNum, node);
    return {
      destroy() {
        node.innerHTML = '';
        textLayerElements.delete(pageNum);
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

    if (activeTool === 'highlight' || activeTool === 'redact') {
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
    } else if (activeTool === 'signature') {
      if (!activeSignatureUrl) {
        onOpenSignature();
        return;
      }
      onAddAnnotation({
        id: `sig-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
        page: pageNum,
        type: 'signature',
        color: '#1f242d',
        x: Math.min(0.76, Math.max(0.02, pt.x - 0.11)),
        y: Math.min(0.9, Math.max(0.02, pt.y - 0.04)),
        width: 0.22,
        height: 0.08,
        imageDataUrl: activeSignatureUrl,
        createdAt: Date.now(),
      });
      onToolChange('cursor');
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
        const isRedact = activeTool === 'redact';
        onAddAnnotation({
          id: `ann-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
          page: pageNum,
          type: isRedact ? 'redact' : 'highlight',
          color: isRedact ? '#000000' : '#F5C451',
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
    { id: 'signature', label: $t.toolSignature, icon: PenTool },
    { id: 'redact', label: $t.toolRedact, icon: Eraser },
  ]);

  const queuedRedactions = $derived(
    activeTab ? activeTab.annotations.filter((a) => a.type === 'redact').length : 0,
  );

  function toolHint(tool: AnnotationTool): string {
    if (tool === 'highlight') return $t.annotationHintHighlight;
    if (tool === 'note') return $t.annotationHintNote;
    if (tool === 'draw') return $t.annotationHintDraw;
    if (tool === 'text') return $t.annotationHintText;
    if (tool === 'signature') return $t.annotationHintSignature;
    if (tool === 'redact') return $t.annotationHintRedact;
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

  {#if showingHome || !activeTab || !pdfDoc}
    <!-- Acrobat-style Home / Recent Files Dashboard -->
    <div class="flex flex-1 flex-col items-center justify-center overflow-auto px-6 py-10">
      <div class="w-full max-w-[680px]">
        <div class="text-center">
          <img
            src="/brand/logo-horizontal.svg"
            alt="PDFCake"
            class="mx-auto mb-5 h-8 w-auto dark:hidden"
            draggable="false"
          />
          <img
            src="/brand/logo-horizontal-dark.svg"
            alt="PDFCake"
            class="mx-auto mb-5 hidden h-8 w-auto dark:block"
            draggable="false"
          />
          <h1 class="text-2xl font-semibold tracking-tight text-ink">
            {$t.welcomeTitle}
          </h1>
          <p class="mx-auto mt-2 max-w-[460px] text-sm leading-relaxed text-ink-muted">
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
            {#if hasSessionToRestore && isTauri()}
              <button
                type="button"
                onclick={onRestoreSession}
                class="inline-flex h-9 items-center gap-2 rounded-lg border border-line bg-surface px-4 text-sm font-medium text-ink transition-colors hover:bg-subtle"
              >
                <Clock size={15} strokeWidth={1.75} />
                {$t.restoreSession}
              </button>
            {/if}
          </div>
          <p class="mt-3 text-xs text-ink-muted">{$t.localOnlyNote}</p>
        </div>

        <!-- Recent Files Card -->
        <div class="mt-8 rounded-xl border border-line bg-surface p-4">
          <div class="mb-3 flex items-center justify-between">
            <h2 class="flex items-center gap-2 text-xs font-semibold uppercase tracking-wide text-ink-muted">
              <Clock size={13} />
              {$t.recentFiles}
            </h2>
            {#if recentFiles.length > 0}
              <button
                type="button"
                onclick={onClearRecents}
                class="text-[11px] text-ink-muted hover:text-accent"
              >
                {$t.clearRecents}
              </button>
            {/if}
          </div>
          {#if recentFiles.length === 0}
            <p class="py-4 text-center text-xs text-ink-muted">{$t.noRecentFiles}</p>
          {:else}
            <div class="grid grid-cols-1 gap-1.5 sm:grid-cols-2">
              {#each recentFiles as entry (`${entry.filePath ?? entry.name}-${entry.lastOpenedAt}`)}
                <button
                  type="button"
                  onclick={() => onOpenRecent(entry)}
                  class="flex items-center justify-between gap-2 rounded-lg border border-line bg-canvas px-3 py-2 text-left transition-colors hover:border-accent/50 hover:bg-subtle"
                >
                  <span class="min-w-0 flex-1">
                    <span class="block truncate text-xs font-medium text-ink">{entry.name}</span>
                    <span class="block truncate text-[10px] text-ink-muted">
                      {entry.filePath ?? $t.desktopOnlyNote}
                    </span>
                  </span>
                  <span class="tabular-nums shrink-0 rounded bg-surface px-1.5 py-0.5 text-[10px] text-ink-muted">
                    {entry.pageCount} {$t.pagesShort}
                  </span>
                </button>
              {/each}
            </div>
          {/if}
        </div>

        <!-- Minimal shortcut reference -->
        <div class="mt-5 grid grid-cols-2 gap-x-6 gap-y-2 rounded-lg border border-line bg-surface px-4 py-3 text-left text-xs sm:grid-cols-4">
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
            <span class="text-ink-muted">Zoom</span>
            <kbd class="rounded border border-line bg-canvas px-1.5 py-0.5 font-mono text-[10px] text-ink">Ctrl+Wheel</kbd>
          </div>
        </div>
      </div>
    </div>
  {:else}
    <!-- Active tool hint or queued redactions banner -->
    {#if queuedRedactions > 0}
      <div class="flex h-8 shrink-0 items-center justify-center gap-3 border-b border-accent/40 bg-accent-soft px-3 text-xs text-ink">
        <span class="font-medium">
          {queuedRedactions} {$t.applyRedactionsBanner}
        </span>
        <button
          type="button"
          onclick={onApplyRedactions}
          class="rounded bg-accent-solid px-2.5 py-0.5 text-[11px] font-medium text-accent-ink hover:bg-accent-hover"
        >
          {$t.applyRedactionsNow}
        </button>
      </div>
    {:else if toolHint(activeTool)}
      <div class="flex h-7 shrink-0 items-center justify-center border-b border-line bg-surface/90 px-3 text-[11px] text-ink-muted">
        {toolHint(activeTool)}
      </div>
    {/if}

    <!-- Acrobat-style Floating Left Vertical Quick-Tools Rail -->
    <div
      data-tour="left-rail"
      class="absolute left-3 top-1/2 z-20 flex -translate-y-1/2 flex-col items-center gap-1 rounded-xl border border-line bg-surface/95 p-1.5 shadow-popover backdrop-blur-sm"
      role="toolbar"
      aria-label="Annotation tools"
    >
      {#each tools as tool (tool.id)}
        {@const Icon = tool.icon}
        {@const selected = activeTool === tool.id}
        <button
          type="button"
          onclick={() => {
            if (tool.id === 'signature' && !activeSignatureUrl) {
              onOpenSignature();
              return;
            }
            onToolChange(tool.id);
            inlineDraft = null;
          }}
          class={[
            'inline-flex h-8 w-8 items-center justify-center rounded-lg transition-colors',
            selected
              ? 'bg-accent-solid text-accent-ink'
              : 'text-ink-muted hover:bg-subtle hover:text-ink',
          ].join(' ')}
          title={tool.label}
          aria-label={tool.label}
          aria-pressed={selected}
        >
          <Icon size={15} strokeWidth={1.85} />
        </button>
      {/each}

      <div class="my-0.5 h-px w-5 bg-line"></div>

      <button
        type="button"
        disabled={activeTab.annotations.length === 0}
        onclick={onUndoAnnotation}
        class="inline-flex h-8 w-8 items-center justify-center rounded-lg text-ink-muted transition-colors hover:bg-subtle hover:text-ink disabled:opacity-35"
        title={$t.undoAnnotation}
        aria-label={$t.undoAnnotation}
      >
        <Undo2 size={14} strokeWidth={1.8} />
      </button>

      <button
        type="button"
        disabled={!activeTab.annotations.some((a) => a.page === activeTab.currentPage)}
        onclick={() => onClearPageAnnotations(activeTab.currentPage)}
        class="inline-flex h-8 w-8 items-center justify-center rounded-lg text-ink-muted transition-colors hover:bg-subtle hover:text-accent disabled:opacity-35"
        title={$t.clearAnnotations}
        aria-label={$t.clearAnnotations}
      >
        <Trash2 size={14} strokeWidth={1.8} />
      </button>
    </div>

    <!-- Acrobat-style Right Slim Utility Rail -->
    <div
      data-tour="right-rail"
      class="absolute bottom-3 right-3 top-3 z-20 flex w-10 flex-col items-center justify-between rounded-xl border border-line bg-surface/95 py-2 shadow-popover backdrop-blur-sm"
      aria-label="Document utilities"
    >
      <div class="flex flex-col items-center gap-1">
        <button
          type="button"
          onclick={onToggleSidebar}
          class={[
            'inline-flex h-7 w-7 items-center justify-center rounded-md transition-colors',
            sidebarOpen ? 'bg-accent-soft text-accent' : 'text-ink-muted hover:bg-subtle hover:text-ink',
          ].join(' ')}
          title={`${$t.toggleSidebar} (Ctrl+B)`}
          aria-label={$t.toggleSidebar}
        >
          <PanelLeft size={14} strokeWidth={1.8} />
        </button>
        <button
          type="button"
          onclick={onToggleBookView}
          class={[
            'inline-flex h-7 w-7 items-center justify-center rounded-md transition-colors',
            bookView ? 'bg-accent-soft text-accent' : 'text-ink-muted hover:bg-subtle hover:text-ink',
          ].join(' ')}
          title={bookView ? $t.singleView : $t.bookView}
          aria-label={bookView ? $t.singleView : $t.bookView}
        >
          <BookOpen size={14} strokeWidth={1.8} />
        </button>
        <button
          type="button"
          onclick={onOpenTools}
          class="inline-flex h-7 w-7 items-center justify-center rounded-md text-ink-muted hover:bg-subtle hover:text-ink"
          title={$t.tools}
          aria-label={$t.tools}
        >
          <Layers size={14} strokeWidth={1.8} />
        </button>
        <button
          type="button"
          onclick={onOpenMetadata}
          class="inline-flex h-7 w-7 items-center justify-center rounded-md text-ink-muted hover:bg-subtle hover:text-ink"
          title={$t.metadata}
          aria-label={$t.metadata}
        >
          <Info size={14} strokeWidth={1.8} />
        </button>
      </div>

      <div class="flex flex-col items-center gap-1">
        <input
          type="text"
          inputmode="numeric"
          bind:value={pageInput}
          onblur={commitPageInput}
          onkeydown={(e) => {
            if (e.key === 'Enter') {
              e.preventDefault();
              commitPageInput();
              (e.currentTarget as HTMLInputElement).blur();
            }
          }}
          class="tabular-nums h-6 w-7 rounded border border-line bg-canvas text-center text-[11px] font-medium text-ink focus:border-accent focus:outline-none"
          aria-label={$t.pageInputLabel}
        />
        <span class="tabular-nums text-[10px] text-ink-muted">{activeTab.pageCount}</span>

        <button
          type="button"
          disabled={activeTab.currentPage <= 1}
          onclick={() => onJumpPage(activeTab.currentPage - 1)}
          class="inline-flex h-6 w-7 items-center justify-center rounded text-ink-muted hover:bg-subtle hover:text-ink disabled:opacity-30"
          aria-label={$t.searchPrev}
        >
          <ChevronUp size={13} />
        </button>
        <button
          type="button"
          disabled={activeTab.currentPage >= activeTab.pageCount}
          onclick={() => onJumpPage(activeTab.currentPage + 1)}
          class="inline-flex h-6 w-7 items-center justify-center rounded text-ink-muted hover:bg-subtle hover:text-ink disabled:opacity-30"
          aria-label={$t.searchNext}
        >
          <ChevronDown size={13} />
        </button>

        <div class="my-0.5 h-px w-5 bg-line"></div>

        <button
          type="button"
          onclick={onRotateCurrent}
          class="inline-flex h-7 w-7 items-center justify-center rounded-md text-ink-muted hover:bg-subtle hover:text-ink"
          title={$t.rotatePage}
          aria-label={$t.rotatePage}
        >
          <RotateCw size={13} strokeWidth={1.8} />
        </button>
        <button
          type="button"
          onclick={onFitWidth}
          class="inline-flex h-7 w-7 items-center justify-center rounded-md text-ink-muted hover:bg-subtle hover:text-ink"
          title={$t.fitWidth}
          aria-label={$t.fitWidth}
        >
          <Maximize2 size={13} strokeWidth={1.8} />
        </button>
        <span class="tabular-nums text-[10px] font-medium text-ink-muted">
          {Math.round(activeTab.zoom * 100)}%
        </span>
        <button
          type="button"
          onclick={() => onZoomChange(Number(Math.min(3, activeTab.zoom + 0.15).toFixed(2)))}
          class="inline-flex h-7 w-7 items-center justify-center rounded-md text-ink-muted hover:bg-subtle hover:text-ink"
          title={$t.zoomIn}
          aria-label={$t.zoomIn}
        >
          <ZoomIn size={13} strokeWidth={1.8} />
        </button>
        <button
          type="button"
          onclick={() => onZoomChange(Number(Math.max(0.4, activeTab.zoom - 0.15).toFixed(2)))}
          class="inline-flex h-7 w-7 items-center justify-center rounded-md text-ink-muted hover:bg-subtle hover:text-ink"
          title={$t.zoomOut}
          aria-label={$t.zoomOut}
        >
          <ZoomOut size={13} strokeWidth={1.8} />
        </button>
      </div>
    </div>

    <!-- Inline Ctrl+F search bar -->
    {#if searchOpen}
      <div
        class="absolute right-16 top-10 z-30 flex items-center gap-1.5 rounded-lg border border-line bg-surface px-2.5 py-1.5 shadow-popover"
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
    <div
      bind:this={scrollEl}
      onscroll={scheduleRecomputeVisible}
      class="min-h-0 flex-1 overflow-auto px-16 py-6"
    >
      <div
        class={bookView
          ? 'mx-auto grid w-max min-w-full items-start justify-center gap-6'
          : 'mx-auto flex w-max min-w-full flex-col items-center gap-6'}
        style={bookView ? 'grid-template-columns: repeat(2, max-content);' : undefined}
      >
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
            style={`width: ${est.width}px; height: ${est.height}px;`}
          >
            <canvas
              use:registerCanvas={pageNum}
              class={`block h-full w-full bg-white ${filterClass}`}
            ></canvas>

            <!-- Selectable PDF.js TextLayer (active in cursor mode) -->
            <div
              use:registerTextLayer={pageNum}
              class="pdfcake-text-layer"
              class:pointer-events-auto={activeTool === 'cursor'}
              class:pointer-events-none={activeTool !== 'cursor'}
            ></div>

            <!-- Annotation overlay -->
            <div
              class="absolute inset-0 z-10 select-none"
              class:pointer-events-none={activeTool === 'cursor'}
              class:cursor-crosshair={activeTool === 'highlight' || activeTool === 'draw' || activeTool === 'redact' || activeTool === 'signature'}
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
                {:else if ann.type === 'signature' && ann.imageDataUrl}
                  <img
                    src={ann.imageDataUrl}
                    alt="Signature"
                    draggable="false"
                    class="pointer-events-none absolute object-contain"
                    style={`left: ${ann.x * 100}%; top: ${ann.y * 100}%; width: ${(ann.width ?? 0.22) * 100}%; height: ${(ann.height ?? 0.08) * 100}%;`}
                  />
                {:else if ann.type === 'redact'}
                  <div
                    class="pointer-events-none absolute border border-red-500 bg-black/85"
                    style={`left: ${ann.x * 100}%; top: ${ann.y * 100}%; width: ${(ann.width ?? 0.2) * 100}%; height: ${(ann.height ?? 0.03) * 100}%;`}
                  ></div>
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

              <!-- Highlight / Redact preview while dragging -->
              {#if highlightDraft && highlightDraft.page === pageNum}
                {@const lx = Math.min(highlightDraft.startX, highlightDraft.currX)}
                {@const ty = Math.min(highlightDraft.startY, highlightDraft.currY)}
                {@const lw = Math.abs(highlightDraft.currX - highlightDraft.startX)}
                {@const lh = Math.max(0.022, Math.abs(highlightDraft.currY - highlightDraft.startY))}
                <div
                  class={[
                    'pointer-events-none absolute rounded-[2px] border',
                    activeTool === 'redact'
                      ? 'border-red-500 bg-black/65'
                      : 'border-amber-500/70 bg-amber-300/35',
                  ].join(' ')}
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
