<script lang="ts">
  import CommandPalette, { type CommandId } from './lib/components/CommandPalette.svelte';
  import MetadataModal from './lib/components/MetadataModal.svelte';
  import PageToolsModal, { type ToolsTab } from './lib/components/PageToolsModal.svelte';
  import PdfViewport from './lib/components/PdfViewport.svelte';
  import Sidebar from './lib/components/Sidebar.svelte';
  import TopBar from './lib/components/TopBar.svelte';
  import { t, toggleLanguage } from './lib/i18n';
  import {
    applyAnnotations,
    openPdfFiles,
    savePdfBytes,
    splitPdf,
    stripMetadata,
    transformPages,
  } from './lib/pdf/bridge';
  import {
    extractOutline,
    getPageDimensions,
    loadPdfDocument,
    type LoadedPdfDocument,
  } from './lib/pdf/viewerEngine';
  import { createSamplePdf } from './lib/pdf/webOps';
  import type {
    AnnotationItem,
    OutlineItem,
    PagePlanItem,
    PdfTab,
    ReadingFilter,
    ThemeMode,
  } from './lib/types';

  function readInitialTheme(): ThemeMode {
    if (typeof document !== 'undefined' && document.documentElement.classList.contains('dark')) {
      return 'dark';
    }
    return 'light';
  }

  let tabs = $state<PdfTab[]>([]);
  let activeTabId = $state<string | null>(null);
  let sidebarOpen = $state(true);
  let theme = $state<ThemeMode>(readInitialTheme());
  let readingFilter = $state<ReadingFilter>('original');
  let saving = $state(false);

  let paletteOpen = $state(false);
  let searchOpen = $state(false);
  let toolsOpen = $state(false);
  let toolsInitialTab = $state<ToolsTab>('merge');
  let metadataOpen = $state(false);

  let toast = $state<{ message: string; isError: boolean } | null>(null);
  let toastTimer: ReturnType<typeof setTimeout> | null = null;

  let viewportRef = $state<PdfViewport | null>(null);

  // Loaded pdf.js proxies keyed by tab ID
  const docCache = new Map<string, LoadedPdfDocument>();
  let activeDoc = $state<LoadedPdfDocument | null>(null);
  let activeOutline = $state<OutlineItem[]>([]);

  const activeTab = $derived(tabs.find((item) => item.id === activeTabId) ?? null);

  function showStatus(message: string, isError = false) {
    if (toastTimer) clearTimeout(toastTimer);
    toast = { message, isError };
    toastTimer = setTimeout(() => {
      toast = null;
    }, 3200);
  }

  function applyTheme(next: ThemeMode) {
    theme = next;
    try {
      document.documentElement.classList.toggle('dark', next === 'dark');
      localStorage.setItem('pdfcake_theme', next);
    } catch {
      // Ignore storage access errors
    }
  }

  function handleToggleTheme() {
    applyTheme(theme === 'dark' ? 'light' : 'dark');
  }

  function handleCycleFilter() {
    const order: ReadingFilter[] = ['original', 'sepia', 'soft-invert'];
    const next = order[(order.indexOf(readingFilter) + 1) % order.length];
    readingFilter = next;
  }

  async function activateTabDocument(tab: PdfTab | null) {
    if (!tab) {
      activeDoc = null;
      activeOutline = [];
      return;
    }
    let doc = docCache.get(tab.id);
    if (!doc) {
      doc = await loadPdfDocument(tab.bytes);
      docCache.set(tab.id, doc);
    }
    activeDoc = doc;
    activeOutline = await extractOutline(doc);
  }

  async function replaceTabBytes(
    tabId: string,
    nextBytes: Uint8Array,
    options: {
      dirty?: boolean;
      annotations?: AnnotationItem[];
      currentPage?: number;
      rotationByPage?: Record<number, number>;
      filePath?: string;
    } = {},
  ) {
    const oldDoc = docCache.get(tabId);
    const nextDoc = await loadPdfDocument(nextBytes);
    docCache.set(tabId, nextDoc);
    if (oldDoc) {
      void oldDoc.destroy();
    }

    const nextCount = nextDoc.numPages;
    tabs = tabs.map((item) => {
      if (item.id !== tabId) return item;
      const clampedPage = Math.min(
        Math.max(1, options.currentPage ?? item.currentPage),
        nextCount,
      );
      return {
        ...item,
        bytes: nextBytes,
        pageCount: nextCount,
        currentPage: clampedPage,
        dirty: options.dirty ?? item.dirty,
        annotations: options.annotations ?? item.annotations,
        rotationByPage: options.rotationByPage ?? {},
        filePath: options.filePath !== undefined ? options.filePath : item.filePath,
      };
    });

    if (activeTabId === tabId) {
      activeDoc = nextDoc;
      activeOutline = await extractOutline(nextDoc);
    }
  }

  async function openTabFromBytes(name: string, bytes: Uint8Array, filePath?: string) {
    const doc = await loadPdfDocument(bytes);
    const id = `tab-${Date.now()}-${Math.random().toString(36).slice(2, 7)}`;
    const newTab: PdfTab = {
      id,
      title: name,
      filePath,
      bytes,
      pageCount: doc.numPages,
      currentPage: 1,
      zoom: 1,
      dirty: false,
      annotations: [],
      rotationByPage: {},
    };
    docCache.set(id, doc);
    tabs = [...tabs, newTab];
    activeTabId = id;
    activeDoc = doc;
    activeOutline = await extractOutline(doc);
  }

  async function handleOpenFiles() {
    try {
      const files = await openPdfFiles(true);
      for (const file of files) {
        await openTabFromBytes(file.name, file.bytes, file.filePath);
      }
    } catch {
      showStatus($t.errorOpen, true);
    }
  }

  async function handleOpenSample() {
    try {
      const bytes = await createSamplePdf();
      await openTabFromBytes('pdfcake-sample-guide.pdf', bytes);
    } catch {
      showStatus($t.errorOpen, true);
    }
  }

  async function handleDropFiles(files: File[]) {
    for (const file of files) {
      try {
        const buffer = await file.arrayBuffer();
        await openTabFromBytes(file.name, new Uint8Array(buffer));
      } catch {
        showStatus($t.errorOpen, true);
      }
    }
  }

  async function handleSelectTab(id: string) {
    if (id === activeTabId) return;
    activeTabId = id;
    const tab = tabs.find((item) => item.id === id) ?? null;
    await activateTabDocument(tab);
  }

  async function handleCloseTab(id: string) {
    const idx = tabs.findIndex((item) => item.id === id);
    if (idx === -1) return;

    const oldDoc = docCache.get(id);
    docCache.delete(id);
    if (oldDoc) void oldDoc.destroy();

    const remaining = tabs.filter((item) => item.id !== id);
    tabs = remaining;

    if (activeTabId === id) {
      const fallback = remaining[Math.max(0, idx - 1)] ?? null;
      activeTabId = fallback ? fallback.id : null;
      await activateTabDocument(fallback);
    }
  }

  function handleJumpPage(page: number) {
    if (!activeTab) return;
    const clamped = Math.min(Math.max(1, page), activeTab.pageCount);
    tabs = tabs.map((item) =>
      item.id === activeTab.id ? { ...item, currentPage: clamped } : item,
    );
    viewportRef?.scrollToPage(clamped);
  }

  function handleCurrentPageChange(page: number) {
    if (!activeTab || activeTab.currentPage === page) return;
    tabs = tabs.map((item) =>
      item.id === activeTab.id ? { ...item, currentPage: page } : item,
    );
  }

  function handleZoomChange(zoom: number) {
    if (!activeTab) return;
    const clamped = Math.min(3, Math.max(0.4, zoom));
    tabs = tabs.map((item) => (item.id === activeTab.id ? { ...item, zoom: clamped } : item));
  }

  async function handleFitWidth() {
    if (!activeTab || !activeDoc) return;
    const dims = await getPageDimensions(
      activeDoc,
      activeTab.currentPage,
      activeTab.rotationByPage[activeTab.currentPage] ?? 0,
    );
    const available = viewportRef?.getContainerWidth() ?? 760;
    const fit = Math.min(2.5, Math.max(0.5, available / Math.max(1, dims.width)));
    handleZoomChange(Number(fit.toFixed(2)));
  }

  async function handleRotatePage(pageNum: number) {
    if (!activeTab) return;
    try {
      const plan: PagePlanItem[] = Array.from({ length: activeTab.pageCount }, (_, i) => ({
        sourcePage: i + 1,
        rotation: i + 1 === pageNum ? 90 : 0,
      }));
      const nextBytes = await transformPages({ bytes: activeTab.bytes }, plan);
      await replaceTabBytes(activeTab.id, nextBytes, { dirty: true });
      showStatus($t.statusRotated);
    } catch {
      showStatus($t.errorSave, true);
    }
  }

  async function handleDeletePage(pageNum: number) {
    if (!activeTab) return;
    if (activeTab.pageCount <= 1) {
      showStatus($t.cannotDeleteLastPage, true);
      return;
    }
    try {
      const plan: PagePlanItem[] = [];
      for (let p = 1; p <= activeTab.pageCount; p++) {
        if (p !== pageNum) plan.push({ sourcePage: p, rotation: 0 });
      }
      const nextBytes = await transformPages({ bytes: activeTab.bytes }, plan);
      const nextAnnotations = activeTab.annotations
        .filter((a) => a.page !== pageNum)
        .map((a) => (a.page > pageNum ? { ...a, page: a.page - 1 } : a));
      await replaceTabBytes(activeTab.id, nextBytes, {
        dirty: true,
        annotations: nextAnnotations,
        currentPage: Math.min(activeTab.currentPage, activeTab.pageCount - 1),
      });
      showStatus($t.statusDeleted);
    } catch {
      showStatus($t.errorSave, true);
    }
  }

  async function handleReorderPages(fromPage: number, toPage: number) {
    if (!activeTab || fromPage === toPage) return;
    try {
      const order = Array.from({ length: activeTab.pageCount }, (_, i) => i + 1);
      const [moved] = order.splice(fromPage - 1, 1);
      order.splice(toPage - 1, 0, moved);

      const pageRemap = new Map<number, number>();
      order.forEach((orig, idx) => pageRemap.set(orig, idx + 1));

      const plan: PagePlanItem[] = order.map((src) => ({ sourcePage: src, rotation: 0 }));
      const nextBytes = await transformPages({ bytes: activeTab.bytes }, plan);
      const nextAnnotations = activeTab.annotations.map((a) => ({
        ...a,
        page: pageRemap.get(a.page) ?? a.page,
      }));
      await replaceTabBytes(activeTab.id, nextBytes, {
        dirty: true,
        annotations: nextAnnotations,
        currentPage: toPage,
      });
      showStatus($t.statusReordered);
    } catch {
      showStatus($t.errorSave, true);
    }
  }

  async function handleExtractSinglePage(pageNum: number) {
    if (!activeTab) return;
    try {
      const extracted = await splitPdf({ bytes: activeTab.bytes }, [pageNum]);
      const stem = activeTab.title.replace(/\.pdf$/i, '');
      await openTabFromBytes(`${stem}-p${pageNum}.pdf`, extracted);
      showStatus($t.statusExtracted);
    } catch {
      showStatus($t.errorSplit, true);
    }
  }

  function handleAddAnnotation(item: AnnotationItem) {
    if (!activeTab) return;
    tabs = tabs.map((tab) =>
      tab.id === activeTab.id
        ? { ...tab, annotations: [...tab.annotations, item], dirty: true }
        : tab,
    );
  }

  function handleUndoAnnotation() {
    if (!activeTab || activeTab.annotations.length === 0) return;
    tabs = tabs.map((tab) =>
      tab.id === activeTab.id
        ? { ...tab, annotations: tab.annotations.slice(0, -1), dirty: true }
        : tab,
    );
  }

  function handleClearPageAnnotations(pageNum: number) {
    if (!activeTab) return;
    tabs = tabs.map((tab) =>
      tab.id === activeTab.id
        ? {
            ...tab,
            annotations: tab.annotations.filter((a) => a.page !== pageNum),
            dirty: true,
          }
        : tab,
    );
  }

  async function handleSave(saveAs = false) {
    if (!activeTab || saving) return;
    saving = true;
    try {
      const outputBytes =
        activeTab.annotations.length > 0
          ? await applyAnnotations(activeTab.bytes, activeTab.annotations)
          : activeTab.bytes;
      const savedPath = await savePdfBytes(
        outputBytes,
        activeTab.title,
        saveAs ? undefined : activeTab.filePath,
      );
      if (savedPath) {
        await replaceTabBytes(activeTab.id, outputBytes, {
          dirty: false,
          annotations: [],
          filePath: activeTab.filePath ? savedPath : undefined,
        });
        showStatus($t.statusSaved);
      }
    } catch {
      showStatus($t.errorSave, true);
    } finally {
      saving = false;
    }
  }

  async function handleQuickStripMetadata() {
    if (!activeTab) return;
    try {
      const clean = await stripMetadata({
        bytes: activeTab.bytes,
        filePath: activeTab.filePath,
      });
      const stem = activeTab.title.replace(/\.pdf$/i, '');
      const saved = await savePdfBytes(clean, `${stem}-clean.pdf`);
      if (saved) {
        await replaceTabBytes(activeTab.id, clean, { dirty: false });
        showStatus($t.statusStripped);
      }
    } catch {
      showStatus($t.errorMetadata, true);
    }
  }

  function openTools(tab: ToolsTab = 'merge') {
    toolsInitialTab = tab;
    toolsOpen = true;
  }

  function handleCommand(id: CommandId) {
    switch (id) {
      case 'open':
        void handleOpenFiles();
        break;
      case 'open-sample':
        void handleOpenSample();
        break;
      case 'merge':
        openTools('merge');
        break;
      case 'split':
        openTools('split');
        break;
      case 'export-image':
        openTools('export');
        break;
      case 'metadata':
        metadataOpen = true;
        break;
      case 'strip-metadata':
        void handleQuickStripMetadata();
        break;
      case 'rotate-current':
        if (activeTab) void handleRotatePage(activeTab.currentPage);
        break;
      case 'cycle-filter':
        handleCycleFilter();
        break;
      case 'toggle-theme':
        handleToggleTheme();
        break;
      case 'toggle-lang':
        toggleLanguage();
        break;
      case 'save':
        void handleSave(false);
        break;
      case 'save-as':
        void handleSave(true);
        break;
      case 'close-tab':
        if (activeTab) void handleCloseTab(activeTab.id);
        break;
    }
  }

  function handleGlobalKeydown(event: KeyboardEvent) {
    const mod = event.ctrlKey || event.metaKey;
    const key = event.key.toLowerCase();

    if (mod && key === 'k') {
      event.preventDefault();
      paletteOpen = !paletteOpen;
      return;
    }
    if (mod && key === 'b') {
      event.preventDefault();
      sidebarOpen = !sidebarOpen;
      return;
    }
    if (mod && key === 'o') {
      event.preventDefault();
      void handleOpenFiles();
      return;
    }
    if (mod && key === 's') {
      event.preventDefault();
      if (activeTab) void handleSave(event.shiftKey);
      return;
    }
    if (mod && key === 'f') {
      if (activeTab) {
        event.preventDefault();
        searchOpen = true;
      }
      return;
    }

    // Ignore plain/Shift shortcuts while typing in inputs
    const target = event.target as HTMLElement | null;
    const isEditing =
      target?.tagName === 'INPUT' ||
      target?.tagName === 'TEXTAREA' ||
      target?.tagName === 'SELECT' ||
      target?.isContentEditable;

    if (!isEditing && event.shiftKey && !mod && key === 'i') {
      event.preventDefault();
      handleCycleFilter();
      return;
    }

    if (event.key === 'Escape') {
      if (paletteOpen) paletteOpen = false;
      else if (toolsOpen) toolsOpen = false;
      else if (metadataOpen) metadataOpen = false;
      else if (searchOpen) searchOpen = false;
    }
  }
</script>

<svelte:window onkeydown={handleGlobalKeydown} />

<div class="flex h-screen w-screen flex-col overflow-hidden bg-canvas text-ink">
  <TopBar
    {tabs}
    {activeTab}
    {sidebarOpen}
    {theme}
    {readingFilter}
    {saving}
    onToggleSidebar={() => (sidebarOpen = !sidebarOpen)}
    onSelectTab={handleSelectTab}
    onCloseTab={handleCloseTab}
    onOpenFiles={handleOpenFiles}
    onJumpPage={handleJumpPage}
    onZoomChange={handleZoomChange}
    onFitWidth={handleFitWidth}
    onCycleFilter={handleCycleFilter}
    onToggleTheme={handleToggleTheme}
    onOpenPalette={() => (paletteOpen = true)}
    onOpenTools={() => openTools(activeTab ? 'split' : 'merge')}
    onOpenMetadata={() => (metadataOpen = true)}
    onSave={() => void handleSave(false)}
  />

  <div class="flex min-h-0 flex-1 overflow-hidden">
    <Sidebar
      open={sidebarOpen}
      pdfDoc={activeDoc}
      docKey={activeTab?.id ?? ''}
      pageCount={activeTab?.pageCount ?? 0}
      currentPage={activeTab?.currentPage ?? 1}
      outline={activeOutline}
      rotationByPage={activeTab?.rotationByPage ?? {}}
      onJumpPage={handleJumpPage}
      onRotatePage={handleRotatePage}
      onDeletePage={handleDeletePage}
      onExtractPage={handleExtractSinglePage}
      onReorderPages={handleReorderPages}
    />

    <PdfViewport
      bind:this={viewportRef}
      {activeTab}
      pdfDoc={activeDoc}
      {readingFilter}
      {searchOpen}
      onCloseSearch={() => (searchOpen = false)}
      onCurrentPageChange={handleCurrentPageChange}
      onOpenFiles={handleOpenFiles}
      onOpenSample={handleOpenSample}
      onOpenTools={() => openTools(activeTab ? 'split' : 'merge')}
      onOpenMetadata={() => (metadataOpen = true)}
      onAddAnnotation={handleAddAnnotation}
      onUndoAnnotation={handleUndoAnnotation}
      onClearPageAnnotations={handleClearPageAnnotations}
      onDropFiles={handleDropFiles}
    />
  </div>

  <!-- Minimal bottom-center status toast -->
  {#if toast}
    <div
      role="status"
      aria-live="polite"
      class="fixed bottom-4 left-1/2 z-50 -translate-x-1/2 rounded-lg border px-3.5 py-2 text-xs font-medium shadow-popover"
      class:border-accent={toast.isError}
      class:bg-accent-soft={toast.isError}
      class:text-ink={true}
      class:border-line={!toast.isError}
      class:bg-surface={!toast.isError}
    >
      {toast.message}
    </div>
  {/if}

  <CommandPalette
    open={paletteOpen}
    hasActiveTab={Boolean(activeTab)}
    pageCount={activeTab?.pageCount ?? 0}
    onClose={() => (paletteOpen = false)}
    onExecute={handleCommand}
    onJumpPage={handleJumpPage}
  />

  <PageToolsModal
    open={toolsOpen}
    initialTab={toolsInitialTab}
    {activeTab}
    pdfDoc={activeDoc}
    onClose={() => (toolsOpen = false)}
    onOpenExtractedTab={(name, bytes) => void openTabFromBytes(name, bytes)}
    onStatus={showStatus}
  />

  <MetadataModal
    open={metadataOpen}
    {activeTab}
    onClose={() => (metadataOpen = false)}
    onMetadataStripped={(tabId, cleanBytes) =>
      void replaceTabBytes(tabId, cleanBytes, { dirty: false })}
    onStatus={showStatus}
  />
</div>
