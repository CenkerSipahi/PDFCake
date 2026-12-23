<script lang="ts">
  import { Languages } from 'lucide-svelte';
  import type { Language } from '../types';

  interface Props {
    open: boolean;
    onSelect: (choice: Language) => void;
  }

  let { open, onSelect }: Props = $props();
  let selected = $state<Language>('en');
</script>

{#if open}
  <div
    class="fixed inset-0 z-[70] flex items-center justify-center bg-black/55 p-4 backdrop-blur-[2px]"
    role="dialog"
    aria-modal="true"
    aria-label="Choose your language / Dilinizi seçin"
  >
    <div class="w-full max-w-[440px] rounded-2xl border border-line bg-surface p-6 shadow-popover">
      <div class="flex items-center gap-3">
        <img src="/brand/logo-mark.svg" alt="PDFCake" class="h-10 w-10 shrink-0" draggable="false" />
        <div>
          <h2 class="text-base font-semibold text-ink">Choose your language · Dilinizi seçin</h2>
          <p class="mt-0.5 text-xs text-ink-muted">
            Only the selected language pack is loaded into memory.
          </p>
        </div>
      </div>

      <div class="mt-5 grid grid-cols-2 gap-3">
        <button
          type="button"
          onclick={() => (selected = 'en')}
          class={[
            'flex flex-col items-start rounded-xl border p-3.5 text-left transition-colors',
            selected === 'en'
              ? 'border-accent bg-accent-soft text-ink'
              : 'border-line bg-canvas text-ink-muted hover:border-ink-muted/60 hover:text-ink',
          ].join(' ')}
        >
          <span class="flex items-center gap-1.5 text-sm font-semibold text-ink">
            <Languages size={14} class="text-accent" />
            English
          </span>
          <span class="mt-1 text-[11px] text-ink-muted">EN language pack</span>
        </button>

        <button
          type="button"
          onclick={() => (selected = 'tr')}
          class={[
            'flex flex-col items-start rounded-xl border p-3.5 text-left transition-colors',
            selected === 'tr'
              ? 'border-accent bg-accent-soft text-ink'
              : 'border-line bg-canvas text-ink-muted hover:border-ink-muted/60 hover:text-ink',
          ].join(' ')}
        >
          <span class="flex items-center gap-1.5 text-sm font-semibold text-ink">
            <Languages size={14} class="text-accent" />
            Türkçe
          </span>
          <span class="mt-1 text-[11px] text-ink-muted">TR dil paketi</span>
        </button>
      </div>

      <button
        type="button"
        onclick={() => onSelect(selected)}
        class="mt-5 inline-flex h-9 w-full items-center justify-center rounded-lg bg-accent-solid text-sm font-medium text-accent-ink transition-colors hover:bg-accent-hover"
      >
        {selected === 'tr' ? 'Devam et' : 'Continue'}
      </button>
    </div>
  </div>
{/if}
