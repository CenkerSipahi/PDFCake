<script lang="ts">
  import { Check, Download, Languages, Moon, Settings, Sparkles, Sun, X } from 'lucide-svelte';
  import { applyDownloadedPack, lang, setLanguage, t } from '../i18n';
  import { downloadLanguagePack, listInstalledLanguages } from '../pdf/bridge';
  import type { Language, ThemeMode } from '../types';

  interface Props {
    open: boolean;
    theme: ThemeMode;
    onClose: () => void;
    onToggleTheme: () => void;
    onStartTour: () => void;
    onStatus: (message: string, isError?: boolean) => void;
  }

  let { open, theme, onClose, onToggleTheme, onStartTour, onStatus }: Props = $props();

  let installed = $state<Language[]>(['en']);
  let downloading = $state<Language | null>(null);

  const ALL_LANGS: Array<{ code: Language; label: string; native: string }> = [
    { code: 'en', label: 'English', native: 'English (EN)' },
    { code: 'tr', label: 'Turkish', native: 'Türkçe (TR)' },
  ];

  $effect(() => {
    if (!open) return;
    void listInstalledLanguages().then((list) => {
      const set = new Set<Language>(list);
      set.add($lang);
      installed = Array.from(set);
    });
  });

  async function handleDownloadAndActivate(code: Language) {
    downloading = code;
    try {
      const { pack } = await downloadLanguagePack(code);
      applyDownloadedPack(code, pack);
      installed = Array.from(new Set([...installed, code]));
      onStatus($t.settingsPackLoaded);
    } catch {
      // Graceful fallback if offline or GitHub repository is private
      await setLanguage(code);
      installed = Array.from(new Set([...installed, code]));
      onStatus($t.settingsPackError, true);
    } finally {
      downloading = null;
    }
  }

  async function handleActivate(code: Language) {
    await setLanguage(code);
    onStatus($t.settingsPackLoaded);
  }
</script>

{#if open}
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/45 p-4"
    role="presentation"
    onclick={(e) => {
      if (e.target === e.currentTarget) onClose();
    }}
  >
    <div
      role="dialog"
      aria-modal="true"
      aria-label={$t.settings}
      class="w-full max-w-[480px] rounded-[4px] border border-line bg-surface shadow-popover"
    >
      <div class="flex items-center justify-between border-b border-line px-4 py-3">
        <div class="flex items-center gap-2 text-sm font-semibold text-ink">
          <Settings size={15} class="text-accent" />
          <span>{$t.settings}</span>
        </div>
        <button
          type="button"
          onclick={onClose}
          class="inline-flex h-7 w-7 items-center justify-center rounded-[2px] text-ink-muted hover:bg-subtle hover:text-ink"
          aria-label={$t.close}
        >
          <X size={15} />
        </button>
      </div>

      <div class="space-y-4 p-4 text-xs">
        <!-- Language Pack Manager -->
        <section class="border border-line bg-canvas p-3">
          <h3 class="flex items-center gap-1.5 font-semibold text-ink">
            <Languages size={14} class="text-accent" />
            {$t.settingsLanguageTitle}
          </h3>
          <p class="mt-1 text-[11px] leading-relaxed text-ink-muted">
            {$t.settingsLanguageDesc}
          </p>

          <div class="mt-3 space-y-2">
            {#each ALL_LANGS as item (item.code)}
              {@const isActive = $lang === item.code}
              {@const isInstalled = installed.includes(item.code)}
              <div class="flex items-center justify-between border border-line bg-surface px-3 py-2">
                <div>
                  <span class="font-medium text-ink">{item.native}</span>
                  {#if isActive}
                    <span class="ml-2 inline-flex items-center gap-0.5 bg-accent-soft px-1.5 py-0.5 text-[10px] font-semibold text-accent">
                      <Check size={10} />
                      {$t.settingsCurrentLang}
                    </span>
                  {:else if isInstalled}
                    <span class="ml-2 bg-subtle px-1.5 py-0.5 text-[10px] text-ink-muted">
                      {$t.settingsInstalled}
                    </span>
                  {/if}
                </div>

                {#if !isActive}
                  <div class="flex items-center gap-1.5">
                    {#if isInstalled}
                      <button
                        type="button"
                        onclick={() => void handleActivate(item.code)}
                        class="inline-flex h-7 items-center rounded-[2px] border border-line bg-canvas px-2.5 text-[11px] font-medium text-ink hover:bg-subtle"
                      >
                        {$t.settingsUseLang}
                      </button>
                    {/if}
                    <button
                      type="button"
                      disabled={downloading !== null}
                      onclick={() => void handleDownloadAndActivate(item.code)}
                      class="inline-flex h-7 items-center gap-1 rounded-[2px] bg-accent-solid px-2.5 text-[11px] font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50"
                    >
                      <Download size={11} />
                      {downloading === item.code ? $t.settingsDownloading : $t.settingsDownloadPack}
                    </button>
                  </div>
                {/if}
              </div>
            {/each}
          </div>
        </section>

        <!-- Appearance -->
        <section class="flex items-center justify-between border border-line bg-canvas px-3 py-2.5">
          <span class="font-semibold text-ink">{$t.settingsAppearanceTitle}</span>
          <button
            type="button"
            onclick={onToggleTheme}
            class="inline-flex h-7 items-center gap-1.5 rounded-[2px] border border-line bg-surface px-3 text-xs text-ink hover:bg-subtle"
          >
            {#if theme === 'dark'}<Sun size={13} /> {$t.themeLight}{:else}<Moon size={13} /> {$t.themeDark}{/if}
          </button>
        </section>

        <!-- Guided tour -->
        <section class="flex items-center justify-between border border-line bg-canvas px-3 py-2.5">
          <span class="font-semibold text-ink">{$t.settingsWalkthroughTitle}</span>
          <button
            type="button"
            onclick={() => {
              onClose();
              onStartTour();
            }}
            class="inline-flex h-7 items-center gap-1.5 rounded-[2px] border border-line bg-surface px-3 text-xs text-ink hover:bg-subtle"
          >
            <Sparkles size={13} class="text-accent" />
            {$t.guidedTour}
          </button>
        </section>
      </div>

      <div class="flex justify-end border-t border-line px-4 py-2.5">
        <button
          type="button"
          onclick={onClose}
          class="h-8 rounded-[2px] border border-line px-4 text-xs font-medium text-ink hover:bg-subtle"
        >
          {$t.close}
        </button>
      </div>
    </div>
  </div>
{/if}
