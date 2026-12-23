<script lang="ts">
  import {
    Command,
    Maximize2,
    Moon,
    PanelLeft,
    Plus,
    Save,
    Sun,
    X,
    ZoomIn,
    ZoomOut,
    Eye,
    Info,
    Layers,
  } from 'lucide-svelte';
  import { lang, t, toggleLanguage } from '../i18n';
  import type { PdfTab, ReadingFilter, ThemeMode } from '../types';

  interface Props {
    tabs: PdfTab[];
    activeTab: PdfTab | null;
    sidebarOpen: boolean;
    theme: ThemeMode;
    readingFilter: ReadingFilter;
    saving?: boolean;
    onToggleSidebar: () => void;
    onSelectTab: (id: string) => void;
    onCloseTab: (id: string) => void;
    onOpenFiles: () => void;
    onJumpPage: (page: number) => void;
    onZoomChange: (zoom: number) => void;
    onFitWidth: () => void;
    onCycleFilter: () => void;
    onToggleTheme: () => void;
    onOpenPalette: () => void;
    onOpenTools: () => void;
    onOpenMetadata: () => void;
    onSave: () => void;
  }

  let {
    tabs,
    activeTab,
    sidebarOpen,
    theme,
    readingFilter,
    saving = false,
    onToggleSidebar,
    onSelectTab,
    onCloseTab,
    onOpenFiles,
    onJumpPage,
    onZoomChange,
    onFitWidth,
    onCycleFilter,
    onToggleTheme,
    onOpenPalette,
    onOpenTools,
    onOpenMetadata,
    onSave,
  }: Props = $props();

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

  function handlePageKeydown(event: KeyboardEvent) {
    if (event.key === 'Enter') {
      event.preventDefault();
      commitPageInput();
      (event.currentTarget as HTMLInputElement).blur();
    } else if (event.key === 'Escape') {
      pageInput = activeTab ? String(activeTab.currentPage) : '1';
      (event.currentTarget as HTMLInputElement).blur();
    }
  }

  function filterLabel(filter: ReadingFilter): string {
    if (filter === 'sepia') return $t.filterSepia;
    if (filter === 'soft-invert') return $t.filterSoftInvert;
    return $t.filterOriginal;
  }

  const ZOOM_STEPS = [0.5, 0.67, 0.75, 0.9, 1, 1.15, 1.25, 1.5, 1.75, 2, 2.5, 3];

  function stepZoom(direction: -1 | 1) {
    if (!activeTab) return;
    const current = activeTab.zoom;
    if (direction === 1) {
      const next = ZOOM_STEPS.find((z) => z > current + 0.01) ?? Math.min(3, current + 0.25);
      onZoomChange(Number(next.toFixed(2)));
    } else {
      const prev = [...ZOOM_STEPS].reverse().find((z) => z < current - 0.01) ?? Math.max(0.4, current - 0.25);
      onZoomChange(Number(prev.toFixed(2)));
    }
  }
</script>

<header
  class="flex h-[44px] shrink-0 items-center justify-between gap-2 border-b border-line bg-surface px-2 select-none"
>
  <!-- Left: sidebar toggle, brand mark, tabs, open -->
  <div class="flex min-w-0 flex-1 items-center gap-1.5">
    <button
      type="button"
      onclick={onToggleSidebar}
      class="inline-flex h-7 w-7 shrink-0 items-center justify-center rounded-md text-ink-muted transition-colors hover:bg-subtle hover:text-ink"
      class:bg-subtle={sidebarOpen}
      class:text-ink={sidebarOpen}
      title={`${$t.toggleSidebar} (Ctrl+B)`}
      aria-label={$t.toggleSidebar}
      aria-pressed={sidebarOpen}
    >
      <PanelLeft size={16} strokeWidth={1.75} />
    </button>

    <div class="mx-1 flex shrink-0 items-center">
      <img
        src="/brand/logo-horizontal.svg"
        alt="PDFCake"
        class="h-5 w-auto dark:hidden"
        draggable="false"
      />
      <img
        src="/brand/logo-horizontal-dark.svg"
        alt="PDFCake"
        class="hidden h-5 w-auto dark:block"
        draggable="false"
      />
    </div>

    <div class="h-4 w-px shrink-0 bg-line"></div>

    <!-- Open tabs -->
    <div
      class="flex min-w-0 flex-1 items-center gap-1 overflow-x-auto py-1 [scrollbar-width:none]"
      role="tablist"
      aria-label="Open documents"
    >
      {#each tabs as tab (tab.id)}
        {@const isActive = activeTab?.id === tab.id}
        <div
          class="group flex h-7 max-w-[180px] shrink-0 items-center gap-1.5 rounded-md border px-2 text-xs transition-colors"
          class:border-line={isActive}
          class:bg-canvas={isActive}
          class:text-ink={isActive}
          class:font-medium={isActive}
          class:border-transparent={!isActive}
          class:text-ink-muted={!isActive}
          class:hover:bg-subtle={!isActive}
        >
          <button
            type="button"
            role="tab"
            aria-selected={isActive}
            onclick={() => onSelectTab(tab.id)}
            class="min-w-0 flex-1 truncate text-left"
            title={tab.title}
          >
            {tab.title}
          </button>
          {#if tab.dirty}
            <span
              class="h-1.5 w-1.5 shrink-0 rounded-full bg-accent"
              title={$t.unsavedChanges}
            ></span>
          {/if}
          <button
            type="button"
            onclick={() => onCloseTab(tab.id)}
            class="inline-flex h-4 w-4 shrink-0 items-center justify-center rounded text-ink-muted opacity-70 transition-opacity hover:bg-subtle hover:text-ink hover:opacity-100"
            aria-label={`${$t.closeTab} ${tab.title}`}
            title={$t.closeTab}
          >
            <X size={12} strokeWidth={2} />
          </button>
        </div>
      {/each}

      <button
        type="button"
        onclick={onOpenFiles}
        class="inline-flex h-7 shrink-0 items-center gap-1 rounded-md px-2 text-xs font-medium text-ink-muted transition-colors hover:bg-subtle hover:text-ink"
        title={`${$t.newTabTooltip} (Ctrl+O)`}
        aria-label={$t.openPdf}
      >
        <Plus size={14} strokeWidth={2} />
        <span class="hidden sm:inline">{$t.openPdf}</span>
      </button>
    </div>
  </div>

  <!-- Center: page jump & zoom (only when a document is active) -->
  {#if activeTab}
    <div class="hidden shrink-0 items-center gap-2 lg:flex">
      <div class="flex items-center gap-1 rounded-md border border-line bg-canvas px-1.5 py-0.5 text-xs">
        <input
          type="text"
          inputmode="numeric"
          bind:value={pageInput}
          onblur={commitPageInput}
          onkeydown={handlePageKeydown}
          class="tabular-nums w-9 rounded bg-transparent text-center font-medium text-ink focus:bg-surface focus:outline-none"
          aria-label={$t.pageInputLabel}
        />
        <span class="text-ink-muted">{$t.pageOf}</span>
        <span class="tabular-nums min-w-[1.25rem] text-center text-ink-muted">
          {activeTab.pageCount}
        </span>
      </div>

      <div class="flex items-center gap-0.5 rounded-md border border-line bg-canvas p-0.5">
        <button
          type="button"
          onclick={() => stepZoom(-1)}
          class="inline-flex h-6 w-6 items-center justify-center rounded text-ink-muted transition-colors hover:bg-surface hover:text-ink"
          title={$t.zoomOut}
          aria-label={$t.zoomOut}
        >
          <ZoomOut size={14} strokeWidth={1.75} />
        </button>
        <span class="tabular-nums w-11 text-center text-xs font-medium text-ink">
          {Math.round(activeTab.zoom * 100)}%
        </span>
        <button
          type="button"
          onclick={() => stepZoom(1)}
          class="inline-flex h-6 w-6 items-center justify-center rounded text-ink-muted transition-colors hover:bg-surface hover:text-ink"
          title={$t.zoomIn}
          aria-label={$t.zoomIn}
        >
          <ZoomIn size={14} strokeWidth={1.75} />
        </button>
        <button
          type="button"
          onclick={onFitWidth}
          class="inline-flex h-6 w-6 items-center justify-center rounded text-ink-muted transition-colors hover:bg-surface hover:text-ink"
          title={$t.fitWidth}
          aria-label={$t.fitWidth}
        >
          <Maximize2 size={13} strokeWidth={1.75} />
        </button>
      </div>
    </div>
  {/if}

  <!-- Right: tools, metadata, filter, theme, lang, palette, save -->
  <div class="flex shrink-0 items-center gap-1">
    {#if activeTab}
      <button
        type="button"
        onclick={onOpenTools}
        class="hidden h-7 items-center justify-center rounded-md px-2 text-xs text-ink-muted transition-colors hover:bg-subtle hover:text-ink xl:inline-flex"
        title={$t.tools}
        aria-label={$t.tools}
      >
        <Layers size={15} strokeWidth={1.75} />
      </button>
      <button
        type="button"
        onclick={onOpenMetadata}
        class="hidden h-7 items-center justify-center rounded-md px-2 text-xs text-ink-muted transition-colors hover:bg-subtle hover:text-ink xl:inline-flex"
        title={$t.metadata}
        aria-label={$t.metadata}
      >
        <Info size={15} strokeWidth={1.75} />
      </button>
    {/if}

    <button
      type="button"
      onclick={onCycleFilter}
      class="inline-flex h-7 items-center gap-1 rounded-md px-1.5 text-xs text-ink-muted transition-colors hover:bg-subtle hover:text-ink"
      class:bg-accent-soft={readingFilter !== 'original'}
      class:text-accent={readingFilter !== 'original'}
      title={`${$t.readingFilter}: ${filterLabel(readingFilter)} (Shift+I)`}
      aria-label={`${$t.readingFilter}: ${filterLabel(readingFilter)}`}
    >
      <Eye size={15} strokeWidth={1.75} />
      <span class="hidden text-[11px] font-medium md:inline">
        {readingFilter === 'original'
          ? ''
          : readingFilter === 'sepia'
            ? 'Sepia'
            : 'Invert'}
      </span>
    </button>

    <button
      type="button"
      onclick={onToggleTheme}
      class="inline-flex h-7 w-7 items-center justify-center rounded-md text-ink-muted transition-colors hover:bg-subtle hover:text-ink"
      title={theme === 'dark' ? $t.themeLight : $t.themeDark}
      aria-label={$t.toggleTheme}
    >
      {#if theme === 'dark'}
        <Sun size={15} strokeWidth={1.75} />
      {:else}
        <Moon size={15} strokeWidth={1.75} />
      {/if}
    </button>

    <button
      type="button"
      onclick={toggleLanguage}
      class="inline-flex h-7 items-center justify-center rounded-md px-1.5 text-[11px] font-semibold tracking-wide text-ink-muted transition-colors hover:bg-subtle hover:text-ink"
      title={$t.toggleLang}
      aria-label={$t.toggleLang}
    >
      {$lang.toUpperCase()}
    </button>

    <button
      type="button"
      onclick={onOpenPalette}
      class="inline-flex h-7 items-center gap-1 rounded-md border border-line bg-canvas px-1.5 text-[11px] font-medium text-ink-muted transition-colors hover:border-ink-muted/40 hover:text-ink"
      title={`${$t.commandPalette} (Ctrl+K)`}
      aria-label={$t.commandPalette}
    >
      <Command size={12} strokeWidth={2} />
      <span class="hidden sm:inline">K</span>
    </button>

    {#if activeTab}
      <button
        type="button"
        onclick={onSave}
        disabled={saving}
        class="ml-0.5 inline-flex h-7 shrink-0 items-center gap-1.5 rounded-md bg-accent-solid px-2.5 text-xs font-medium text-accent-ink transition-colors hover:bg-accent-hover disabled:opacity-60"
        title={`${$t.save} (Ctrl+S)`}
      >
        <Save size={13} strokeWidth={2} />
        <span class="hidden sm:inline">{$t.save}</span>
      </button>
    {/if}
  </div>
</header>
