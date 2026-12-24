<script lang="ts">
  import { Settings } from 'lucide-svelte';
  import { t } from '../i18n';

  interface Props {
    open: boolean;
    title?: string;
    body?: string;
    onDismiss: () => void;
  }

  let { open, title, body, onDismiss }: Props = $props();
  let rect = $state<{ top: number; left: number; width: number; height: number } | null>(null);

  function measure() {
    if (!open || typeof window === 'undefined') return;
    const el = document.querySelector('[data-tour="settings-btn"]') as HTMLElement | null;
    if (!el) {
      rect = null;
      return;
    }
    const r = el.getBoundingClientRect();
    rect = {
      top: Math.round(r.top) - 3,
      left: Math.round(r.left) - 3,
      width: Math.round(r.width) + 6,
      height: Math.round(r.height) + 6,
    };
  }

  $effect(() => {
    if (!open) return;
    const id = setTimeout(measure, 40);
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
      <div
        role="dialog"
        aria-modal="true"
        class="fixed w-72 rounded-[4px] border border-line bg-surface p-4 shadow-popover"
        style={`top:${rect.top + rect.height + 12}px; left:${Math.max(12, Math.min(window.innerWidth - 300, rect.left + rect.width - 288))}px;`}
      >
        <div class="flex items-center gap-2 text-xs font-semibold text-ink">
          <Settings size={14} class="text-accent" />
          <span>{title ?? $t.settingsHintTitle}</span>
        </div>
        <p class="mt-1.5 text-[11px] leading-relaxed text-ink-muted">{body ?? $t.settingsHintBody}</p>
        <div class="mt-3 flex justify-end">
          <button
            type="button"
            onclick={onDismiss}
            class="h-7 rounded-[2px] bg-accent-solid px-3.5 text-[11px] font-semibold text-accent-ink hover:bg-accent-hover"
          >
            {$t.gotItBtn}
          </button>
        </div>
      </div>
    {:else}
      <div class="flex h-full w-full items-center justify-center bg-black/50 p-4">
        <div role="dialog" aria-modal="true" class="w-72 rounded-[4px] border border-line bg-surface p-4 shadow-popover">
          <h3 class="text-xs font-semibold text-ink">{title ?? $t.settingsHintTitle}</h3>
          <p class="mt-1.5 text-[11px] text-ink-muted">{body ?? $t.settingsHintBody}</p>
          <div class="mt-3 flex justify-end">
            <button type="button" onclick={onDismiss} class="h-7 rounded-[2px] bg-accent-solid px-3.5 text-[11px] font-semibold text-accent-ink">
              {$t.gotItBtn}
            </button>
          </div>
        </div>
      </div>
    {/if}
  </div>
{/if}
