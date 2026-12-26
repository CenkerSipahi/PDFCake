<script lang="ts">
  import { onDestroy } from 'svelte';
  import {
    AlignJustify,
    BookOpen,
    Check,
    ChevronDown,
    ChevronUp,
    Clock,
    Crop,
    Eraser,
    FolderOpen,
    Highlighter,
    ImagePlus,
    Maximize2,
    MousePointer2,
    Move,
    PenTool,
    Pencil,
    PanelLeft,
    Presentation,
    RotateCw,
    Search,
    ShieldOff,
    StickyNote,
    TextSelect,
    Trash2,
    Type,
    Undo2,
    Upload,
    X,
    ZoomIn,
    ZoomOut,
  } from 'lucide-svelte';
  import { t } from '../i18n';
  import { isTauri, openExternalUrl } from '../pdf/bridge';
  import { ByteBudgetLruCache, releaseCanvasMemory } from '../pdf/lruCache';
  import {
    getPageDimensions,
    highlightSearchInTextLayer,
    renderPageTextLayer,
    renderPageToCanvas,
    searchPdfText,
    type LoadedPdfDocument,
  } from '../pdf/viewerEngine';
  import type {
    AnnotationItem,
    AnnotationTool,
    HighlightMode,
    NormalizedPoint,
    PdfTab,
    ReadingFilter,
    RecentFileEntry,
    SearchMatch,
  } from '../types';

  export interface InteractiveWatermarkDraft {
    kind: 'text' | 'image';
    text: string;
    color: string;
    fontSize: number;
    rotation: number;
    opacity: number;
    imageDataUrl?: string;
    imageMime?: string;
    x: number; // 0..1 center
    y: number; // 0..1 center
    scale: number; // 0.3..3.0 multiplier
    applyAllPages: boolean;
  }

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
    bookView: boolean;
    gapless?: boolean;
    presentationMode?: boolean;
    presentationShortcut?: string;
    sidebarOpen?: boolean;
    sidebarShortcut?: string;
    onToggleSidebar?: () => void;
    onEnterPresentation?: () => void;
    editFontSize?: number;
    editBold?: boolean;
    editColor?: string;
    watermarkDraft?: InteractiveWatermarkDraft | null;
    onWatermarkDraftChange?: (draft: InteractiveWatermarkDraft | null) => void;
    onCommitWatermark?: (draft: InteractiveWatermarkDraft) => void;
    onToggleBookView: () => void;
    onToggleGapless?: () => void;
    onToolChange: (tool: AnnotationTool) => void;
    onCloseSearch: () => void;
    onCurrentPageChange: (page: number) => void;
    onJumpPage: (page: number) => void;
    onZoomChange: (zoom: number) => void;
    onFitWidth: () => void;
    onRotateCurrent: () => void;
    onOpenFiles: () => void;
    onOpenRecent: (entry: RecentFileEntry) => void;
    onClearRecents: () => void;
    onRestoreSession: () => void;
    onOpenSignature: () => void;
    onApplyRedactions: () => void;
    onAddAnnotation: (item: AnnotationItem) => void;
    onUpdateAnnotation?: (id: string, patch: Partial<AnnotationItem>) => void;
    onDeleteAnnotation?: (id: string) => void;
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
    bookView,
    gapless = false,
    presentationMode = false,
    presentationShortcut = 'F12',
    sidebarOpen = true,
    sidebarShortcut = 'Ctrl+B',
    onToggleSidebar,
    onEnterPresentation,
    editFontSize = 14,
    editBold = false,
    editColor = '#BA1200',
    watermarkDraft = null,
    onWatermarkDraftChange,
    onCommitWatermark,
    onToggleBookView,
    onToggleGapless,
    onToolChange,
    onCloseSearch,
    onCurrentPageChange,
    onJumpPage,
    onZoomChange,
    onFitWidth,
    onRotateCurrent,
    onOpenFiles,
    onOpenRecent,
    onClearRecents,
    onRestoreSession,
    onOpenSignature,
    onApplyRedactions,
    onAddAnnotation,
    onUpdateAnnotation,
    onDeleteAnnotation,
    onUndoAnnotation,
    onClearPageAnnotations,
    onDropFiles,
  }: Props = $props();

  let scrollEl = $state<HTMLDivElement | null>(null);
  let dragOverViewport = $state(false);
  let showAllRecents = $state(false);
  let pageInput = $state('1');
  let zoomInput = $state('100');

  const cappedRecents = $derived(recentFiles.slice(0, 12));
  const visibleRecents = $derived(showAllRecents ? cappedRecents : cappedRecents.slice(0, 6));

  $effect(() => {
    if (showingHome && cappedRecents.length <= 6) {
      showAllRecents = false;
    }
  });

  // 3-Mode Highlight & Freehand Pen tool settings + popup visibility
  const HL_COLORS = ['#F5C451', '#6EE7B7', '#7DD3FC', '#F9A8D4', '#FCA5A5'];
  const PEN_COLORS = ['#BA1200', '#1F242D', '#2563EB', '#15803D', '#7C3AED'];
  let hlColor = $state('#F5C451');
  let hlThickness = $state(14);
  let hlMode = $state<HighlightMode>('crop');
  let hlPopupOpen = $state(false);
  let penColor = $state('#BA1200');
  let penThickness = $state(3);
  let penPopupOpen = $state(false);

  $effect(() => {
    if (activeTab) {
      pageInput = String(activeTab.currentPage);
      zoomInput = String(Math.round(activeTab.zoom * 100));
    }
  });

  $effect(() => {
    if (activeTool !== 'highlight') hlPopupOpen = false;
    if (activeTool !== 'draw') penPopupOpen = false;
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

  function commitZoomInput() {
    if (!activeTab) return;
    const parsed = parseInt(zoomInput.replace(/[^0-9]/g, ''), 10);
    if (Number.isFinite(parsed) && parsed >= 15 && parsed <= 300) {
      onZoomChange(Number((parsed / 100).toFixed(2)));
    } else {
      zoomInput = String(Math.round(activeTab.zoom * 100));
    }
  }

  // Non-passive Ctrl + Mouse Wheel zoom listener
  $effect(() => {
    const el = scrollEl;
    if (!el) return;
    const handler = (event: WheelEvent) => {
      if (!(event.ctrlKey || event.metaKey) || !activeTab) return;
      if (event.deltaY === 0) return;
      event.preventDefault();
      const step = event.deltaY < 0 ? 0.12 : -0.12;
      const next = Number(Math.min(3, Math.max(0.15, activeTab.zoom + step)).toFixed(2));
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

  // Strict 1-pixel visibility virtualization with 300ms eviction debounce to eliminate flicker
  let visiblePages = $state<number[]>([1]);
  let defaultPageSize = $state<{ width: number; height: number }>({ width: 595, height: 842 });
  let pageSizeMap = $state<Record<number, { width: number; height: number }>>({});
  const pageElements = new Map<number, HTMLDivElement>();
  const canvasElements = new Map<number, HTMLCanvasElement>();
  const textLayerElements = new Map<number, HTMLDivElement>();

  // 96 MB LRU cache for rendered main viewport canvases (prevents flicker during rapid scroll)
  const PAGE_CACHE_BUDGET = 96 * 1024 * 1024;
  const pageCache = new ByteBudgetLruCache<HTMLCanvasElement>(
    PAGE_CACHE_BUDGET,
    (key, canvas) => {
      const match = /:p:(\d+)$/.exec(key);
      if (match && lastTargetSet.has(Number(match[1])) && key.startsWith(`${activeTabId}:`)) {
        return; // Never blank an actively visible or ±1 buffered page canvas
      }
      releaseCanvasMemory(canvas);
      renderedSignature.delete(key);
    },
  );
  const renderedSignature = new Map<string, string>();
  const textRenderedSignature = new Map<string, string>();
  const renderGeneration = new Map<number, number>();
  const activeRenderTasks = new Map<number, { cancel: () => void }>();
  const evictionTimers = new Map<number, ReturnType<typeof setTimeout>>();
  const tabScrollPositions = new Map<string, { scrollTop: number; scrollLeft: number }>();
  let scrollRestoreLock = false;
  let scrollLockGen = 0;
  let jumpLockUntil = 0;
  let jumpLockPage: number | null = null;
  let zoomAnchorTimer: ReturnType<typeof setTimeout> | null = null;
  let lastMountedScrollEl: HTMLDivElement | null = null;
  let scrollRafId = 0;
  let lastDocRef: LoadedPdfDocument | null = null;
  let lastTabKey = '';
  let lastTargetSet = new Set<number>();
  const activeTabId = $derived(activeTab?.id ?? '');

  // Annotation drafting & dragging state
  let highlightDraft = $state<{
    page: number;
    startX: number;
    startY: number;
    currX: number;
    currY: number;
  } | null>(null);
  let drawDraft = $state<{
    page: number;
    points: NormalizedPoint[];
    color: string;
    strokeWidth: number;
    isHighlighter: boolean;
  } | null>(null);
  let inlineDraft = $state<{
    page: number;
    type: 'note' | 'text' | 'edit-text';
    x: number;
    y: number;
    width?: number;
    height?: number;
    fontSize?: number;
    value: string;
  } | null>(null);
  let draggingAnn = $state<{
    id: string;
    pageEl: HTMLElement;
    startClientX: number;
    startClientY: number;
    origX: number;
    origY: number;
  } | null>(null);

  // Interactive watermark drag/resize state
  let draggingWatermark = $state<{
    mode: 'move' | 'resize';
    pageEl: HTMLElement;
    startX: number;
    startY: number;
    origX: number;
    origY: number;
    origScale: number;
  } | null>(null);
  let wmFileInput = $state<HTMLInputElement | null>(null);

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
    if (!scrollEl || !activeTab || scrollRestoreLock) return;
    tabScrollPositions.set(activeTab.id, {
      scrollTop: scrollEl.scrollTop,
      scrollLeft: scrollEl.scrollLeft,
    });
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
      const now = performance.now();
      const locked = now < jumpLockUntil && jumpLockPage !== null;
      if (locked && bestPage === jumpLockPage) {
        jumpLockUntil = 0;
        jumpLockPage = null;
      } else if (!locked && bestPage !== null && bestPage !== activeTab.currentPage) {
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

  function clearEvictionTimers() {
    for (const timer of evictionTimers.values()) {
      clearTimeout(timer);
    }
    evictionTimers.clear();
  }

  function restoreTabScroll(tabId: string, targetPage: number) {
    const gen = ++scrollLockGen;
    scrollRestoreLock = true;
    requestAnimationFrame(() => {
      requestAnimationFrame(() => {
        if (gen !== scrollLockGen) return;
        if (scrollEl && tabId === activeTabId) {
          const saved = tabScrollPositions.get(tabId);
          if (saved) {
            scrollEl.scrollTo({ top: saved.scrollTop, left: saved.scrollLeft, behavior: 'auto' });
          } else if (targetPage > 1) {
            scrollToPage(targetPage, true);
          } else {
            scrollEl.scrollTo({ top: 0, left: 0, behavior: 'auto' });
          }
        }
        scrollRestoreLock = false;
        recomputeVisiblePages();
      });
    });
  }

  // Restore scroll position when returning from Home Screen to the same tab
  $effect(() => {
    const el = scrollEl;
    if (!el || el === lastMountedScrollEl) {
      lastMountedScrollEl = el;
      return;
    }
    lastMountedScrollEl = el;
    if (activeTabId && activeTab) {
      const targetPage = Math.min(Math.max(1, activeTab.currentPage), activeTab.pageCount);
      restoreTabScroll(activeTabId, targetPage);
    }
  });

  // Reset caches ONLY when the actual document or tab ID changes (never on scroll/annotation updates!)
  $effect(() => {
    const doc = pdfDoc;
    const tabId = activeTabId;
    if (doc === lastDocRef && tabId === lastTabKey) return;
    lastDocRef = doc;
    lastTabKey = tabId;

    clearEvictionTimers();
    pageCache.clear();
    renderedSignature.clear();
    textRenderedSignature.clear();
    pageSizeMap = {};
    for (const task of activeRenderTasks.values()) {
      try { task.cancel(); } catch { /* ignore */ }
    }
    activeRenderTasks.clear();
    for (const el of textLayerElements.values()) {
      el.innerHTML = '';
    }
    const targetPage = Math.min(Math.max(1, activeTab?.currentPage ?? 1), Math.max(1, activeTab?.pageCount ?? 1));
    visiblePages = [targetPage];
    searchMatches = [];
    searchIndex = 0;
    inlineDraft = null;
    highlightDraft = null;
    drawDraft = null;

    if (doc && tabId) {
      scrollRestoreLock = true;
      void getPageDimensions(doc, 1)
        .then((dims) => {
          if (doc !== pdfDoc || tabId !== activeTabId) return;
          defaultPageSize = dims;
          restoreTabScroll(tabId, targetPage);
        })
        .catch(() => {
          if (doc !== pdfDoc || tabId !== activeTabId) return;
          scrollRestoreLock = false;
          scheduleRecomputeVisible();
        });
    } else {
      scrollRestoreLock = false;
    }
  });

  onDestroy(() => {
    if (scrollRafId) {
      cancelAnimationFrame(scrollRafId);
      scrollRafId = 0;
    }
    if (zoomAnchorTimer) {
      clearTimeout(zoomAnchorTimer);
      zoomAnchorTimer = null;
    }
    clearEvictionTimers();
    for (const task of activeRenderTasks.values()) {
      try { task.cancel(); } catch { /* ignore */ }
    }
    activeRenderTasks.clear();
    pageCache.clear();
    renderedSignature.clear();
    textRenderedSignature.clear();
  });

  // Recompute visible pages whenever zoom, gapless, or book view changes
  $effect(() => {
    void activeTab?.zoom;
    void bookView;
    void gapless;
    void activeTab?.pageCount;
    scheduleRecomputeVisible();
  });

  // Render visible pages + ±1 adjacent pre-render buffer & debounce off-screen eviction by 600ms
  $effect(() => {
    const doc = pdfDoc;
    const tab = activeTab;
    if (!doc || !tab) return;

    const zoom = tab.zoom;
    const rotations = tab.rotationByPage;
    const targetSet = new Set<number>();
    const clampedVisible = visiblePages.filter((p) => p >= 1 && p <= tab.pageCount);
    for (const p of clampedVisible) {
      targetSet.add(p);
    }
    if (clampedVisible.length > 0) {
      const minP = Math.min(...clampedVisible);
      const maxP = Math.max(...clampedVisible);
      if (minP - 1 >= 1) targetSet.add(minP - 1);
      if (maxP + 1 <= tab.pageCount) targetSet.add(maxP + 1);
    }
    lastTargetSet = targetSet;

    // Cancel pending eviction for any page back in view or buffer
    for (const pageNum of targetSet) {
      const pending = evictionTimers.get(pageNum);
      if (pending) {
        clearTimeout(pending);
        evictionTimers.delete(pageNum);
      }
    }

    // Schedule 600ms debounced eviction for off-screen pages outside the buffer
    for (const [pageNum, canvas] of canvasElements.entries()) {
      if (!targetSet.has(pageNum) && !evictionTimers.has(pageNum)) {
        const timer = setTimeout(() => {
          evictionTimers.delete(pageNum);
          if (lastTargetSet.has(pageNum)) return;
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
        }, 600);
        evictionTimers.set(pageNum, timer);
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
            if (searchQuery.trim()) {
              const activeMatch = searchMatches[searchIndex];
              highlightSearchInTextLayer(
                textEl,
                searchQuery,
                activeMatch && activeMatch.page === pageNum ? activeMatch.indexInPage : -1,
              );
            }
          })
          .catch(() => {
            // Ignore cancelled or text-less page text layer errors
          });
      }
    }
  });

  export function scrollToPage(pageNum: number, instant = false): void {
    const distant = Math.abs(pageNum - (activeTab?.currentPage ?? pageNum)) > 2;
    const useInstant = instant || distant;
    jumpLockPage = pageNum;
    jumpLockUntil = performance.now() + (useInstant ? 180 : 450);
    const el = pageElements.get(pageNum);
    if (el && scrollEl) {
      const targetTop = Math.max(
        0,
        scrollEl.scrollTop + (el.getBoundingClientRect().top - scrollEl.getBoundingClientRect().top) - 16,
      );
      const targetLeft = Math.max(0, (scrollEl.scrollWidth - scrollEl.clientWidth) / 2);
      scrollEl.scrollTo({ top: targetTop, left: targetLeft, behavior: useInstant ? 'auto' : 'smooth' });
    }
    if (!visiblePages.includes(pageNum)) {
      visiblePages = [...visiblePages, pageNum].sort((a, b) => a - b);
    }
    scheduleRecomputeVisible();
  }

  export function scrollByDelta(deltaY: number): void {
    scrollEl?.scrollBy({ top: deltaY, behavior: 'auto' });
  }

  export function getContainerSize(): { width: number; height: number } {
    if (scrollEl) {
      return {
        width: Math.max(320, scrollEl.clientWidth - (presentationMode ? 32 : 48)),
        height: Math.max(260, scrollEl.clientHeight - (presentationMode ? 94 : 40)),
      };
    }
    return {
      width: Math.max(480, window.innerWidth - (presentationMode ? 32 : 360)),
      height: Math.max(360, window.innerHeight - (presentationMode ? 94 : 140)),
    };
  }

  export function getContainerWidth(): number {
    return getContainerSize().width;
  }

  export function saveScrollPosition(tabId?: string): void {
    const id = tabId ?? activeTabId;
    if (scrollEl && id) {
      tabScrollPositions.set(id, {
        scrollTop: scrollEl.scrollTop,
        scrollLeft: scrollEl.scrollLeft,
      });
    }
  }

  export function resetScrollOrigin(): void {
    scrollEl?.scrollTo({ top: 0, left: 0, behavior: 'auto' });
    if (activeTabId) {
      tabScrollPositions.set(activeTabId, { scrollTop: 0, scrollLeft: 0 });
    }
  }

  export function anchorToPageAfterZoom(targetPage: number): void {
    const gen = ++scrollLockGen;
    const capturedTabId = activeTabId;
    if (zoomAnchorTimer) {
      clearTimeout(zoomAnchorTimer);
      zoomAnchorTimer = null;
    }
    jumpLockUntil = 0;
    jumpLockPage = null;
    if (!scrollEl) {
      scrollRestoreLock = false;
      return;
    }
    scrollRestoreLock = true;
    requestAnimationFrame(() => {
      requestAnimationFrame(() => {
        if (gen !== scrollLockGen) return;
        if (!scrollEl || activeTabId !== capturedTabId) {
          scrollRestoreLock = false;
          return;
        }
        scrollToPage(targetPage, true);
        if (zoomAnchorTimer) clearTimeout(zoomAnchorTimer);
        zoomAnchorTimer = setTimeout(() => {
          zoomAnchorTimer = null;
          if (gen !== scrollLockGen) return;
          scrollRestoreLock = false;
          recomputeVisiblePages();
        }, 60);
      });
    });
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

  function applySearchHighlights() {
    const activeMatch = searchMatches[searchIndex];
    for (const [pageNum, textEl] of textLayerElements.entries()) {
      highlightSearchInTextLayer(
        textEl,
        searchQuery,
        activeMatch && activeMatch.page === pageNum ? activeMatch.indexInPage : -1,
      );
    }
  }

  $effect(() => {
    void searchQuery;
    void searchIndex;
    void searchMatches;
    applySearchHighlights();
  });

  function jumpToSearchMatch(index: number) {
    if (index < 0 || index >= searchMatches.length) return;
    searchIndex = index;
    const match = searchMatches[index];
    scrollToPage(match.page);
    onCurrentPageChange(match.page);
    setTimeout(() => applySearchHighlights(), 80);
  }

  function stepSearch(delta: -1 | 1) {
    if (searchMatches.length === 0) return;
    jumpToSearchMatch((searchIndex + delta + searchMatches.length) % searchMatches.length);
  }

  function getNormCoords(event: PointerEvent, el: HTMLElement): NormalizedPoint {
    const rect = el.getBoundingClientRect();
    const x = Math.min(1, Math.max(0, (event.clientX - rect.left) / Math.max(1, rect.width)));
    const y = Math.min(1, Math.max(0, (event.clientY - rect.top) / Math.max(1, rect.height)));
    return { x, y };
  }

  // Text-selection highlighting OR embedded PDF text click-to-edit
  function handleTextLayerMouseUp(pageNum: number, event: MouseEvent) {
    if (activeTool === 'edit-text') {
      const target = event.target as HTMLElement | null;
      if (target && target.tagName === 'SPAN' && (target.textContent ?? '').trim().length > 0) {
        const pageEl = pageElements.get(pageNum);
        if (!pageEl) return;
        const pr = pageEl.getBoundingClientRect();
        const sr = target.getBoundingClientRect();
        const fontSizePx = parseFloat(window.getComputedStyle(target).fontSize || '12') / (activeTab?.zoom ?? 1);
        inlineDraft = {
          page: pageNum,
          type: 'edit-text',
          x: Math.max(0, (sr.left - pr.left) / Math.max(1, pr.width)),
          y: Math.max(0, (sr.top - pr.top) / Math.max(1, pr.height)),
          width: Math.min(0.95, Math.max(0.06, sr.width / Math.max(1, pr.width))),
          height: Math.min(0.2, Math.max(0.018, sr.height / Math.max(1, pr.height))),
          fontSize: Math.max(8, Math.min(36, Math.round(fontSizePx))),
          value: target.textContent ?? '',
        };
      }
      return;
    }
    if (activeTool !== 'highlight' || hlMode !== 'text') return;
    const sel = window.getSelection();
    if (!sel || sel.isCollapsed || !sel.rangeCount) return;
    const pageEl = pageElements.get(pageNum);
    if (!pageEl) return;
    const pageRect = pageEl.getBoundingClientRect();
    const rects = Array.from(sel.getRangeAt(0).getClientRects()).filter(
      (r) => r.width > 2 && r.height > 2,
    );
    for (const r of rects) {
      const x = Math.min(1, Math.max(0, (r.left - pageRect.left) / Math.max(1, pageRect.width)));
      const y = Math.min(1, Math.max(0, (r.top - pageRect.top) / Math.max(1, pageRect.height)));
      const width = Math.min(1 - x, r.width / Math.max(1, pageRect.width));
      const height = Math.min(1 - y, Math.max(0.014, r.height / Math.max(1, pageRect.height)));
      if (width > 0.005) {
        onAddAnnotation({
          id: `ann-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
          page: pageNum,
          type: 'highlight',
          color: hlColor,
          x,
          y,
          width,
          height,
          locked: true,
          createdAt: Date.now(),
        });
      }
    }
    sel.removeAllRanges();
  }

  function handleOverlayPointerDown(pageNum: number, event: PointerEvent) {
    if (activeTool === 'cursor') return;
    if (activeTool === 'highlight' && hlMode === 'text') return;
    const el = event.currentTarget as HTMLElement;
    const pt = getNormCoords(event, el);

    if (activeTool === 'highlight') {
      if (hlMode === 'pen') {
        el.setPointerCapture(event.pointerId);
        drawDraft = {
          page: pageNum,
          points: [pt],
          color: hlColor,
          strokeWidth: hlThickness,
          isHighlighter: true,
        };
      } else {
        // crop highlight
        el.setPointerCapture(event.pointerId);
        highlightDraft = {
          page: pageNum,
          startX: pt.x,
          startY: pt.y,
          currX: pt.x,
          currY: pt.y,
        };
      }
    } else if (activeTool === 'redact') {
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
      drawDraft = {
        page: pageNum,
        points: [pt],
        color: penColor,
        strokeWidth: penThickness,
        isHighlighter: false,
      };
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
        drawDraft = { ...drawDraft, points: [...drawDraft.points, pt] };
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
          color: isRedact ? '#000000' : hlColor,
          x,
          y,
          width,
          height,
          createdAt: Date.now(),
        });
      }
    } else if (drawDraft && drawDraft.page === pageNum) {
      const { points, color, strokeWidth, isHighlighter } = drawDraft;
      drawDraft = null;
      if (points.length >= 2) {
        onAddAnnotation({
          id: `ann-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
          page: pageNum,
          type: 'draw',
          color,
          strokeWidth: isHighlighter ? strokeWidth * 2.2 : strokeWidth,
          x: points[0].x,
          y: points[0].y,
          points,
          createdAt: Date.now(),
        });
      }
    }
  }

  // Draggable existing annotations in cursor mode (locked text highlights stay fixed!)
  function startDragAnnotation(ann: AnnotationItem, event: PointerEvent) {
    if (activeTool === 'erase' && onDeleteAnnotation) {
      if (event.button !== 0) return;
      event.stopPropagation();
      event.preventDefault();
      onDeleteAnnotation(ann.id);
      return;
    }
    if (activeTool !== 'cursor' || !onUpdateAnnotation || ann.locked) return;
    const pageEl = pageElements.get(ann.page);
    if (!pageEl) return;
    event.stopPropagation();
    event.preventDefault();
    draggingAnn = {
      id: ann.id,
      pageEl,
      startClientX: event.clientX,
      startClientY: event.clientY,
      origX: ann.x,
      origY: ann.y,
    };
  }

  // Interactive watermark move/resize
  function startDragWatermark(mode: 'move' | 'resize', pageNum: number, event: PointerEvent) {
    if (!watermarkDraft || !onWatermarkDraftChange) return;
    const pageEl = pageElements.get(pageNum);
    if (!pageEl) return;
    event.stopPropagation();
    event.preventDefault();
    draggingWatermark = {
      mode,
      pageEl,
      startX: event.clientX,
      startY: event.clientY,
      origX: watermarkDraft.x,
      origY: watermarkDraft.y,
      origScale: watermarkDraft.scale,
    };
  }

  function handleWindowPointerMove(event: PointerEvent) {
    if (draggingAnn && onUpdateAnnotation) {
      const r = draggingAnn.pageEl.getBoundingClientRect();
      const dx = (event.clientX - draggingAnn.startClientX) / Math.max(1, r.width);
      const dy = (event.clientY - draggingAnn.startClientY) / Math.max(1, r.height);
      const nx = Math.min(0.95, Math.max(0.01, draggingAnn.origX + dx));
      const ny = Math.min(0.95, Math.max(0.01, draggingAnn.origY + dy));
      onUpdateAnnotation(draggingAnn.id, { x: nx, y: ny });
    } else if (draggingWatermark && watermarkDraft && onWatermarkDraftChange) {
      const r = draggingWatermark.pageEl.getBoundingClientRect();
      const dx = (event.clientX - draggingWatermark.startX) / Math.max(1, r.width);
      const dy = (event.clientY - draggingWatermark.startY) / Math.max(1, r.height);
      if (draggingWatermark.mode === 'move') {
        onWatermarkDraftChange({
          ...watermarkDraft,
          x: Math.min(0.95, Math.max(0.05, draggingWatermark.origX + dx)),
          y: Math.min(0.95, Math.max(0.05, draggingWatermark.origY + dy)),
        });
      } else {
        const delta = (dx + dy) * 2.5;
        onWatermarkDraftChange({
          ...watermarkDraft,
          scale: Number(Math.min(3, Math.max(0.3, draggingWatermark.origScale + delta)).toFixed(2)),
        });
      }
    }
  }

  function handleWindowPointerUp() {
    draggingAnn = null;
    draggingWatermark = null;
  }

  function handleWatermarkImagePick(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    if (!file || !watermarkDraft || !onWatermarkDraftChange) return;
    const reader = new FileReader();
    reader.onload = () => {
      if (typeof reader.result === 'string' && watermarkDraft) {
        onWatermarkDraftChange({
          ...watermarkDraft,
          kind: 'image',
          imageDataUrl: reader.result,
          imageMime: file.type || 'image/png',
        });
      }
    };
    reader.readAsDataURL(file);
    input.value = '';
  }

  function commitInlineDraft() {
    if (!inlineDraft) return;
    const text = inlineDraft.value.trim();
    if (inlineDraft.type === 'edit-text' && inlineDraft.value !== undefined) {
      onAddAnnotation({
        id: `ann-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
        page: inlineDraft.page,
        type: 'edit-text',
        color: editColor === '#BA1200' ? '#1F242D' : editColor,
        bgColor: '#FFFFFF',
        fontSize: inlineDraft.fontSize ?? editFontSize,
        bold: editBold,
        x: inlineDraft.x,
        y: inlineDraft.y,
        width: inlineDraft.width ?? 0.2,
        height: inlineDraft.height ?? 0.025,
        text: inlineDraft.value,
        createdAt: Date.now(),
      });
      inlineDraft = null;
      return;
    }
    if (text) {
      onAddAnnotation({
        id: `ann-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
        page: inlineDraft.page,
        type: inlineDraft.type,
        color: inlineDraft.type === 'note' ? '#D99B26' : editColor,
        fontSize: inlineDraft.type === 'text' ? editFontSize : undefined,
        bold: inlineDraft.type === 'text' ? editBold : undefined,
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
    event.stopPropagation();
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
    { id: 'erase', label: $t.toolErase, icon: Eraser },
    { id: 'redact', label: $t.toolRedact, icon: ShieldOff },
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
    if (tool === 'edit-text') return $t.annotationHintEditText;
    if (tool === 'erase') return $t.annotationHintErase;
    if (tool === 'redact') return $t.annotationHintRedact;
    return '';
  }

  function pointsToSvg(points: NormalizedPoint[]): string {
    return points.map((p) => `${(p.x * 100).toFixed(2)},${(p.y * 100).toFixed(2)}`).join(' ');
  }

  function strokeWidthToSvg(px: number | undefined): string {
    const val = px ?? 2;
    return Math.max(0.25, val * 0.16).toFixed(2);
  }
</script>

<svelte:window onpointermove={handleWindowPointerMove} onpointerup={handleWindowPointerUp} />

<main
  class="relative flex min-w-0 flex-1 flex-col overflow-hidden bg-canvas"
  ondragover={handleDragOver}
  ondragleave={handleDragLeave}
  ondrop={handleDrop}
>
  {#if dragOverViewport}
    <div class="pointer-events-none fixed inset-0 z-40 flex items-center justify-center bg-canvas/85">
      <div class="rounded-[2px] border-2 border-dashed border-accent bg-surface px-8 py-6 text-sm font-medium text-ink shadow-popover">
        {$t.dropHere}
      </div>
    </div>
  {/if}

  {#if showingHome || !activeTab || !pdfDoc}
    <!-- Home / Recent Files Dashboard -->
    <div class="flex flex-1 flex-col items-center justify-between overflow-auto px-6 py-8">
      <div class="my-auto w-full max-w-[760px]">
        <!-- Centered stacked Logo Mark + Wordmark (matching GitHub README) -->
        <div class="text-center">
          <img
            src="/brand/logo-mark.svg"
            alt="PDFCake logo"
            class="mx-auto mb-2 h-[68px] w-[68px]"
            draggable="false"
          />
          <img
            src="/brand/wordmark.svg"
            alt="PDFCake"
            class="mx-auto mb-4 h-7 w-auto dark:hidden"
            draggable="false"
          />
          <img
            src="/brand/wordmark-dark.svg"
            alt="PDFCake"
            class="mx-auto mb-4 hidden h-7 w-auto dark:block"
            draggable="false"
          />
          <h1 class="text-xl font-semibold tracking-tight text-ink">
            {$t.welcomeTitle}
          </h1>
          <p class="mx-auto mt-1.5 max-w-[460px] text-xs leading-relaxed text-ink-muted">
            {$t.welcomeSubtitle}
          </p>

          <div class="mt-5 flex flex-wrap items-center justify-center gap-2">
            <button
              type="button"
              onclick={onOpenFiles}
              class="inline-flex h-9 items-center gap-2 rounded-[2px] bg-accent-solid px-5 text-xs font-medium text-accent-ink transition-colors hover:bg-accent-hover"
            >
              <FolderOpen size={14} strokeWidth={2} />
              {$t.openPdf}
            </button>
            {#if hasSessionToRestore && isTauri()}
              <button
                type="button"
                onclick={onRestoreSession}
                class="inline-flex h-9 items-center gap-2 rounded-[2px] border border-line bg-surface px-4 text-xs font-medium text-ink transition-colors hover:bg-subtle"
              >
                <Clock size={14} strokeWidth={1.75} />
                {$t.restoreSession}
              </button>
            {/if}
          </div>

          <!-- Clickable Drag & Drop Zone -->
          <button
            type="button"
            onclick={onOpenFiles}
            class={[
              'mx-auto mt-4 flex w-full max-w-[460px] flex-col items-center justify-center gap-2 rounded-[2px] border-2 border-dashed px-6 py-5 text-center transition-colors',
              dragOverViewport
                ? 'border-accent bg-accent-soft text-ink'
                : 'border-line bg-surface/60 text-ink-muted hover:border-accent hover:bg-subtle hover:text-ink',
            ].join(' ')}
          >
            <Upload size={18} strokeWidth={1.75} class="text-accent" />
            <span class="text-xs font-medium">{$t.homeDropzoneTitle}</span>
          </button>
          <p class="mt-2.5 text-[11px] text-ink-muted">{$t.localOnlyNote}</p>
        </div>

        <!-- Recent Files Thumbnail Grid -->
        <div class="mt-7 rounded-[2px] border border-line bg-surface p-4">
          <div class="mb-3 flex items-center justify-between">
            <h2 class="flex items-center gap-2 text-[11px] font-semibold uppercase tracking-wide text-ink-muted">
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
            <p class="py-5 text-center text-xs text-ink-muted">{$t.noRecentFiles}</p>
          {:else}
            <div class="grid grid-cols-1 gap-2.5 sm:grid-cols-3">
              {#each visibleRecents as entry (`${entry.filePath ?? entry.name}-${entry.lastOpenedAt}`)}
                <button
                  type="button"
                  onclick={() => onOpenRecent(entry)}
                  class="flex flex-col overflow-hidden rounded-[2px] border border-line bg-canvas text-left transition-colors hover:border-accent"
                >
                  <div class="flex h-28 w-full items-center justify-center overflow-hidden border-b border-line bg-white">
                    {#if entry.thumbnailDataUrl}
                      <img
                        src={entry.thumbnailDataUrl}
                        alt={entry.name}
                        class="h-full w-full object-contain"
                      />
                    {:else}
                      <span class="text-[11px] font-medium text-[#6B7280]">PDF · {entry.pageCount}</span>
                    {/if}
                  </div>
                  <div class="p-2">
                    <div class="truncate text-xs font-medium text-ink" title={entry.name}>{entry.name}</div>
                    <div class="mt-0.5 truncate text-[10px] text-ink-muted" title={entry.filePath ?? ''}>
                      {entry.filePath ?? $t.desktopOnlyNote}
                    </div>
                  </div>
                </button>
              {/each}
            </div>
            {#if cappedRecents.length > 6}
              <div class="mt-4 flex justify-center">
                <button
                  type="button"
                  onclick={() => (showAllRecents = !showAllRecents)}
                  class="inline-flex h-8 items-center justify-center rounded-[2px] border border-line bg-canvas px-4 text-xs font-medium text-ink transition-colors hover:border-accent hover:bg-subtle"
                >
                  {showAllRecents ? $t.showLessRecents : $t.showMoreRecents}
                </button>
              </div>
            {/if}
          {/if}
        </div>
      </div>

      <footer class="pt-5 text-center text-[11px] text-ink-muted">
        © 2026 <a href="https://github.com/CenkerSipahi/" onclick={(e) => { e.preventDefault(); void openExternalUrl('https://github.com/CenkerSipahi/'); }} class="underline hover:opacity-80">Cenker Sipahi</a> · PDFCake
      </footer>
    </div>
  {:else}
    <!-- Active tool hint or queued redactions banner (hidden in presentation mode) -->
    {#if !presentationMode}
      {#if queuedRedactions > 0}
      <div class="flex h-8 shrink-0 items-center justify-center gap-3 border-b border-accent/40 bg-accent-soft px-3 text-xs text-ink">
        <span class="font-medium">
          {queuedRedactions} {$t.applyRedactionsBanner}
        </span>
        <button
          type="button"
          onclick={onApplyRedactions}
          class="rounded-[2px] bg-accent-solid px-2.5 py-0.5 text-[11px] font-medium text-accent-ink hover:bg-accent-hover"
        >
          {$t.applyRedactionsNow}
        </button>
      </div>
    {:else if watermarkDraft}
      <!-- Interactive Watermark Toolbar -->
      <div class="flex h-10 shrink-0 items-center justify-between gap-2 overflow-x-auto border-b border-accent/40 bg-accent-soft px-3 text-xs">
        <div class="flex items-center gap-2">
          <Move size={13} class="shrink-0 text-accent" />
          <input
            type="file"
            accept="image/png,image/jpeg"
            bind:this={wmFileInput}
            onchange={handleWatermarkImagePick}
            class="hidden"
          />
          <button
            type="button"
            onclick={() => onWatermarkDraftChange?.({ ...watermarkDraft!, kind: 'text' })}
            class={['h-7 rounded-[2px] border px-2 text-[11px]', watermarkDraft.kind === 'text' ? 'border-accent bg-accent-solid text-accent-ink' : 'border-line bg-surface text-ink'].join(' ')}
          >
            Text
          </button>
          <button
            type="button"
            onclick={() => wmFileInput?.click()}
            class={['inline-flex h-7 items-center gap-1 rounded-[2px] border px-2 text-[11px]', watermarkDraft.kind === 'image' ? 'border-accent bg-accent-solid text-accent-ink' : 'border-line bg-surface text-ink'].join(' ')}
          >
            <ImagePlus size={12} /> Image
          </button>
          {#if watermarkDraft.kind === 'text'}
            <input
              type="text"
              value={watermarkDraft.text}
              oninput={(e) => onWatermarkDraftChange?.({ ...watermarkDraft!, text: (e.currentTarget as HTMLInputElement).value })}
              class="h-7 w-32 rounded-[2px] border border-line bg-surface px-2 text-[11px] text-ink"
            />
            <input
              type="color"
              value={watermarkDraft.color}
              oninput={(e) => onWatermarkDraftChange?.({ ...watermarkDraft!, color: (e.currentTarget as HTMLInputElement).value })}
              class="h-7 w-7 cursor-pointer rounded-[2px] border border-line bg-surface p-0.5"
            />
          {/if}
          <label class="flex items-center gap-1 text-[11px] text-ink-muted">
            <span>Rot</span>
            <input
              type="number"
              min="-180"
              max="180"
              value={watermarkDraft.rotation}
              oninput={(e) => onWatermarkDraftChange?.({ ...watermarkDraft!, rotation: Number((e.currentTarget as HTMLInputElement).value) || 0 })}
              class="h-7 w-12 rounded-[2px] border border-line bg-surface px-1 text-center text-ink"
            />
          </label>
          <label class="flex items-center gap-1 text-[11px] text-ink-muted">
            <span>Alpha</span>
            <input
              type="range"
              min="0.1"
              max="1"
              step="0.05"
              value={watermarkDraft.opacity}
              oninput={(e) => onWatermarkDraftChange?.({ ...watermarkDraft!, opacity: Number((e.currentTarget as HTMLInputElement).value) })}
              class="w-16 accent-accent"
            />
          </label>
          <label class="flex items-center gap-1 text-[11px] text-ink">
            <input
              type="checkbox"
              checked={watermarkDraft.applyAllPages}
              onchange={(e) => onWatermarkDraftChange?.({ ...watermarkDraft!, applyAllPages: (e.currentTarget as HTMLInputElement).checked })}
            />
            All pages
          </label>
        </div>
        <div class="flex shrink-0 items-center gap-1.5">
          <button
            type="button"
            onclick={() => onWatermarkDraftChange?.(null)}
            class="h-7 rounded-[2px] border border-line bg-surface px-2.5 text-[11px] text-ink hover:bg-subtle"
          >
            {$t.cancel}
          </button>
          <button
            type="button"
            onclick={() => onCommitWatermark?.(watermarkDraft!)}
            class="inline-flex h-7 items-center gap-1 rounded-[2px] bg-accent-solid px-3 text-[11px] font-medium text-accent-ink hover:bg-accent-hover"
          >
            <Check size={12} /> {$t.confirmBtn}
          </button>
        </div>
      </div>
      {:else if toolHint(activeTool)}
        <div class="flex h-7 shrink-0 items-center justify-center border-b border-line bg-surface/90 px-3 text-[11px] text-ink-muted">
          {toolHint(activeTool)}
        </div>
      {/if}
    {/if}

    <!-- DOCKED Flex Layout: Left Rail | Scrollable Page Canvas | Right Rail (NEVER overlaps PDF!) -->
    <div class="relative flex min-h-0 flex-1 overflow-hidden">
      <!-- Docked Left Quick-Tools Rail (floating top-left under Sidebar Toggle + <hr> in Presentation Mode) -->
      <div
        data-tour="left-rail"
        class={[
          'flex w-11 shrink-0 flex-col items-center gap-1 bg-surface py-2',
          presentationMode
            ? [
                'fixed top-3 z-40 rounded-[2px] border border-line bg-surface/95 shadow-popover backdrop-blur-sm transition-all',
                sidebarOpen ? 'left-[252px]' : 'left-3',
              ].join(' ')
            : 'relative z-20 border-r border-line',
        ].join(' ')}
        role="toolbar"
        aria-label="Annotation tools"
      >
        {#if presentationMode && onToggleSidebar}
          <button
            type="button"
            onclick={onToggleSidebar}
            class={[
              'inline-flex h-8 w-8 items-center justify-center rounded-[2px] border transition-colors',
              sidebarOpen
                ? 'border-accent bg-accent-soft text-accent hover:bg-accent-soft/80'
                : 'border-transparent text-ink hover:bg-subtle',
            ].join(' ')}
            title={`${$t.toggleSidebar} (${sidebarShortcut})`}
            aria-label={$t.toggleSidebar}
            aria-pressed={sidebarOpen}
          >
            <PanelLeft size={15} strokeWidth={1.8} />
          </button>
          <hr class="my-0.5 w-6 border-0 border-t border-line" />
        {/if}

        {#each tools as tool (tool.id)}
          {@const Icon = tool.icon}
          {@const selected = activeTool === tool.id}
          <div class="relative">
            <button
              type="button"
              data-tour={tool.id === 'highlight' ? 'highlight-tool-btn' : undefined}
              onclick={() => {
                if (tool.id === 'signature' && !activeSignatureUrl) {
                  onOpenSignature();
                  return;
                }
                if (tool.id === 'highlight') {
                  hlPopupOpen = activeTool === 'highlight' ? !hlPopupOpen : true;
                  penPopupOpen = false;
                } else if (tool.id === 'draw') {
                  penPopupOpen = activeTool === 'draw' ? !penPopupOpen : true;
                  hlPopupOpen = false;
                } else {
                  hlPopupOpen = false;
                  penPopupOpen = false;
                }
                onToolChange(tool.id);
                inlineDraft = null;
              }}
              class={[
                'inline-flex h-8 w-8 items-center justify-center rounded-[2px] transition-colors',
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

            <!-- 3-Mode Highlight Popup (3 labeled modes + colors + thickness) -->
            {#if tool.id === 'highlight' && hlPopupOpen}
              <div
                class="absolute left-10 top-0 z-40 w-56 rounded-[2px] border border-line bg-surface p-3 shadow-popover"
                role="dialog"
                aria-label={$t.toolHighlight}
              >
                <div class="mb-2 flex items-center justify-between">
                  <span class="text-[11px] font-semibold text-ink">{$t.colorLabel}</span>
                  <button type="button" onclick={() => (hlPopupOpen = false)} class="text-ink-muted hover:text-ink">
                    <X size={12} />
                  </button>
                </div>
                <div class="flex items-center gap-2">
                  {#each HL_COLORS as c}
                    <button
                      type="button"
                      onclick={() => (hlColor = c)}
                      class="h-6 w-6 rounded-full border-2 transition-transform hover:scale-110"
                      class:border-ink={hlColor === c}
                      class:border-transparent={hlColor !== c}
                      style={`background: ${c};`}
                      aria-label={c}
                    ></button>
                  {/each}
                </div>
                <div class="mt-3">
                  <div class="mb-1 flex justify-between text-[11px] text-ink-muted">
                    <span>{$t.thicknessLabel}</span>
                    <span class="tabular-nums">{hlThickness}px</span>
                  </div>
                  <input
                    type="range"
                    min="4"
                    max="32"
                    bind:value={hlThickness}
                    class="w-full accent-accent"
                  />
                </div>
                <div class="mt-3 flex flex-col gap-1 border-t border-line pt-2.5">
                  <button
                    type="button"
                    onclick={() => (hlMode = 'text')}
                    class={['flex items-center gap-2 rounded-[2px] border px-2 py-1.5 text-left text-xs', hlMode === 'text' ? 'border-accent bg-accent-soft font-medium text-ink' : 'border-transparent text-ink hover:bg-subtle'].join(' ')}
                  >
                    <TextSelect size={14} /> <span>{$t.hlModeText}</span>
                  </button>
                  <button
                    type="button"
                    onclick={() => (hlMode = 'crop')}
                    class={['flex items-center gap-2 rounded-[2px] border px-2 py-1.5 text-left text-xs', hlMode === 'crop' ? 'border-accent bg-accent-soft font-medium text-ink' : 'border-transparent text-ink hover:bg-subtle'].join(' ')}
                  >
                    <Crop size={14} /> <span>{$t.hlModeCrop}</span>
                  </button>
                  <button
                    type="button"
                    onclick={() => (hlMode = 'pen')}
                    class={['flex items-center gap-2 rounded-[2px] border px-2 py-1.5 text-left text-xs', hlMode === 'pen' ? 'border-accent bg-accent-soft font-medium text-ink' : 'border-transparent text-ink hover:bg-subtle'].join(' ')}
                  >
                    <Highlighter size={14} /> <span>{$t.hlModePen}</span>
                  </button>
                </div>
              </div>
            {/if}

            <!-- Freehand Pen Popup (colors + thickness) -->
            {#if tool.id === 'draw' && penPopupOpen}
              <div
                class="absolute left-10 top-0 z-40 w-48 rounded-[2px] border border-line bg-surface p-3 shadow-popover"
                role="dialog"
                aria-label={$t.toolDraw}
              >
                <div class="mb-2 flex items-center justify-between">
                  <span class="text-[11px] font-semibold text-ink">{$t.colorLabel}</span>
                  <button type="button" onclick={() => (penPopupOpen = false)} class="text-ink-muted hover:text-ink">
                    <X size={12} />
                  </button>
                </div>
                <div class="flex items-center gap-2">
                  {#each PEN_COLORS as c}
                    <button
                      type="button"
                      onclick={() => (penColor = c)}
                      class="h-5 w-5 rounded-full border-2 transition-transform hover:scale-110"
                      class:border-ink={penColor === c}
                      class:border-transparent={penColor !== c}
                      style={`background: ${c};`}
                      aria-label={c}
                    ></button>
                  {/each}
                </div>
                <div class="mt-3">
                  <div class="mb-1 flex justify-between text-[11px] text-ink-muted">
                    <span>{$t.thicknessLabel}</span>
                    <span class="tabular-nums">{penThickness}px</span>
                  </div>
                  <input
                    type="range"
                    min="1"
                    max="14"
                    bind:value={penThickness}
                    class="w-full accent-accent"
                  />
                </div>
              </div>
            {/if}
          </div>
        {/each}

        <div class="my-1 h-px w-6 bg-line"></div>

        <button
          type="button"
          disabled={activeTab.annotations.length === 0}
          onclick={onUndoAnnotation}
          class="inline-flex h-8 w-8 items-center justify-center rounded-[2px] text-ink-muted transition-colors hover:bg-subtle hover:text-ink disabled:opacity-35"
          title={`${$t.undoAnnotation} (Ctrl+Z)`}
          aria-label={$t.undoAnnotation}
        >
          <Undo2 size={14} strokeWidth={1.8} />
        </button>

        <button
          type="button"
          disabled={!activeTab.annotations.some((a) => a.page === activeTab.currentPage)}
          onclick={() => onClearPageAnnotations(activeTab.currentPage)}
          class="inline-flex h-8 w-8 items-center justify-center rounded-[2px] text-ink-muted transition-colors hover:bg-subtle hover:text-accent disabled:opacity-35"
          title={$t.clearAnnotations}
          aria-label={$t.clearAnnotations}
        >
          <Trash2 size={14} strokeWidth={1.8} />
        </button>
      </div>

      <!-- Virtualized Scrollable Page Canvas -->
      <div
        bind:this={scrollEl}
        data-pdf-scroll
        onscroll={scheduleRecomputeVisible}
        class={[
          'min-h-0 min-w-0 flex-1 overflow-auto',
          presentationMode ? 'pb-20 pl-16 pr-4 pt-3' : 'px-6 py-5',
        ].join(' ')}
      >
        <div
          class={[
            bookView
              ? 'mx-auto grid w-max min-w-full items-start justify-center'
              : 'mx-auto flex w-max min-w-full flex-col items-center',
            gapless ? 'gap-0' : 'gap-6',
          ].join(' ')}
          style={bookView ? 'grid-template-columns: repeat(2, max-content);' : undefined}
        >
          {#each pages as pageNum (pageNum)}
            {@const rot = activeTab.rotationByPage[pageNum] ?? 0}
            {@const est = getEstimatedSize(pageNum, activeTab.zoom, rot)}
            {@const pageAnns = activeTab.annotations.filter((a) => a.page === pageNum)}
            {@const hasSearchHit = searchMatches.some((m) => m.page === pageNum)}
            {@const isCurrentSearchHit = searchMatches[searchIndex]?.page === pageNum}
            <div
              use:pageObserverAction={pageNum}
              class={[
                'relative shrink-0 overflow-hidden rounded-none bg-white',
                gapless ? 'border-0' : 'border border-line/60 shadow-page dark:shadow-page-dark',
                isCurrentSearchHit ? 'ring-2 ring-accent' : hasSearchHit ? 'ring-1 ring-accent/60' : '',
              ].join(' ')}
              style={`width: ${est.width}px; height: ${est.height}px;`}
            >
              <canvas
                use:registerCanvas={pageNum}
                class={`block h-full w-full bg-white ${filterClass}`}
              ></canvas>

              <!-- Selectable PDF.js TextLayer (active in cursor, highlight:text, OR edit-text mode — works in Presentation Mode too!) -->
              <div
                use:registerTextLayer={pageNum}
                role="presentation"
                onmouseup={(e) => handleTextLayerMouseUp(pageNum, e)}
                class="pdfcake-text-layer"
                class:pointer-events-auto={activeTool === 'cursor' || activeTool === 'edit-text' || (activeTool === 'highlight' && hlMode === 'text')}
                class:pointer-events-none={activeTool !== 'cursor' && activeTool !== 'edit-text' && !(activeTool === 'highlight' && hlMode === 'text')}
              ></div>

              <!-- Annotation overlay (active in Presentation Mode too when an annotation tool is selected) -->
              <div
                class="absolute inset-0 z-10 select-none"
                class:pointer-events-none={activeTool === 'cursor' || activeTool === 'edit-text' || (activeTool === 'highlight' && hlMode === 'text')}
                class:cursor-crosshair={activeTool === 'highlight' || activeTool === 'draw' || activeTool === 'redact' || activeTool === 'signature'}
                class:cursor-text={activeTool === 'text'}
                class:cursor-copy={activeTool === 'note'}
                role="presentation"
                onpointerdown={(e) => handleOverlayPointerDown(pageNum, e)}
                onpointermove={(e) => handleOverlayPointerMove(pageNum, e)}
                onpointerup={() => handleOverlayPointerUp(pageNum)}
              >
                <!-- Saved annotations (draggable in cursor mode unless locked; single-click delete in erase mode!) -->
                {#each pageAnns as ann (ann.id)}
                  {#if ann.type === 'highlight'}
                    <div
                      role="presentation"
                      onpointerdown={(e) => startDragAnnotation(ann, e)}
                      class={[
                        'absolute rounded-[1px]',
                        activeTool === 'erase'
                          ? 'pointer-events-auto cursor-pointer hover:outline hover:outline-2 hover:outline-red-500'
                          : activeTool === 'cursor' && !ann.locked
                            ? 'pointer-events-auto cursor-move'
                            : 'pointer-events-none',
                      ].join(' ')}
                      style={`left: ${ann.x * 100}%; top: ${ann.y * 100}%; width: ${(ann.width ?? 0.2) * 100}%; height: ${(ann.height ?? 0.03) * 100}%; background: ${ann.color}; opacity: 0.34; mix-blend-mode: multiply;`}
                    ></div>
                  {:else if ann.type === 'note'}
                    <div
                      role="presentation"
                      onpointerdown={(e) => startDragAnnotation(ann, e)}
                      class={[
                        'group pointer-events-auto absolute -translate-x-1/2 -translate-y-1/2',
                        activeTool === 'erase'
                          ? 'cursor-pointer hover:outline hover:outline-2 hover:outline-red-500'
                          : 'cursor-move',
                      ].join(' ')}
                      style={`left: ${ann.x * 100}%; top: ${ann.y * 100}%;`}
                    >
                      <div
                        class="flex h-5 w-5 items-center justify-center rounded-[2px] border border-amber-700/60 bg-amber-200 text-[10px] font-semibold text-amber-950 shadow-sm"
                        title={ann.text}
                      >
                        N
                      </div>
                      {#if ann.text}
                        <div
                          class="pointer-events-none absolute left-6 top-0 z-10 hidden w-44 rounded-[2px] border border-line bg-surface px-2 py-1 text-[11px] leading-snug text-ink shadow-popover group-hover:block"
                        >
                          {ann.text}
                        </div>
                      {/if}
                    </div>
                  {:else if ann.type === 'edit-text'}
                    <div
                      role="presentation"
                      onpointerdown={(e) => startDragAnnotation(ann, e)}
                      class={[
                        'absolute flex items-center px-0.5 leading-none',
                        activeTool === 'erase'
                          ? 'pointer-events-auto cursor-pointer hover:outline hover:outline-2 hover:outline-red-500'
                          : 'pointer-events-none',
                      ].join(' ')}
                      style={`left: ${ann.x * 100}%; top: ${ann.y * 100}%; min-width: ${(ann.width ?? 0.1) * 100}%; height: ${(ann.height ?? 0.024) * 100}%; background: ${ann.bgColor ?? '#FFFFFF'}; color: ${ann.color}; font-size: ${(ann.fontSize ?? 12) * (activeTab?.zoom ?? 1)}px; font-weight: ${ann.bold ? 700 : 400};`}
                    >
                      {ann.text}
                    </div>
                  {:else if ann.type === 'text'}
                    <div
                      role="presentation"
                      onpointerdown={(e) => startDragAnnotation(ann, e)}
                      class={[
                        'absolute rounded-[2px] border border-accent/60 bg-white/90 px-1.5 py-0.5 shadow-sm',
                        activeTool === 'erase'
                          ? 'pointer-events-auto cursor-pointer hover:outline hover:outline-2 hover:outline-red-500'
                          : activeTool === 'cursor'
                            ? 'pointer-events-auto cursor-move'
                            : 'pointer-events-none',
                      ].join(' ')}
                      style={`left: ${ann.x * 100}%; top: ${ann.y * 100}%; color: ${ann.color}; font-size: ${ann.fontSize ?? 12}px; font-weight: ${ann.bold ? 700 : 500};`}
                    >
                      {ann.text}
                    </div>
                  {:else if ann.type === 'signature' && ann.imageDataUrl}
                    <img
                      src={ann.imageDataUrl}
                      alt="Signature"
                      draggable="false"
                      onpointerdown={(e) => startDragAnnotation(ann, e)}
                      class={[
                        'absolute object-contain',
                        activeTool === 'erase'
                          ? 'pointer-events-auto cursor-pointer hover:outline hover:outline-2 hover:outline-red-500'
                          : activeTool === 'cursor'
                            ? 'pointer-events-auto cursor-move'
                            : 'pointer-events-none',
                      ].join(' ')}
                      style={`left: ${ann.x * 100}%; top: ${ann.y * 100}%; width: ${(ann.width ?? 0.22) * 100}%; height: ${(ann.height ?? 0.08) * 100}%;`}
                    />
                  {:else if ann.type === 'redact'}
                    <div
                      role="presentation"
                      onpointerdown={(e) => startDragAnnotation(ann, e)}
                      class={[
                        'absolute border border-red-500 bg-black/85',
                        activeTool === 'erase'
                          ? 'pointer-events-auto cursor-pointer hover:outline hover:outline-2 hover:outline-red-400'
                          : activeTool === 'cursor'
                            ? 'pointer-events-auto cursor-move'
                            : 'pointer-events-none',
                      ].join(' ')}
                      style={`left: ${ann.x * 100}%; top: ${ann.y * 100}%; width: ${(ann.width ?? 0.2) * 100}%; height: ${(ann.height ?? 0.03) * 100}%;`}
                    ></div>
                  {/if}
                {/each}

                <!-- Saved & draft freehand polylines (draw + highlight pen) -->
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
                        stroke-width={strokeWidthToSvg(ann.strokeWidth)}
                        stroke-opacity={(ann.strokeWidth ?? 0) > 10 ? 0.38 : 1}
                        stroke-linecap="round"
                        stroke-linejoin="round"
                      />
                      {#if activeTool === 'erase'}
                        <polyline
                          points={pointsToSvg(ann.points)}
                          fill="none"
                          stroke="transparent"
                          stroke-width="2.5"
                          stroke-linecap="round"
                          stroke-linejoin="round"
                          class="pointer-events-auto cursor-pointer"
                          role="presentation"
                          onpointerdown={(e) => startDragAnnotation(ann, e as unknown as PointerEvent)}
                        />
                      {/if}
                    {/if}
                  {/each}
                  {#if drawDraft && drawDraft.page === pageNum && drawDraft.points.length >= 2}
                    <polyline
                      points={pointsToSvg(drawDraft.points)}
                      fill="none"
                      stroke={drawDraft.color}
                      stroke-width={strokeWidthToSvg(drawDraft.isHighlighter ? drawDraft.strokeWidth * 2.2 : drawDraft.strokeWidth)}
                      stroke-opacity={drawDraft.isHighlighter ? 0.4 : 1}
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
                      'pointer-events-none absolute rounded-[1px] border',
                      activeTool === 'redact' ? 'border-red-500 bg-black/65' : 'border-accent/80',
                    ].join(' ')}
                    style={`left: ${lx * 100}%; top: ${ty * 100}%; width: ${lw * 100}%; height: ${lh * 100}%; ${activeTool === 'redact' ? '' : `background: ${hlColor}; opacity: 0.4;`}`}
                  ></div>
                {/if}

                <!-- Interactive Draggable & Resizable Watermark Preview Overlay -->
                {#if watermarkDraft && (watermarkDraft.applyAllPages || pageNum === activeTab.currentPage)}
                  <div
                    role="presentation"
                    onpointerdown={(e) => startDragWatermark('move', pageNum, e)}
                    class="pointer-events-auto absolute z-20 -translate-x-1/2 -translate-y-1/2 cursor-move border border-dashed border-accent bg-transparent p-1.5"
                    style={`left: ${watermarkDraft.x * 100}%; top: ${watermarkDraft.y * 100}%; transform: translate(-50%, -50%) rotate(${watermarkDraft.rotation}deg) scale(${watermarkDraft.scale}); opacity: ${watermarkDraft.opacity};`}
                  >
                    {#if watermarkDraft.kind === 'image' && watermarkDraft.imageDataUrl}
                      <img
                        src={watermarkDraft.imageDataUrl}
                        alt="Watermark preview"
                        draggable="false"
                        class="pointer-events-none max-h-28 max-w-44 object-contain"
                      />
                    {:else}
                      <span
                        class="pointer-events-none select-none whitespace-nowrap font-bold tracking-wider"
                        style={`color: ${watermarkDraft.color}; font-size: ${watermarkDraft.fontSize}px;`}
                      >
                        {watermarkDraft.text || 'WATERMARK'}
                      </span>
                    {/if}
                    <div
                      role="presentation"
                      onpointerdown={(e) => startDragWatermark('resize', pageNum, e)}
                      title="Drag to resize"
                      class="absolute -bottom-1.5 -right-1.5 h-3 w-3 cursor-nwse-resize border border-white bg-accent-solid"
                    ></div>
                  </div>
                {/if}

                <!-- Inline note / text composer -->
                {#if inlineDraft && inlineDraft.page === pageNum}
                  <div
                    class="pointer-events-auto absolute z-20 flex items-center gap-1 rounded-[2px] border border-line bg-surface p-1 shadow-popover"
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
                          e.stopPropagation();
                          inlineDraft = null;
                        }
                      }}
                      class="h-7 w-44 rounded-[2px] bg-canvas px-2 text-xs text-ink focus:outline-none"
                    />
                    <button
                      type="button"
                      onclick={commitInlineDraft}
                      class="h-7 rounded-[2px] bg-accent-solid px-2 text-[11px] font-medium text-accent-ink"
                    >
                      OK
                    </button>
                  </div>
                {/if}
              </div>

              <!-- Subtle page number badge -->
              <span
                class="tabular-nums pointer-events-none absolute bottom-2 right-2 rounded-[2px] bg-black/50 px-1.5 py-0.5 text-[10px] font-medium text-white opacity-0 transition-opacity hover:opacity-100"
              >
                {pageNum}
              </span>
            </div>
          {/each}
        </div>
      </div>

      <!-- Docked Right Utility Rail -->
      {#if !presentationMode}
      <div
        data-tour="right-rail"
        class="relative z-20 flex w-12 shrink-0 flex-col items-center justify-between border-l border-line bg-surface py-2"
        aria-label="Document utilities"
      >
        <div class="flex flex-col items-center gap-1">
          <button
            type="button"
            onclick={onToggleBookView}
            class={[
              'inline-flex h-7 w-7 items-center justify-center rounded-[2px] transition-colors',
              bookView ? 'bg-accent-soft text-accent' : 'text-ink-muted hover:bg-subtle hover:text-ink',
            ].join(' ')}
            title={bookView ? $t.singleView : $t.bookView}
            aria-label={bookView ? $t.singleView : $t.bookView}
          >
            <BookOpen size={14} strokeWidth={1.8} />
          </button>
          <button
            type="button"
            onclick={() => onToggleGapless?.()}
            class={[
              'inline-flex h-7 w-7 items-center justify-center rounded-[2px] transition-colors',
              gapless ? 'bg-accent-soft text-accent' : 'text-ink-muted hover:bg-subtle hover:text-ink',
            ].join(' ')}
            title={gapless ? $t.spacedMode : $t.gaplessMode}
            aria-label={gapless ? $t.spacedMode : $t.gaplessMode}
          >
            <AlignJustify size={14} strokeWidth={1.8} />
          </button>
          <button
            type="button"
            data-tour="presentation-btn"
            onclick={() => onEnterPresentation?.()}
            class="inline-flex h-7 w-7 items-center justify-center rounded-[2px] text-ink-muted transition-colors hover:bg-subtle hover:text-ink"
            title={`${$t.presentationMode} (${presentationShortcut})`}
            aria-label={$t.presentationMode}
          >
            <Presentation size={14} strokeWidth={1.8} />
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
            class="tabular-nums h-6 w-8 rounded-[2px] border border-line bg-canvas text-center text-[11px] font-medium text-ink focus:border-accent focus:outline-none"
            aria-label={$t.pageInputLabel}
          />
          <span class="tabular-nums text-[10px] text-ink-muted">{activeTab.pageCount}</span>

          <button
            type="button"
            disabled={activeTab.currentPage <= 1}
            onclick={() => onJumpPage(activeTab.currentPage - 1)}
            class="inline-flex h-6 w-7 items-center justify-center rounded-[2px] text-ink-muted hover:bg-subtle hover:text-ink disabled:opacity-30"
            aria-label={$t.searchPrev}
          >
            <ChevronUp size={13} />
          </button>
          <button
            type="button"
            disabled={activeTab.currentPage >= activeTab.pageCount}
            onclick={() => onJumpPage(activeTab.currentPage + 1)}
            class="inline-flex h-6 w-7 items-center justify-center rounded-[2px] text-ink-muted hover:bg-subtle hover:text-ink disabled:opacity-30"
            aria-label={$t.searchNext}
          >
            <ChevronDown size={13} />
          </button>

          <div class="my-0.5 h-px w-6 bg-line"></div>

          <button
            type="button"
            onclick={onRotateCurrent}
            class="inline-flex h-7 w-7 items-center justify-center rounded-[2px] text-ink-muted hover:bg-subtle hover:text-ink"
            title={$t.rotatePage}
            aria-label={$t.rotatePage}
          >
            <RotateCw size={13} strokeWidth={1.8} />
          </button>
          <button
            type="button"
            onclick={onFitWidth}
            class="inline-flex h-7 w-7 items-center justify-center rounded-[2px] text-ink-muted hover:bg-subtle hover:text-ink"
            title={$t.fitWidth}
            aria-label={$t.fitWidth}
          >
            <Maximize2 size={13} strokeWidth={1.8} />
          </button>

          <!-- Always-visible Vertical Zoom Slider (50%-200% draggable) above Manual % Input -->
          <div class="mt-1 flex flex-col items-center gap-1">
            <span class="tabular-nums text-[9px] text-ink-muted">200</span>
            <input
              type="range"
              min="50"
              max="200"
              step="5"
              value={Math.min(200, Math.max(50, Math.round(activeTab.zoom * 100)))}
              oninput={(e) => onZoomChange(Number((Number((e.currentTarget as HTMLInputElement).value) / 100).toFixed(2)))}
              class="h-24 w-4 cursor-pointer accent-accent"
              style="writing-mode: vertical-lr; direction: rtl;"
              aria-label="Zoom slider"
              title="Zoom (50%–200%)"
            />
            <span class="tabular-nums text-[9px] text-ink-muted">50</span>
            <input
              type="text"
              inputmode="numeric"
              bind:value={zoomInput}
              onblur={commitZoomInput}
              onkeydown={(e) => {
                if (e.key === 'Enter') {
                  e.preventDefault();
                  commitZoomInput();
                  (e.currentTarget as HTMLInputElement).blur();
                }
              }}
              class="tabular-nums h-6 w-10 rounded-[2px] border border-line bg-canvas text-center text-[10px] font-medium text-ink focus:border-accent focus:outline-none"
              title="Zoom % (50–200 slider / 40–300 manual)"
              aria-label="Zoom percentage"
            />
          </div>

          <button
            type="button"
            onclick={() => onZoomChange(Number(Math.min(3, activeTab.zoom + 0.15).toFixed(2)))}
            class="inline-flex h-7 w-7 items-center justify-center rounded-[2px] text-ink-muted hover:bg-subtle hover:text-ink"
            title={$t.zoomIn}
            aria-label={$t.zoomIn}
          >
            <ZoomIn size={13} strokeWidth={1.8} />
          </button>
          <button
            type="button"
            onclick={() => onZoomChange(Number(Math.max(0.15, activeTab.zoom - 0.15).toFixed(2)))}
            class="inline-flex h-7 w-7 items-center justify-center rounded-[2px] text-ink-muted hover:bg-subtle hover:text-ink"
            title={$t.zoomOut}
            aria-label={$t.zoomOut}
          >
            <ZoomOut size={13} strokeWidth={1.8} />
          </button>
        </div>
      </div>
      {/if}

      <!-- Inline Ctrl+F Search Bar + Match Results List -->
      {#if searchOpen}
        <div class="absolute right-14 top-3 z-30 flex w-72 flex-col rounded-[2px] border border-line bg-surface shadow-popover">
          <div class="flex items-center gap-1.5 px-2.5 py-1.5">
            <Search size={14} class="shrink-0 text-ink-muted" strokeWidth={1.75} />
            <input
              bind:this={searchInputEl}
              type="text"
              bind:value={searchQuery}
              oninput={handleSearchInput}
              onkeydown={(e) => {
                if (e.key === 'Escape') {
                  e.stopPropagation();
                  onCloseSearch();
                } else if (e.key === 'Enter') {
                  e.preventDefault();
                  stepSearch(e.shiftKey ? -1 : 1);
                }
              }}
              placeholder={$t.searchPlaceholder}
              class="min-w-0 flex-1 bg-transparent text-xs text-ink placeholder:text-ink-muted focus:outline-none"
            />
            <span class="tabular-nums min-w-[38px] text-center text-[11px] text-ink-muted">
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
              class="inline-flex h-6 w-6 items-center justify-center rounded-[2px] text-ink-muted hover:bg-subtle hover:text-ink disabled:opacity-35"
              aria-label={$t.searchPrev}
            >
              <ChevronUp size={14} />
            </button>
            <button
              type="button"
              disabled={searchMatches.length === 0}
              onclick={() => stepSearch(1)}
              class="inline-flex h-6 w-6 items-center justify-center rounded-[2px] text-ink-muted hover:bg-subtle hover:text-ink disabled:opacity-35"
              aria-label={$t.searchNext}
            >
              <ChevronDown size={14} />
            </button>
            <button
              type="button"
              onclick={onCloseSearch}
              class="inline-flex h-6 w-6 items-center justify-center rounded-[2px] text-ink-muted hover:bg-subtle hover:text-ink"
              aria-label={$t.searchClose}
            >
              <X size={13} />
            </button>
          </div>
          {#if searchMatches.length > 0}
            <div class="max-h-52 overflow-y-auto border-t border-line">
              {#each searchMatches as match, idx (`${match.page}-${match.indexInPage}-${idx}`)}
                <button
                  type="button"
                  onclick={() => jumpToSearchMatch(idx)}
                  class={[
                    'flex w-full items-start gap-2 border-b border-line/50 px-2.5 py-1.5 text-left text-[11px] transition-colors last:border-b-0',
                    idx === searchIndex ? 'bg-accent-soft text-ink' : 'hover:bg-subtle text-ink-muted',
                  ].join(' ')}
                >
                  <span class="tabular-nums shrink-0 rounded-[2px] bg-canvas px-1.5 py-0.5 text-[10px] font-semibold text-accent">
                    p.{match.page}
                  </span>
                  <span class="line-clamp-2 min-w-0 flex-1 text-ink">{match.snippet}</span>
                </button>
              {/each}
            </div>
          {/if}
        </div>
      {/if}
    </div>
  {/if}
</main>
