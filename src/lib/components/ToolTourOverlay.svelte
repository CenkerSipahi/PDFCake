<script lang="ts">
  import { ChevronLeft, ChevronRight, Wrench, X } from 'lucide-svelte';
  import { t } from '../i18n';

  interface Props {
    open: boolean;
    mode: 'organize' | 'full';
    onFinish: () => void;
  }

  let { open, mode, onFinish }: Props = $props();

  interface Step {
    selector: string;
    title: string;
    body: string;
  }

  const allSteps = $derived<Step[]>(
    mode === 'organize'
      ? [
          {
            selector: '[data-tour="sidebar"]',
            title: $t.organizeTourTitle,
            body: $t.organizeTourBody,
          },
        ]
      : [
          {
            selector: '[data-tour="organize-btn"]',
            title: $t.organizeTourTitle,
            body: $t.organizeTourBody,
          },
          {
            selector: '[data-tour="edit-ribbon-btn"]',
            title: $t.toolsTourEditTitle,
            body: $t.toolsTourEditBody,
          },
          {
            selector: '[data-tour="all-tools-btn"]',
            title: $t.toolsTourStudioTitle,
            body: $t.toolsTourStudioBody,
          },
        ],
  );

  let idx = $state(0);
  let rect = $state<{ top: number; left: number; width: number; height: number } | null>(null);

  const step = $derived(allSteps[Math.min(idx, allSteps.length - 1)]);

  function measure() {
    if (!open || typeof window === 'undefined') return;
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
    void idx;
    void mode;
    const id = setTimeout(measure, 45);
    window.addEventListener('resize', measure);
    return () => {
      clearTimeout(id);
      window.removeEventListener('resize', measure);
    };
  });
</script>

{#if open}
  <div class="fixed inset-0 z-50" role="presentation">
    {#if rect}
      <div
        class="pointer-events-none fixed rounded-[2px] border-[3px] border-accent"
        style={`top:${rect.top}px; left:${rect.left}px; width:${rect.width}px; height:${rect.height}px; box-shadow: 0 0 0 9999px rgba(0, 0, 0, 0.55);`}
      ></div>
    {:else}
      <div class="fixed inset-0 bg-black/55"></div>
    {/if}

    <div
      role="dialog"
      aria-modal="true"
      class="fixed w-80 rounded-[4px] border border-line bg-surface p-4 shadow-popover"
      style={rect
        ? `top:${Math.max(16, Math.min(window.innerHeight - 180, rect.top + (rect.height < 140 ? rect.height + 12 : 20)))}px; left:${Math.max(16, Math.min(window.innerWidth - 336, rect.width < 320 && rect.left < 300 ? rect.left + rect.width + 14 : rect.left))}px;`
        : 'top:50%; left:50%; transform:translate(-50%,-50%);'}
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
