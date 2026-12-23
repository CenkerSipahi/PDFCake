<script lang="ts">
  import { ChevronLeft, ChevronRight, Sparkles, X } from 'lucide-svelte';
  import { t } from '../i18n';

  interface Props {
    open: boolean;
    onFinish: () => void;
  }

  let { open, onFinish }: Props = $props();

  interface TourStep {
    selector: string;
    title: string;
    body: string;
    prefer?: 'bottom' | 'right' | 'left';
  }

  const steps = $derived<TourStep[]>([
    {
      selector: '[data-tour="titlebar-tabs"]',
      title: $t.tourTitlebarTitle,
      body: $t.tourTitlebarBody,
      prefer: 'bottom',
    },
    {
      selector: '[data-tour="ribbon-tools"]',
      title: $t.tourRibbonTitle,
      body: $t.tourRibbonBody,
      prefer: 'bottom',
    },
    {
      selector: '[data-tour="sidebar"]',
      title: $t.tourSidebarTitle,
      body: $t.tourSidebarBody,
      prefer: 'right',
    },
    {
      selector: '[data-tour="left-rail"]',
      title: $t.tourLeftRailTitle,
      body: $t.tourLeftRailBody,
      prefer: 'right',
    },
    {
      selector: '[data-tour="right-rail"]',
      title: $t.tourRightRailTitle,
      body: $t.tourRightRailBody,
      prefer: 'left',
    },
    {
      selector: '[data-tour="command-palette"]',
      title: $t.tourPaletteTitle,
      body: $t.tourPaletteBody,
      prefer: 'bottom',
    },
  ]);

  let stepIndex = $state(0);
  let rect = $state<{ top: number; left: number; width: number; height: number } | null>(null);
  let vw = $state(1280);
  let vh = $state(820);

  const currentStep = $derived(steps[Math.min(stepIndex, steps.length - 1)]);
  const CARD_W = 320;
  const CARD_H = 168;
  const PAD = 6;

  function measureTarget() {
    if (!open || typeof window === 'undefined') return;
    vw = window.innerWidth;
    vh = window.innerHeight;
    const el = document.querySelector(currentStep.selector) as HTMLElement | null;
    if (!el) {
      rect = null;
      return;
    }
    const r = el.getBoundingClientRect();
    if (r.width === 0 || r.height === 0) {
      rect = null;
      return;
    }
    rect = {
      top: Math.max(4, r.top - PAD),
      left: Math.max(4, r.left - PAD),
      width: Math.min(vw - 8, r.width + PAD * 2),
      height: Math.min(vh - 8, r.height + PAD * 2),
    };
  }

  $effect(() => {
    if (open) {
      stepIndex = 0;
    }
  });

  $effect(() => {
    if (!open) return;
    void stepIndex;
    const id = setTimeout(measureTarget, 40);
    window.addEventListener('resize', measureTarget);
    return () => {
      clearTimeout(id);
      window.removeEventListener('resize', measureTarget);
    };
  });

  const cardStyle = $derived.by(() => {
    if (!rect) {
      return `top: ${Math.max(24, (vh - CARD_H) / 2)}px; left: ${Math.max(16, (vw - CARD_W) / 2)}px; width: ${CARD_W}px;`;
    }
    let top = rect.top + rect.height + 14;
    let left = rect.left;
    const prefer = currentStep.prefer ?? 'bottom';

    if (prefer === 'right') {
      left = rect.left + rect.width + 14;
      top = rect.top + 12;
    } else if (prefer === 'left') {
      left = rect.left - CARD_W - 14;
      top = Math.min(vh - CARD_H - 20, Math.max(88, rect.top + 60));
    }

    // Clamp cleanly inside viewport bounds
    if (left + CARD_W > vw - 16) left = vw - CARD_W - 16;
    if (left < 16) left = 16;
    if (top + CARD_H > vh - 16) top = Math.max(16, vh - CARD_H - 16);
    if (top < 16) top = 16;

    return `top: ${Math.round(top)}px; left: ${Math.round(left)}px; width: ${CARD_W}px;`;
  });

  function next() {
    if (stepIndex < steps.length - 1) {
      stepIndex += 1;
    } else {
      onFinish();
    }
  }

  function back() {
    if (stepIndex > 0) stepIndex -= 1;
  }

  function handleKeydown(event: KeyboardEvent) {
    if (!open) return;
    if (event.key === 'Escape') {
      event.preventDefault();
      onFinish();
    } else if (event.key === 'ArrowRight' || event.key === 'Enter') {
      event.preventDefault();
      next();
    } else if (event.key === 'ArrowLeft') {
      event.preventDefault();
      back();
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

{#if open}
  <div class="fixed inset-0 z-[65]" role="dialog" aria-modal="true" aria-label={$t.guidedTour}>
    <!-- Spotlight cutout with bold high-contrast border frame -->
    {#if rect}
      <div
        class="pointer-events-none fixed rounded-none border-[3px] border-[#D95D39] transition-all duration-200"
        style={`top: ${rect.top}px; left: ${rect.left}px; width: ${rect.width}px; height: ${rect.height}px; outline: 2px solid rgba(255, 255, 255, 0.9); outline-offset: 2px; box-shadow: 0 0 0 9999px rgba(15, 17, 22, 0.62);`}
      ></div>
    {:else}
      <div class="fixed inset-0 bg-black/55"></div>
    {/if}

    <!-- Sharp desktop popover card -->
    <div
      class="fixed z-[66] rounded-[4px] border border-line bg-surface p-4 text-ink shadow-popover transition-all duration-200"
      style={cardStyle}
    >
      <div class="flex items-start justify-between gap-2">
        <div class="flex items-center gap-1.5 text-[11px] font-semibold uppercase tracking-wide text-accent">
          <Sparkles size={13} />
          <span>{$t.tourStepCounter} {stepIndex + 1} / {steps.length}</span>
        </div>
        <button
          type="button"
          onclick={onFinish}
          class="inline-flex h-6 w-6 items-center justify-center rounded text-ink-muted hover:bg-subtle hover:text-ink"
          aria-label={$t.tourSkip}
        >
          <X size={14} />
        </button>
      </div>

      <h3 class="mt-2 text-sm font-semibold text-ink">{currentStep.title}</h3>
      <p class="mt-1 text-xs leading-relaxed text-ink-muted">{currentStep.body}</p>

      <div class="mt-4 flex items-center justify-between gap-2">
        <button
          type="button"
          onclick={onFinish}
          class="text-xs font-medium text-ink-muted hover:text-ink"
        >
          {$t.tourSkip}
        </button>

        <div class="flex items-center gap-1.5">
          <button
            type="button"
            disabled={stepIndex === 0}
            onclick={back}
            class="inline-flex h-7 items-center gap-1 rounded-[2px] border border-line px-2.5 text-xs text-ink hover:bg-subtle disabled:opacity-35"
          >
            <ChevronLeft size={13} />
            {$t.tourBack}
          </button>
          <button
            type="button"
            onclick={next}
            class="inline-flex h-7 items-center gap-1 rounded-[2px] bg-accent-solid px-3 text-xs font-medium text-accent-ink hover:bg-accent-hover"
          >
            {stepIndex === steps.length - 1 ? $t.tourFinish : $t.tourNext}
            {#if stepIndex < steps.length - 1}
              <ChevronRight size={13} />
            {/if}
          </button>
        </div>
      </div>
    </div>
  </div>
{/if}
