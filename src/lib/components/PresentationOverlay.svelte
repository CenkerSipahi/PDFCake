<script lang="ts">
  import { onMount } from 'svelte';
  import {
    ChevronLeft,
    ChevronRight,
    Eye,
    Maximize2,
    Minimize2,
    ZoomIn,
    ZoomOut,
  } from 'lucide-svelte';
  import { t } from '../i18n';
  import type { ReadingFilter } from '../types';

  interface Props {
    currentPage: number;
    pageCount: number;
    zoom: number;
    readingFilter: ReadingFilter;
    sidebarOpen: boolean;
    shortcutLabel: string;
    onPrevPage: () => void;
    onNextPage: () => void;
    onZoomIn: () => void;
    onZoomOut: () => void;
    onFitPage: () => void;
    onCycleFilter: () => void;
    onExit: () => void;
  }

  let {
    currentPage,
    pageCount,
    zoom,
    readingFilter,
    sidebarOpen,
    shortcutLabel,
    onPrevPage,
    onNextPage,
    onZoomIn,
    onZoomOut,
    onFitPage,
    onCycleFilter,
    onExit,
  }: Props = $props();

  const DURATION_MS = 5000;
  let remainingMs = $state(DURATION_MS);
  let dismissed = $state(false);
  let hovered = $state(false);
  let rafId = 0;

  const activeFilterName = $derived(
    readingFilter === 'sepia'
      ? $t.filterSepia
      : readingFilter === 'soft-invert'
        ? $t.filterSoftInvert
        : $t.filterOriginal,
  );

  const progressPct = $derived(Math.max(0, Math.min(100, (remainingMs / DURATION_MS) * 100)));
  const breadcrumbText = $derived($t.presentationBreadcrumb.replace('{key}', shortcutLabel));

  function dismissBreadcrumb() {
    dismissed = true;
    if (rafId) {
      cancelAnimationFrame(rafId);
      rafId = 0;
    }
  }

  onMount(() => {
    let last = performance.now();
    const tick = (now: number) => {
      if (dismissed) return;
      const dt = Math.min(100, Math.max(0, now - last));
      last = now;
      const rate = hovered ? 3 : 1;
      remainingMs = Math.max(0, remainingMs - dt * rate);
      if (remainingMs <= 0) {
        dismissBreadcrumb();
        return;
      }
      rafId = requestAnimationFrame(tick);
    };

    rafId = requestAnimationFrame(tick);
    return () => {
      if (rafId) {
        cancelAnimationFrame(rafId);
        rafId = 0;
      }
    };
  });
</script>

<!-- Bottom-center Presentation Control Bar (centered over the PDF canvas, shifting right when sidebar is open) -->
<div
  role="toolbar"
  aria-label={$t.presentationMode}
  class={[
    'fixed bottom-4 z-40 flex max-w-[calc(100vw-2rem)] -translate-x-1/2 items-center gap-1 rounded-[2px] border border-line bg-surface/95 px-2 py-1.5 text-xs shadow-popover backdrop-blur-sm',
    sidebarOpen ? 'left-[calc(50%+120px)]' : 'left-1/2',
  ].join(' ')}
>
  <!-- Page Navigation -->
  <button
    type="button"
    disabled={currentPage <= 1}
    onclick={onPrevPage}
    class="inline-flex h-7 w-7 items-center justify-center rounded-[2px] text-ink transition-colors hover:bg-subtle disabled:pointer-events-none disabled:opacity-30"
    title={`${$t.prevPage} (←)`}
    aria-label={$t.prevPage}
  >
    <ChevronLeft size={15} strokeWidth={1.9} />
  </button>
  <span class="tabular-nums min-w-[56px] px-1 text-center font-medium text-ink">
    {currentPage} / {pageCount}
  </span>
  <button
    type="button"
    disabled={currentPage >= pageCount}
    onclick={onNextPage}
    class="inline-flex h-7 w-7 items-center justify-center rounded-[2px] text-ink transition-colors hover:bg-subtle disabled:pointer-events-none disabled:opacity-30"
    title={`${$t.nextPage} (→)`}
    aria-label={$t.nextPage}
  >
    <ChevronRight size={15} strokeWidth={1.9} />
  </button>

  <div class="mx-1 h-4 w-px bg-line"></div>

  <!-- Zoom Controls -->
  <button
    type="button"
    onclick={onZoomOut}
    class="inline-flex h-7 w-7 items-center justify-center rounded-[2px] text-ink transition-colors hover:bg-subtle"
    title={$t.zoomOut}
    aria-label={$t.zoomOut}
  >
    <ZoomOut size={14} strokeWidth={1.8} />
  </button>
  <span class="tabular-nums min-w-[42px] text-center text-[11px] font-medium text-ink-muted">
    {Math.round(zoom * 100)}%
  </span>
  <button
    type="button"
    onclick={onZoomIn}
    class="inline-flex h-7 w-7 items-center justify-center rounded-[2px] text-ink transition-colors hover:bg-subtle"
    title={$t.zoomIn}
    aria-label={$t.zoomIn}
  >
    <ZoomIn size={14} strokeWidth={1.8} />
  </button>
  <button
    type="button"
    onclick={onFitPage}
    class="inline-flex h-7 w-7 items-center justify-center rounded-[2px] text-ink transition-colors hover:bg-subtle"
    title={$t.presentationFitPage}
    aria-label={$t.presentationFitPage}
  >
    <Maximize2 size={14} strokeWidth={1.8} />
  </button>

  <div class="mx-1 h-4 w-px bg-line"></div>

  <!-- Reading Filter Cycle -->
  <button
    type="button"
    onclick={onCycleFilter}
    class={[
      'inline-flex h-7 w-7 items-center justify-center rounded-[2px] transition-colors',
      readingFilter !== 'original'
        ? 'border border-accent bg-accent-soft text-accent'
        : 'text-ink hover:bg-subtle',
    ].join(' ')}
    title={`${$t.readingFilter}: ${activeFilterName} (Shift+I)`}
    aria-label={`${$t.readingFilter}: ${activeFilterName}`}
    aria-pressed={readingFilter !== 'original'}
  >
    <Eye size={14} strokeWidth={1.8} />
  </button>

  <div class="mx-1 h-4 w-px bg-line"></div>

  <!-- Exit Presentation Mode -->
  <button
    type="button"
    onclick={onExit}
    class="inline-flex h-7 items-center gap-1.5 rounded-[2px] border border-line bg-canvas px-2 text-[11px] font-medium text-ink transition-colors hover:bg-subtle"
    title={`${$t.exitPresentation} (ESC / ${shortcutLabel})`}
    aria-label={$t.exitPresentation}
  >
    <Minimize2 size={13} strokeWidth={1.8} />
    <span class="hidden sm:inline">{$t.exitPresentation}</span>
  </button>
</div>

<!-- Bottom-right Timed Exit Breadcrumb (5s, 3× faster on hover, instant dismiss on click; sits above toolbar on <1280px widths) -->
{#if !dismissed}
  <button
    type="button"
    onclick={dismissBreadcrumb}
    onmouseenter={() => (hovered = true)}
    onmouseleave={() => (hovered = false)}
    class="fixed bottom-16 right-4 z-50 w-72 overflow-hidden rounded-[2px] border border-line bg-surface/95 text-left shadow-popover backdrop-blur-sm transition-colors hover:border-accent xl:bottom-4"
    title={$t.presentationDismissHint}
    aria-label={`${breadcrumbText} — ${$t.presentationDismissHint}`}
  >
    <div class="flex items-center justify-between gap-2 px-3 py-2 text-[11px]">
      <span class="leading-snug text-ink">{breadcrumbText}</span>
      <span class="tabular-nums shrink-0 font-mono text-[10px] font-medium text-ink-muted">
        {(remainingMs / 1000).toFixed(1)}s
      </span>
    </div>
    <div class="h-[3px] w-full bg-subtle">
      <div class="h-full bg-accent-solid" style={`width: ${progressPct}%;`}></div>
    </div>
  </button>
{/if}
