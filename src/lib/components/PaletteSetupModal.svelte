<script lang="ts">
  import { Check, Moon, Palette, Sun } from 'lucide-svelte';
  import { t } from '../i18n';
  import { PALETTES, type PaletteId } from '../theme';
  import type { ThemeMode } from '../types';

  interface Props {
    open: boolean;
    theme: ThemeMode;
    palette: PaletteId;
    onToggleTheme: () => void;
    onSelectPalette: (id: PaletteId) => void;
    onContinue: () => void;
  }

  let { open, theme, palette, onToggleTheme, onSelectPalette, onContinue }: Props = $props();
</script>

{#if open}
  <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/55 p-4">
    <div
      role="dialog"
      aria-modal="true"
      aria-label={$t.paletteSetupTitle}
      class="max-h-[82vh] w-full max-w-[540px] overflow-y-auto rounded-[4px] border border-line bg-surface p-6 shadow-popover"
    >
      <div class="flex items-center gap-2.5">
        <div class="flex h-8 w-8 items-center justify-center rounded-[2px] bg-accent-soft text-accent">
          <Palette size={17} />
        </div>
        <div>
          <h2 class="text-base font-semibold text-ink">{$t.paletteSetupTitle}</h2>
          <p class="text-xs text-ink-muted">{$t.paletteSetupSubtitle}</p>
        </div>
      </div>

      <div class="mt-4 flex items-center justify-between rounded-[2px] border border-line bg-canvas px-3 py-2 text-xs">
        <span class="font-medium text-ink">{$t.settingsAppearanceTitle}</span>
        <button
          type="button"
          onclick={onToggleTheme}
          class="inline-flex h-7 items-center gap-1.5 rounded-[2px] border border-line bg-surface px-3 font-medium text-ink hover:bg-subtle"
        >
          {#if theme === 'dark'}
            <Sun size={13} /> {$t.themeLight}
          {:else}
            <Moon size={13} /> {$t.themeDark}
          {/if}
        </button>
      </div>

      <div class="mt-3 grid grid-cols-1 gap-2 sm:grid-cols-2">
        {#each PALETTES as pal (pal.id)}
          {@const isSelected = palette === pal.id}
          <button
            type="button"
            onclick={() => onSelectPalette(pal.id)}
            class={[
              'flex flex-col gap-2 rounded-[2px] border p-3 text-left transition-colors',
              isSelected
                ? 'border-accent bg-accent-soft'
                : 'border-line bg-canvas hover:border-ink-muted',
            ].join(' ')}
          >
            <div class="flex items-center justify-between">
              <span class="text-xs font-semibold text-ink">{pal.name}</span>
              {#if isSelected}
                <Check size={14} class="text-ink" />
              {/if}
            </div>
            <div class="flex items-center gap-1.5">
              {#each pal.swatches as hex}
                <span
                  class="h-5 w-8 rounded-[2px] border border-black/15"
                  style={`background:${hex};`}
                ></span>
              {/each}
            </div>
          </button>
        {/each}
      </div>

      <div class="mt-5 flex justify-end">
        <button
          type="button"
          onclick={onContinue}
          class="inline-flex h-9 items-center gap-1.5 rounded-[2px] bg-accent-solid px-5 text-xs font-semibold text-accent-ink hover:bg-accent-hover"
        >
          {$t.langSetupContinue}
        </button>
      </div>
    </div>
  </div>
{/if}
