<script lang="ts">
  import { ChevronLeft, ChevronRight, Wrench, X } from 'lucide-svelte';
  import { t } from '../i18n';

  interface Props {
    open: boolean;
    mode: 'organize' | 'full';
    onEnsureSidebar?: (wantOpen: boolean) => void;
    onFinish: () => void;
  }

  let { open, mode, onEnsureSidebar, onFinish }: Props = $props();

  interface Step {
    selector: string;
    title: string;
    body: string;
    shortcut?: string;
    needsSidebar?: boolean;
  }

  const allSteps = $derived<Step[]>(
    mode === 'organize'
      ? [
          {
            selector: '[data-tour="sidebar"]',
            title: $t.organizeTourTitle,
            body: $t.organizeTourBody,
            needsSidebar: true,
          },
        ]
      : [
          {
            selector: '[data-tour="organize-btn"]',
            title: $t.organizeTourTitle,
            body: $t.organizeTourBody,
            needsSidebar: true,
          },
          {
            selector: '[data-tour="edit-ribbon-btn"]',
            title: $t.toolsTourEditTitle,
            body: $t.toolsTourEditBody,
            shortcut: 'Ctrl+Z / Y',
          },
          {
            selector: '[data-tour="highlight-tool-btn"]',
            title: $t.toolsTourHighlightTitle,
            body: $t.toolsTourHighlightBody,
          },
          {
            selector: '[data-tour="all-tools-btn"]',
            title: $t.toolsTourStudioTitle,
            body: $t.toolsTourStudioBody,
          },
          {
            selector: '[data-tour="presentation-btn"]',
            title: $t.toolsTourPresentationTitle,
            body: $t.toolsTourPresentationBody,
            shortcut: 'F12 / ⌘L',
          },
          {
            selector: '[data-tour="protect-btn"]',
            title: $t.toolsTourProtectTitle,
            body: $t.toolsTourProtectBody,
          },
          {
            selector: '[data-tour="cert-sign-btn"]',
            title: $t.toolsTourCertTitle,
            body: $t.toolsTourCertBody,
          },
          {
            selector: '[data-tour="compare-batch-btns"]',
            title: $t.toolsTourCompareBatchTitle,
            body: $t.toolsTourCompareBatchBody,
          },
        ],
  );

  let idx = $state(0);
  let rect = $state<{ top: number; left: number; width: number; height: number } | null>(null);
  let vw = $state(1280);
  let vh = $state(820);

  const step = $derived(allSteps[Math.min(idx, allSteps.length - 1)]);
  const CARD_W = 336;
  const CARD_H = 180;

  function measure() {
    if (!open || typeof window === 'undefined') return;
    vw = window.innerWidth;
    vh = window.innerHeight;
    const el = document.querySelector(step.selector) as HTMLElement | null;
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
      top: Math.round(r.top),
      left: Math.round(r.left),
      width: Math.round(r.width),
      height: Math.round(r.height),
    };
  }

  $effect(() => {
    if (open) idx = 0;
  });

  $effect(() => {
    if (!open) return;
    const current = step;
    if (current.needsSidebar && onEnsureSidebar) {
      onEnsureSidebar(true);
    }
    const id = setTimeout(measure, current.needsSidebar ? 90 : 45);
    window.addEventListener('resize', measure);
    return () => {
      clearTimeout(id);
      window.removeEventListener('resize', measure);
    };
  });

  const cardStyle = $derived.by(() => {
    if (!rect) {
      return `top: ${Math.max(24, (vh - CARD_H) / 2)}px; left: ${Math.max(16, (vw - CARD_W) / 2)}px; width: ${CARD_W}px;`;
    }
    let top = rect.height < 140 ? rect.top + rect.height + 12 : Math.max(84, rect.top + 20);
    let left = rect.width < 120 && rect.left < 280 ? rect.left + rect.width + 14 : rect.left;
    if (rect.left > vw - 160) {
      left = rect.left - CARD_W - 14;
      top = Math.max(84, rect.top);
    }
    if (left + CARD_W > vw - 16) left = vw - CARD_W - 16;
    if (left < 16) left = 16;
    if (top + CARD_H > vh - 16) top = Math.max(16, vh - CARD_H - 16);
    if (top < 16) top = 16;
    return `top: ${Math.round(top)}px; left: ${Math.round(left)}px; width: ${CARD_W}px;`;
  });

  function handleKeydown(event: KeyboardEvent) {
    if (!open) return;
    if (event.key === 'Escape') {
      event.preventDefault();
      onFinish();
    } else if (event.key === 'ArrowRight' || event.key === 'Enter') {
      event.preventDefault();
      if (idx < allSteps.length - 1) idx += 1;
      else onFinish();
    } else if (event.key === 'ArrowLeft' && idx > 0) {
      event.preventDefault();
      idx -= 1;
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

{#if open}
  <div class="fixed inset-0 z-50" role="presentation">
    {#if rect}
      <div
        class="pointer-events-none fixed rounded-[2px] border-[3px] border-accent transition-all duration-150"
        style={`top:${rect.top}px; left:${rect.left}px; width:${rect.width}px; height:${rect.height}px; box-shadow: 0 0 0 9999px rgba(0, 0, 0, 0.55);`}
      ></div>
    {:else}
      <div class="fixed inset-0 bg-black/55"></div>
    {/if}

    <div
      role="dialog"
      aria-modal="true"
      class="fixed rounded-[4px] border border-line bg-surface p-4 shadow-popover transition-all duration-150"
      style={cardStyle}
    >
      <div class="flex items-start justify-between gap-2">
        <div class="flex items-center gap-1.5 text-xs font-semibold text-ink">
          <Wrench size={14} class="text-accent" />
          <span>{step.title}</span>
        </div>
        <button type="button" onclick={onFinish} class="text-ink-muted hover:text-ink" aria-label={$t.close}>
          <X size={13} />
        </button>
      </div>
      {#if step.shortcut}
        <kbd class="mt-1.5 inline-block rounded-[2px] border border-line bg-canvas px-1.5 py-0.5 font-mono text-[10px] font-semibold text-accent">
          {step.shortcut}
        </kbd>
      {/if}
      <p class="mt-2 text-[11px] leading-relaxed text-ink-muted">{step.body}</p>
      <div class="mt-3 flex items-center justify-between">
        <span class="tabular-nums text-[10px] text-ink-muted">{idx + 1} / {allSteps.length}</span>
        <div class="flex items-center gap-1.5">
          {#if idx > 0}
            <button
              type="button"
              onclick={() => (idx -= 1)}
              class="inline-flex h-7 items-center gap-0.5 rounded-[2px] border border-line bg-canvas px-2 text-[11px] text-ink hover:bg-subtle"
            >
              <ChevronLeft size={12} /> {$t.tourBack}
            </button>
          {/if}
          {#if idx < allSteps.length - 1}
            <button
              type="button"
              onclick={() => (idx += 1)}
              class="inline-flex h-7 items-center gap-0.5 rounded-[2px] bg-accent-solid px-3 text-[11px] font-semibold text-accent-ink hover:bg-accent-hover"
            >
              {$t.tourNext} <ChevronRight size={12} />
            </button>
          {:else}
            <button
              type="button"
              onclick={onFinish}
              class="h-7 rounded-[2px] bg-accent-solid px-3 text-[11px] font-semibold text-accent-ink hover:bg-accent-hover"
            >
              {$t.gotItBtn}
            </button>
          {/if}
        </div>
      </div>
    </div>
  </div>
{/if}
