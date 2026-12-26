<script lang="ts">
  import {
    Bell,
    ChevronLeft,
    ChevronRight,
    Eye,
    FileEdit,
    FileSignature,
    FolderOpen,
    Home,
    Info,
    Layers,
    Menu,
    Minus,
    Moon,
    PanelLeft,
    PenTool,
    Plus,
    Printer,
    Redo2,
    Save,
    ScanText,
    Search,
    Settings,
    Shield,
    Square,
    Copy,
    Sun,
    Undo2,
    Wrench,
    X,
    FileArchive,
    ClipboardList,
    GitCompare,
    Layers3,
    Award,
    RefreshCw,
    Sparkles,
  } from 'lucide-svelte';
  import { t } from '../i18n';
  import { isTauri } from '../pdf/bridge';
  import type { PdfTab, ReadingFilter, ThemeMode } from '../types';

  interface Props {
    tabs: PdfTab[];
    activeTab: PdfTab | null;
    showingHome: boolean;
    theme: ThemeMode;
    readingFilter: ReadingFilter;
    sidebarOpen?: boolean;
    editRibbonOpen?: boolean;
    organizeMode?: boolean;
    updateAvailable?: boolean;
    saving?: boolean;
    canUndo?: boolean;
    canRedo?: boolean;
    editFontSize?: number;
    editBold?: boolean;
    editColor?: string;
    onGoHome: () => void;
    onToggleSidebar: () => void;
    onToggleEditRibbon: () => void;
    onToggleOrganizeMode?: () => void;
    onEditPdfText?: () => void;
    onOpenUpdateNotice?: () => void;
    onEditFontSizeChange: (size: number) => void;
    onEditBoldToggle: () => void;
    onEditColorChange: (color: string) => void;
    onUndo: () => void;
    onRedo: () => void;
    onQuickTool: (tool: 'text' | 'draw' | 'highlight' | 'note' | 'redact') => void;
    onOpenWatermark: () => void;
    onSelectTab: (id: string) => void;
    onReorderTabs?: (fromIndex: number, toIndex: number) => void;
    onCloseTab: (id: string) => void;
    onOpenFiles: () => void;
    onOpenTools: (tab?: 'merge' | 'split' | 'compress' | 'export') => void;
    onOpenEditStudio: () => void;
    onOpenConvert: () => void;
    onOpenCompare: () => void;
    onOpenBatch: () => void;
    onOpenCertSign: () => void;
    onOpenUpdates: () => void;
    onOpenForms: () => void;
    onOpenSignature: () => void;
    onOpenProtect: (tab?: 'encrypt' | 'redact' | 'ocr') => void;
    onOpenMetadata: () => void;
    onOpenSearch: () => void;
    onOpenPalette: () => void;
    onCycleFilter: () => void;
    onToggleTheme: () => void;
    onSave: () => void;
    onSaveAs: () => void;
    onPrint: () => void;
    onStartTour: () => void;
    onOpenSettings: () => void;
  }

  let {
    tabs,
    activeTab,
    showingHome,
    theme,
    readingFilter,
    sidebarOpen = true,
    editRibbonOpen = false,
    organizeMode = false,
    updateAvailable = false,
    saving = false,
    canUndo = false,
    canRedo = false,
    editFontSize = 14,
    editBold = false,
    editColor = '#BA1200',
    onGoHome,
    onToggleSidebar,
    onToggleEditRibbon,
    onToggleOrganizeMode,
    onEditPdfText,
    onOpenUpdateNotice,
    onEditFontSizeChange,
    onEditBoldToggle,
    onEditColorChange,
    onUndo,
    onRedo,
    onQuickTool,
    onOpenWatermark,
    onSelectTab,
    onReorderTabs,
    onCloseTab,
    onOpenFiles,
    onOpenTools,
    onOpenEditStudio,
    onOpenConvert,
    onOpenCompare,
    onOpenBatch,
    onOpenCertSign,
    onOpenUpdates,
    onOpenForms,
    onOpenSignature,
    onOpenProtect,
    onOpenMetadata,
    onOpenSearch,
    onOpenPalette,
    onCycleFilter,
    onToggleTheme,
    onSave,
    onSaveAs,
    onPrint,
    onStartTour,
    onOpenSettings,
  }: Props = $props();

  let menuOpen = $state(false);
  let isMaximized = $state(false);
  let draggingTabId = $state<string | null>(null);
  let tabListEl = $state<HTMLDivElement | null>(null);
  let tabStripWidth = $state(720);
  let canScrollLeft = $state(false);
  let canScrollRight = $state(false);

  const MAX_TAB_W = 210;
  const MIN_TAB_W = 136; // 65% of 210px
  const OPEN_BTN_RESERVE = 82;

  const computedTabWidth = $derived.by(() => {
    const count = Math.max(1, tabs.length);
    const available = Math.max(MIN_TAB_W, tabStripWidth - OPEN_BTN_RESERVE);
    const ideal = Math.floor((available - Math.max(0, count - 1) * 4) / count);
    return Math.max(MIN_TAB_W, Math.min(MAX_TAB_W, ideal));
  });

  function updateTabScrollState() {
    if (!tabListEl) {
      canScrollLeft = false;
      canScrollRight = false;
      return;
    }
    tabStripWidth = tabListEl.clientWidth || tabStripWidth;
    const maxScroll = Math.max(0, tabListEl.scrollWidth - tabListEl.clientWidth);
    canScrollLeft = tabListEl.scrollLeft > 2;
    canScrollRight = maxScroll > 2 && tabListEl.scrollLeft < maxScroll - 2;
  }

  function scrollTabs(dir: -1 | 1) {
    if (!tabListEl) return;
    tabListEl.scrollBy({ left: dir * 180, behavior: 'smooth' });
  }

  function handleTabsWheel(event: WheelEvent) {
    if (!tabListEl) return;
    if (tabListEl.scrollWidth <= tabListEl.clientWidth + 1) return;
    const delta = Math.abs(event.deltaX) > Math.abs(event.deltaY) ? event.deltaX : event.deltaY;
    if (delta !== 0) {
      event.preventDefault();
      tabListEl.scrollLeft += delta;
      updateTabScrollState();
    }
  }

  $effect(() => {
    const el = tabListEl;
    if (!el || typeof ResizeObserver === 'undefined') return;
    updateTabScrollState();
    const ro = new ResizeObserver(() => updateTabScrollState());
    ro.observe(el);
    return () => ro.disconnect();
  });

  $effect(() => {
    void tabs.length;
    void activeTab?.id;
    const raf = requestAnimationFrame(() => {
      updateTabScrollState();
      if (!tabListEl || !activeTab) return;
      const activeEl = tabListEl.querySelector<HTMLElement>(
        `[data-tab-id="${activeTab.id}"]`,
      );
      if (!activeEl) return;
      const left = activeEl.offsetLeft;
      const right = left + activeEl.offsetWidth;
      const viewLeft = tabListEl.scrollLeft;
      const viewRight = viewLeft + tabListEl.clientWidth;
      if (left < viewLeft) {
        tabListEl.scrollLeft = Math.max(0, left - 8);
      } else if (right > viewRight) {
        tabListEl.scrollLeft = Math.max(0, right - tabListEl.clientWidth + 8);
      }
      updateTabScrollState();
    });
    return () => cancelAnimationFrame(raf);
  });

  function startTabPointerDrag(e: PointerEvent, tabId: string) {
    if (e.button !== 0 || !onReorderTabs) return;
    const target = e.target as HTMLElement | null;
    if (target?.closest('[data-tab-close]')) return;

    const startX = e.clientX;
    let hasMoved = false;

    const onMove = (ev: PointerEvent) => {
      if (!hasMoved && Math.abs(ev.clientX - startX) > 6) {
        hasMoved = true;
        draggingTabId = tabId;
      }
      if (!hasMoved || !tabListEl) return;

      const fromIndex = tabs.findIndex((item) => item.id === tabId);
      if (fromIndex === -1) return;

      const tabEls = Array.from(tabListEl.querySelectorAll<HTMLElement>('[data-tab-id]'));
      if (tabEls.length === 0) return;

      let targetIndex = -1;
      const firstRect = tabEls[0].getBoundingClientRect();
      const lastRect = tabEls[tabEls.length - 1].getBoundingClientRect();

      if (ev.clientX < firstRect.left) {
        targetIndex = 0;
      } else if (ev.clientX > lastRect.right) {
        targetIndex = tabEls.length - 1;
      } else {
        for (let i = 0; i < tabEls.length; i++) {
          const rect = tabEls[i].getBoundingClientRect();
          if (ev.clientX >= rect.left && ev.clientX <= rect.right) {
            const mid = rect.left + rect.width / 2;
            targetIndex = i;
            if (i > fromIndex && ev.clientX < mid) targetIndex = i - 1;
            else if (i < fromIndex && ev.clientX > mid) targetIndex = i + 1;
            break;
          }
        }
      }

      if (targetIndex !== -1 && targetIndex !== fromIndex) {
        onReorderTabs(fromIndex, targetIndex);
      }
    };

    const onUp = () => {
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', onUp);
      window.removeEventListener('pointercancel', onUp);
      draggingTabId = null;
    };

    window.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', onUp);
    window.addEventListener('pointercancel', onUp);
  }

  $effect(() => {
    if (!isTauri()) return;
    let unlisten: (() => void) | undefined;
    (async () => {
      try {
        const { getCurrentWindow } = await import('@tauri-apps/api/window');
        const win = getCurrentWindow();
        isMaximized = await win.isMaximized();
        unlisten = await win.onResized(async () => {
          isMaximized = await win.isMaximized();
        });
      } catch {
        // ignore outside Tauri
      }
    })();
    return () => {
      if (unlisten) unlisten();
    };
  });

  function filterLabel(filter: ReadingFilter): string {
    if (filter === 'sepia') return $t.filterSepia;
    if (filter === 'soft-invert') return $t.filterSoftInvert;
    return $t.filterOriginal;
  }

  async function handleMinimize() {
    if (!isTauri()) return;
    const { getCurrentWindow } = await import('@tauri-apps/api/window');
    await getCurrentWindow().minimize();
  }

  async function handleToggleMaximize() {
    if (!isTauri()) return;
    const { getCurrentWindow } = await import('@tauri-apps/api/window');
    const win = getCurrentWindow();
    await win.toggleMaximize();
    isMaximized = await win.isMaximized();
  }

  async function handleCloseWindow() {
    if (!isTauri()) return;
    const { getCurrentWindow } = await import('@tauri-apps/api/window');
    await getCurrentWindow().close();
  }

  async function handleStartDrag(event: MouseEvent) {
    if (event.button !== 0) return;
    const target = event.target as HTMLElement | null;
    if (target?.closest('button, input, a, [role="tab"], [data-tab-id]')) return;
    if (!isTauri()) return;
    try {
      const { getCurrentWindow } = await import('@tauri-apps/api/window');
      await getCurrentWindow().startDragging();
    } catch {
      // ignore
    }
  }

  function runMenuAction(fn: () => void) {
    menuOpen = false;
    fn();
  }
</script>

<svelte:window
  onclick={(e) => {
    const target = e.target as HTMLElement | null;
    if (menuOpen && !target?.closest('[data-menu-root]')) {
      menuOpen = false;
    }
  }}
/>

<header class="shrink-0 select-none border-b border-line bg-surface">
  <!-- Row 1: Acrobat-style Custom Frameless Titlebar + Integrated PDF Tab Strip -->
  <div
    role="presentation"
    class="flex h-[36px] items-center gap-1 border-b border-line/70 pl-1.5 pr-0"
    data-tauri-drag-region
    onmousedown={handleStartDrag}
    ondblclick={(e) => {
      if (!(e.target as HTMLElement | null)?.closest('button, [role="tab"], [data-tab-id]')) {
        void handleToggleMaximize();
      }
    }}
  >
    <!-- Menu dropdown -->
    <div class="relative shrink-0" data-menu-root>
      <button
        type="button"
        onclick={() => (menuOpen = !menuOpen)}
        class="inline-flex h-7 items-center gap-1.5 rounded px-2 text-xs font-medium text-ink transition-colors hover:bg-subtle"
        aria-haspopup="menu"
        aria-expanded={menuOpen}
      >
        <Menu size={14} strokeWidth={1.9} />
        <span>{$t.menu}</span>
      </button>

      {#if menuOpen}
        <div
          role="menu"
          class="absolute left-0 top-8 z-50 w-56 rounded-[2px] border border-line bg-surface py-1 text-xs shadow-popover"
        >
          <button type="button" onclick={() => runMenuAction(onOpenFiles)} class="flex w-full items-center justify-between px-3 py-1.5 text-left text-ink hover:bg-subtle">
            <span class="flex items-center gap-2"><FolderOpen size={13} /> {$t.openPdf}</span>
            <kbd class="font-mono text-[10px] text-ink-muted">Ctrl+O</kbd>
          </button>
          <button type="button" onclick={() => runMenuAction(onGoHome)} class="flex w-full items-center gap-2 px-3 py-1.5 text-left text-ink hover:bg-subtle">
            <Home size={13} /> {$t.home}
          </button>
          <div class="my-1 h-px bg-line"></div>
          <button type="button" disabled={!activeTab} onclick={() => runMenuAction(onSave)} class="flex w-full items-center justify-between px-3 py-1.5 text-left text-ink hover:bg-subtle disabled:opacity-40">
            <span class="flex items-center gap-2"><Save size={13} /> {$t.save}</span>
            <kbd class="font-mono text-[10px] text-ink-muted">Ctrl+S</kbd>
          </button>
          <button type="button" disabled={!activeTab} onclick={() => runMenuAction(onSaveAs)} class="flex w-full items-center justify-between px-3 py-1.5 text-left text-ink hover:bg-subtle disabled:opacity-40">
            <span class="flex items-center gap-2"><Save size={13} /> {$t.saveAs}</span>
            <kbd class="font-mono text-[10px] text-ink-muted">Ctrl+⇧+S</kbd>
          </button>
          <button type="button" disabled={!activeTab} onclick={() => runMenuAction(onPrint)} class="flex w-full items-center justify-between px-3 py-1.5 text-left text-ink hover:bg-subtle disabled:opacity-40">
            <span class="flex items-center gap-2"><Printer size={13} /> {$t.print}</span>
            <kbd class="font-mono text-[10px] text-ink-muted">Ctrl+P</kbd>
          </button>
          <div class="my-1 h-px bg-line"></div>
          <button type="button" onclick={() => runMenuAction(() => onOpenTools('compress'))} class="flex w-full items-center gap-2 px-3 py-1.5 text-left text-ink hover:bg-subtle">
            <FileArchive size={13} /> {$t.tabCompress}
          </button>
          <button type="button" onclick={() => runMenuAction(onOpenForms)} class="flex w-full items-center gap-2 px-3 py-1.5 text-left text-ink hover:bg-subtle">
            <ClipboardList size={13} /> {$t.ribbonForms}
          </button>
          <button type="button" onclick={() => runMenuAction(onOpenSignature)} class="flex w-full items-center gap-2 px-3 py-1.5 text-left text-ink hover:bg-subtle">
            <FileSignature size={13} /> {$t.ribbonSign}
          </button>
          <button type="button" onclick={() => runMenuAction(() => onOpenProtect('encrypt'))} class="flex w-full items-center gap-2 px-3 py-1.5 text-left text-ink hover:bg-subtle">
            <Shield size={13} /> {$t.tabEncrypt}
          </button>
          <button type="button" onclick={() => runMenuAction(() => onOpenProtect('ocr'))} class="flex w-full items-center gap-2 px-3 py-1.5 text-left text-ink hover:bg-subtle">
            <ScanText size={13} /> {$t.tabOcr}
          </button>
          <button type="button" onclick={() => runMenuAction(onOpenCompare)} class="flex w-full items-center gap-2 px-3 py-1.5 text-left text-ink hover:bg-subtle">
            <GitCompare size={13} /> {$t.ribbonCompare}
          </button>
          <button type="button" onclick={() => runMenuAction(onOpenBatch)} class="flex w-full items-center gap-2 px-3 py-1.5 text-left text-ink hover:bg-subtle">
            <Layers3 size={13} /> {$t.batchTitle}
          </button>
          <button type="button" onclick={() => runMenuAction(onOpenCertSign)} class="flex w-full items-center gap-2 px-3 py-1.5 text-left text-ink hover:bg-subtle">
            <Award size={13} /> {$t.ribbonCertSign}
          </button>
          <button type="button" onclick={() => runMenuAction(onOpenUpdates)} class="flex w-full items-center gap-2 px-3 py-1.5 text-left text-ink hover:bg-subtle">
            <RefreshCw size={13} /> {$t.checkUpdates}
          </button>
          <button type="button" onclick={() => runMenuAction(onStartTour)} class="flex w-full items-center gap-2 px-3 py-1.5 text-left text-ink hover:bg-subtle">
            <Sparkles size={13} /> {$t.guidedTour}
          </button>
          <div class="my-1 h-px bg-line"></div>
          <button type="button" onclick={() => runMenuAction(onToggleTheme)} class="flex w-full items-center gap-2 px-3 py-1.5 text-left text-ink hover:bg-subtle">
            {#if theme === 'dark'}<Sun size={13} />{:else}<Moon size={13} />{/if}
            {theme === 'dark' ? $t.themeLight : $t.themeDark}
          </button>
          <button type="button" onclick={() => runMenuAction(onOpenSettings)} class="flex w-full items-center gap-2 px-3 py-1.5 text-left text-ink hover:bg-subtle">
            <Settings size={13} /> {$t.settings}
          </button>
        </div>
      {/if}
    </div>

    <!-- Home button -->
    <button
      type="button"
      onclick={onGoHome}
      class={[
        'inline-flex h-7 w-7 shrink-0 items-center justify-center rounded transition-colors',
        showingHome ? 'bg-subtle text-ink' : 'text-ink-muted hover:bg-subtle hover:text-ink',
      ].join(' ')}
      title={$t.home}
      aria-label={$t.home}
    >
      <Home size={14} strokeWidth={1.9} />
    </button>

    <!-- Brand icon (compact) -->
    <img
      src="/brand/logo-mark.svg"
      alt="PDFCake"
      class="mx-1 h-4 w-4 shrink-0"
      draggable="false"
    />

    <!-- Integrated PDF Tabs right inside the custom titlebar (with scroll arrows + wheel/touchpad) -->
    <div
      data-tour="titlebar-tabs"
      class="flex min-w-0 flex-1 items-center gap-0.5 pt-1"
    >
      {#if canScrollLeft || canScrollRight}
        <button
          type="button"
          disabled={!canScrollLeft}
          onclick={() => scrollTabs(-1)}
          class="mb-0.5 inline-flex h-[26px] w-6 shrink-0 items-center justify-center rounded-[2px] border border-line/70 bg-canvas/60 text-ink-muted transition-colors hover:bg-subtle hover:text-ink disabled:opacity-30"
          aria-label="Scroll tabs left"
          title="‹"
        >
          <ChevronLeft size={13} strokeWidth={2} />
        </button>
      {/if}

      <div
        bind:this={tabListEl}
        onscroll={updateTabScrollState}
        onwheel={handleTabsWheel}
        class="flex min-w-0 flex-1 items-end gap-1 overflow-x-auto [scrollbar-width:none]"
        role="tablist"
        aria-label="Open documents"
      >
        {#each tabs as tab (tab.id)}
          {@const isActive = !showingHome && activeTab?.id === tab.id}
          {@const isDragging = draggingTabId === tab.id}
          <div
            data-tab-id={tab.id}
            style={`width: ${computedTabWidth}px; min-width: ${MIN_TAB_W}px; max-width: ${MAX_TAB_W}px;`}
            onpointerdown={(e) => startTabPointerDrag(e, tab.id)}
            class={[
              'group relative flex h-[30px] shrink-0 select-none items-center gap-1.5 rounded-none border border-b-0 px-2.5 text-xs transition-colors',
              isDragging
                ? 'z-10 cursor-grabbing border-accent bg-canvas opacity-90 ring-1 ring-accent'
                : 'cursor-grab',
              !isDragging && isActive
                ? 'border-line bg-canvas font-medium text-ink'
                : !isDragging
                  ? 'border-transparent bg-transparent text-ink-muted hover:bg-subtle/70 hover:text-ink'
                  : 'font-medium text-ink',
            ].join(' ')}
          >
            <button
              type="button"
              role="tab"
              aria-selected={isActive}
              onclick={() => onSelectTab(tab.id)}
              class="min-w-0 flex-1 cursor-[inherit] truncate text-left"
              title={tab.title}
            >
              {tab.title}
            </button>
            {#if tab.dirty}
              <span class="h-1.5 w-1.5 shrink-0 rounded-full bg-accent" title={$t.unsavedChanges}></span>
            {/if}
            <button
              type="button"
              data-tab-close
              onclick={() => onCloseTab(tab.id)}
              class="inline-flex h-4 w-4 shrink-0 items-center justify-center rounded text-ink-muted opacity-70 hover:bg-subtle hover:text-ink hover:opacity-100"
              aria-label={`${$t.closeTab} ${tab.title}`}
              title={$t.closeTab}
            >
              <X size={11} strokeWidth={2.1} />
            </button>
          </div>
        {/each}

        <button
          type="button"
          onclick={onOpenFiles}
          class="mb-0.5 inline-flex h-[26px] shrink-0 items-center gap-1 rounded-[2px] border border-line/70 bg-canvas/50 px-2 text-[11px] font-medium text-ink-muted transition-colors hover:bg-subtle hover:text-ink"
          title={`${$t.newTabTooltip} (Ctrl+O)`}
          aria-label={$t.openPdf}
        >
          <Plus size={12} strokeWidth={2.1} />
          <span class="hidden sm:inline">{$t.openPdf}</span>
        </button>

        <!-- Draggable empty spacer -->
        <div class="h-7 min-w-[16px] flex-1" data-tauri-drag-region></div>
      </div>

      {#if canScrollLeft || canScrollRight}
        <button
          type="button"
          disabled={!canScrollRight}
          onclick={() => scrollTabs(1)}
          class="mb-0.5 inline-flex h-[26px] w-6 shrink-0 items-center justify-center rounded-[2px] border border-line/70 bg-canvas/60 text-ink-muted transition-colors hover:bg-subtle hover:text-ink disabled:opacity-30"
          aria-label="Scroll tabs right"
          title="›"
        >
          <ChevronRight size={13} strokeWidth={2} />
        </button>
      {/if}
    </div>

    <!-- Right utility toggles + custom Acrobat-style window controls (deduplicated) -->
    <div class="flex shrink-0 items-center gap-0.5">
      <button
        type="button"
        onclick={onToggleTheme}
        class="inline-flex h-7 w-7 items-center justify-center rounded-[2px] text-ink-muted transition-colors hover:bg-subtle hover:text-ink"
        title={theme === 'dark' ? $t.themeLight : $t.themeDark}
        aria-label={$t.toggleTheme}
      >
        {#if theme === 'dark'}<Sun size={13} strokeWidth={1.8} />{:else}<Moon size={13} strokeWidth={1.8} />{/if}
      </button>

      <div data-tour="settings-updates-btns" class="flex items-center gap-0.5">
      <button
        type="button"
        onclick={onOpenUpdateNotice}
        class="relative inline-flex h-7 w-7 items-center justify-center rounded-[2px] text-ink-muted transition-colors hover:bg-subtle hover:text-ink"
        title={$t.updatesTab}
        aria-label={$t.updatesTab}
      >
        <Bell size={13} strokeWidth={1.8} />
        {#if updateAvailable}
          <span class="absolute right-1.5 top-1.5 h-2 w-2 rounded-full bg-accent"></span>
        {/if}
      </button>

      <button
        type="button"
        data-tour="settings-btn"
        onclick={onOpenSettings}
        class="mr-1 inline-flex h-7 w-7 items-center justify-center rounded-[2px] text-ink-muted transition-colors hover:bg-subtle hover:text-ink"
        title={$t.settings}
        aria-label={$t.settings}
      >
        <Settings size={13} strokeWidth={1.8} />
      </button>
      </div>

      <!-- Custom Frameless Window Controls -->
      <div class="flex h-[36px] items-center border-l border-line/60">
        <button
          type="button"
          onclick={() => void handleMinimize()}
          class="inline-flex h-full w-10 items-center justify-center text-ink-muted transition-colors hover:bg-subtle hover:text-ink"
          title={$t.winMinimize}
          aria-label={$t.winMinimize}
        >
          <Minus size={13} strokeWidth={1.75} />
        </button>
        <button
          type="button"
          onclick={() => void handleToggleMaximize()}
          class="inline-flex h-full w-10 items-center justify-center text-ink-muted transition-colors hover:bg-subtle hover:text-ink"
          title={isMaximized ? $t.winRestore : $t.winMaximize}
          aria-label={isMaximized ? $t.winRestore : $t.winMaximize}
        >
          {#if isMaximized}
            <Copy size={11} strokeWidth={1.75} />
          {:else}
            <Square size={11} strokeWidth={1.75} />
          {/if}
        </button>
        <button
          type="button"
          onclick={() => void handleCloseWindow()}
          class="inline-flex h-full w-11 items-center justify-center text-ink-muted transition-colors hover:bg-[#c42b1c] hover:text-white"
          title={$t.winClose}
          aria-label={$t.winClose}
        >
          <X size={14} strokeWidth={1.75} />
        </button>
      </div>
    </div>
  </div>

  <!-- Row 2: Action Ribbon — HIDDEN on Home Screen, visible ONLY when a PDF is open! -->
  {#if !showingHome && activeTab}
  <div class="flex h-[38px] items-center justify-between gap-2 bg-surface px-2.5">
    <nav data-tour="ribbon-tools" class="flex min-w-0 items-center gap-0.5 overflow-x-auto [scrollbar-width:none]" aria-label="PDF tools">
      <!-- Ctrl+B Sidebar Toggle moved to the LEFT! -->
      <button
        type="button"
        onclick={onToggleSidebar}
        class={[
          'mr-1 inline-flex h-7 w-7 shrink-0 items-center justify-center rounded-[2px] border transition-colors',
          sidebarOpen ? 'border-accent bg-accent-soft text-accent' : 'border-line text-ink-muted hover:bg-subtle hover:text-ink',
        ].join(' ')}
        title={`${$t.toggleSidebar} (Ctrl+B)`}
        aria-label={$t.toggleSidebar}
      >
        <PanelLeft size={14} strokeWidth={1.8} />
      </button>

      <button
        type="button"
        data-tour="all-tools-btn"
        onclick={() => onOpenTools('merge')}
        class="inline-flex h-7 shrink-0 items-center gap-1.5 rounded-[2px] px-2.5 text-xs font-medium text-ink transition-colors hover:bg-subtle"
      >
        <Layers size={13} strokeWidth={1.8} class="text-accent" />
        <span>{$t.allTools}</span>
      </button>
      <button
        type="button"
        data-tour="organize-btn"
        onclick={() => onToggleOrganizeMode?.()}
        class={[
          'inline-flex h-7 shrink-0 items-center gap-1.5 rounded-[2px] px-2.5 text-xs font-medium transition-colors',
          organizeMode ? 'bg-accent-solid text-accent-ink' : 'text-ink-muted hover:bg-subtle hover:text-ink',
        ].join(' ')}
      >
        <Layers3 size={13} strokeWidth={1.8} />
        <span>{$t.ribbonOrganize}</span>
      </button>
      <button
        type="button"
        data-tour="edit-ribbon-btn"
        onclick={onToggleEditRibbon}
        class={[
          'inline-flex h-7 shrink-0 items-center gap-1.5 rounded-[2px] px-2.5 text-xs font-medium transition-colors',
          editRibbonOpen ? 'bg-accent-solid text-accent-ink' : 'text-ink-muted hover:bg-subtle hover:text-ink',
        ].join(' ')}
      >
        <FileEdit size={13} strokeWidth={1.8} />
        <span>{$t.ribbonEdit}</span>
      </button>
      <button
        type="button"
        onclick={onOpenConvert}
        class="inline-flex h-7 shrink-0 items-center gap-1.5 rounded px-2.5 text-xs font-medium text-ink-muted transition-colors hover:bg-subtle hover:text-ink"
      >
        <FileArchive size={13} strokeWidth={1.8} />
        <span>{$t.ribbonConvert}</span>
      </button>
      <button
        type="button"
        data-tour="compare-batch-btns"
        onclick={onOpenCompare}
        disabled={!activeTab}
        class="inline-flex h-7 shrink-0 items-center gap-1.5 rounded px-2.5 text-xs font-medium text-ink-muted transition-colors hover:bg-subtle hover:text-ink disabled:opacity-40"
      >
        <GitCompare size={13} strokeWidth={1.8} />
        <span>{$t.ribbonCompare}</span>
      </button>
      <button
        type="button"
        onclick={onOpenBatch}
        class="inline-flex h-7 shrink-0 items-center gap-1.5 rounded px-2.5 text-xs font-medium text-ink-muted transition-colors hover:bg-subtle hover:text-ink"
      >
        <Layers3 size={13} strokeWidth={1.8} />
        <span>{$t.ribbonBatch}</span>
      </button>
      <button
        type="button"
        data-tour="cert-sign-btn"
        onclick={onOpenCertSign}
        class="inline-flex h-7 shrink-0 items-center gap-1.5 rounded px-2.5 text-xs font-medium text-ink-muted transition-colors hover:bg-subtle hover:text-ink"
        title={$t.signCertTitle}
      >
        <Award size={13} strokeWidth={1.8} />
        <span>{$t.ribbonCertSign}</span>
      </button>
      <button
        type="button"
        onclick={onOpenSignature}
        disabled={!activeTab}
        class="inline-flex h-7 shrink-0 items-center gap-1.5 rounded px-2.5 text-xs font-medium text-ink-muted transition-colors hover:bg-subtle hover:text-ink disabled:opacity-40"
      >
        <PenTool size={13} strokeWidth={1.8} />
        <span>{$t.ribbonSign}</span>
      </button>
      <button
        type="button"
        data-tour="protect-btn"
        onclick={() => onOpenProtect('encrypt')}
        disabled={!activeTab}
        class="inline-flex h-7 shrink-0 items-center gap-1.5 rounded px-2.5 text-xs font-medium text-ink-muted transition-colors hover:bg-subtle hover:text-ink disabled:opacity-40"
      >
        <Shield size={13} strokeWidth={1.8} />
        <span>{$t.ribbonProtect}</span>
      </button>
      <button
        type="button"
        onclick={onOpenForms}
        disabled={!activeTab}
        class="inline-flex h-7 shrink-0 items-center gap-1.5 rounded px-2.5 text-xs font-medium text-ink-muted transition-colors hover:bg-subtle hover:text-ink disabled:opacity-40"
      >
        <ClipboardList size={13} strokeWidth={1.8} />
        <span>{$t.ribbonForms}</span>
      </button>
    </nav>

    <div class="flex shrink-0 items-center gap-1.5">
      <!-- Separated: Find Text (Ctrl+F) AND Find Tools (Ctrl+T) -->
      <div data-tour="search-find-btns" class="flex items-center gap-1.5">
      <button
        type="button"
        onclick={onOpenSearch}
        class="inline-flex h-7 items-center gap-1.5 rounded-[2px] border border-line bg-canvas px-2.5 text-xs text-ink-muted transition-colors hover:border-ink-muted/50 hover:text-ink"
        title={`${$t.shortcutSearch} (Ctrl+F)`}
        aria-label={$t.shortcutSearch}
      >
        <Search size={12} strokeWidth={2} />
        <span class="hidden lg:inline">Ctrl+F</span>
      </button>

      <button
        type="button"
        data-tour="command-palette"
        onclick={onOpenPalette}
        class="inline-flex h-7 items-center gap-1.5 rounded-[2px] border border-line bg-canvas px-2.5 text-xs text-ink-muted transition-colors hover:border-ink-muted/50 hover:text-ink"
        title={`${$t.findTools} (Ctrl+T)`}
        aria-label={$t.findTools}
      >
        <Wrench size={12} strokeWidth={2} />
        <span class="hidden lg:inline">{$t.findTools}</span>
      </button>
      </div>

      <button
        type="button"
        data-tour="reading-filter-btn"
        onclick={onCycleFilter}
        class={[
          'inline-flex h-7 items-center gap-1 rounded px-2 text-xs transition-colors',
          readingFilter !== 'original'
            ? 'bg-accent-soft font-medium text-accent'
            : 'text-ink-muted hover:bg-subtle hover:text-ink',
        ].join(' ')}
        title={`${$t.readingFilter}: ${filterLabel(readingFilter)} (Shift+I)`}
        aria-label={`${$t.readingFilter}: ${filterLabel(readingFilter)}`}
      >
        <Eye size={14} strokeWidth={1.8} />
        <span class="hidden text-[11px] lg:inline">
          {readingFilter === 'original'
            ? ''
            : readingFilter === 'sepia'
              ? 'Sepia'
              : 'Invert'}
        </span>
      </button>

      {#if activeTab}
        <button
          type="button"
          onclick={onOpenMetadata}
          class="inline-flex h-7 w-7 items-center justify-center rounded text-ink-muted transition-colors hover:bg-subtle hover:text-ink"
          title={$t.metadata}
          aria-label={$t.metadata}
        >
          <Info size={14} strokeWidth={1.8} />
        </button>

        <button
          type="button"
          onclick={onPrint}
          class="inline-flex h-7 w-7 items-center justify-center rounded text-ink-muted transition-colors hover:bg-subtle hover:text-ink"
          title={`${$t.print} (Ctrl+P)`}
          aria-label={$t.print}
        >
          <Printer size={14} strokeWidth={1.8} />
        </button>

        <button
          type="button"
          onclick={onSave}
          disabled={saving}
          class="inline-flex h-7 shrink-0 items-center gap-1.5 rounded-[2px] bg-accent-solid px-3.5 text-xs font-medium text-accent-ink transition-colors hover:bg-accent-hover disabled:opacity-60"
          title={`${$t.save} (Ctrl+S)`}
        >
          <Save size={12} strokeWidth={2} />
          <span>{$t.save}</span>
        </button>
      {/if}
    </div>
  </div>

  <!-- Edit Sub-Ribbon -->
  {#if editRibbonOpen}
    <div class="flex h-[38px] items-center gap-2 overflow-x-auto border-t border-line bg-subtle px-3 text-xs">
      <button type="button" disabled={!canUndo} onclick={onUndo} class="inline-flex h-7 items-center gap-1 rounded-[2px] border border-line bg-surface px-2 text-ink hover:bg-canvas disabled:opacity-35" title="Ctrl+Z">
        <Undo2 size={12} /> <span>{$t.undoBtn}</span>
      </button>
      <button type="button" disabled={!canRedo} onclick={onRedo} class="inline-flex h-7 items-center gap-1 rounded-[2px] border border-line bg-surface px-2 text-ink hover:bg-canvas disabled:opacity-35" title="Ctrl+Y">
        <Redo2 size={12} /> <span>{$t.redoBtn}</span>
      </button>
      <div class="h-4 w-px bg-line"></div>
      <label class="flex items-center gap-1 text-ink-muted">
        <span>Pt</span>
        <input
          type="number"
          min="8"
          max="72"
          value={editFontSize}
          onchange={(e) => onEditFontSizeChange(Number((e.currentTarget as HTMLInputElement).value) || 14)}
          class="h-6 w-12 rounded-[2px] border border-line bg-surface px-1 text-center text-ink"
        />
      </label>
      <button
        type="button"
        onclick={onEditBoldToggle}
        class={['inline-flex h-6 w-6 items-center justify-center rounded-[2px] border font-bold', editBold ? 'border-accent bg-accent-solid text-accent-ink' : 'border-line bg-surface text-ink'].join(' ')}
      >
        B
      </button>
      <input
        type="color"
        value={editColor}
        oninput={(e) => onEditColorChange((e.currentTarget as HTMLInputElement).value)}
        class="h-6 w-7 cursor-pointer rounded-[2px] border border-line bg-surface p-0.5"
        aria-label={$t.colorLabel}
      />
      <div class="h-4 w-px bg-line"></div>
      <button type="button" onclick={() => onEditPdfText?.()} class="h-7 rounded-[2px] border border-accent bg-accent-soft px-2.5 font-medium text-ink hover:bg-surface">{$t.editPdfTextBtn}</button>
      <button type="button" onclick={() => onQuickTool('text')} class="h-7 rounded-[2px] border border-line bg-surface px-2.5 text-ink hover:bg-canvas">+ Text</button>
      <button type="button" onclick={() => onQuickTool('note')} class="h-7 rounded-[2px] border border-line bg-surface px-2.5 text-ink hover:bg-canvas">+ Note</button>
      <button type="button" onclick={onOpenWatermark} class="h-7 rounded-[2px] border border-accent bg-accent-soft px-2.5 font-medium text-ink hover:bg-surface">{$t.editWatermark}</button>
      <button type="button" onclick={onOpenEditStudio} class="h-7 rounded-[2px] border border-line bg-surface px-2.5 text-ink hover:bg-canvas">Header / Image</button>
    </div>
  {/if}
  {/if}
</header>
