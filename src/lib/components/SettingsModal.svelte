<script lang="ts">
  import {
    Check,
    Download,
    ExternalLink,
    Keyboard,
    Languages,
    Moon,
    Palette,
    RefreshCw,
    Settings,
    Sparkles,
    Sun,
    Wrench,
    X,
  } from 'lucide-svelte';
  import { applyDownloadedPack, lang, setLanguage, t } from '../i18n';
  import { checkForUpdates, downloadAndInstallUpdate, downloadLanguagePack, isTauri, listInstalledLanguages, openExternalUrl } from '../pdf/bridge';
  import { PALETTES, type PaletteId } from '../theme';
  import type { Language, ThemeMode, UpdateInfo } from '../types';
  import ChangelogView from './ChangelogView.svelte';

  interface Props {
    open: boolean;
    theme: ThemeMode;
    palette: PaletteId;
    gapless: boolean;
    onClose: () => void;
    onToggleTheme: () => void;
    onSelectPalette: (id: PaletteId) => void;
    onToggleGapless: () => void;
    onStartTour: () => void;
    onStartToolsTour?: () => void;
    onStatus: (message: string, isError?: boolean) => void;
  }

  let {
    open,
    theme,
    palette,
    gapless,
    onClose,
    onToggleTheme,
    onSelectPalette,
    onToggleGapless,
    onStartTour,
    onStartToolsTour,
    onStatus,
  }: Props = $props();

  type Section = 'general' | 'customization' | 'languages' | 'shortcuts' | 'updates';
  let activeSection = $state<Section>('general');
  let installed = $state<Language[]>(['en']);
  let downloading = $state<Language | null>(null);
  let checking = $state(false);
  let installing = $state(false);
  let updateInfo = $state<UpdateInfo | null>(null);

  const ALL_LANGS: Array<{ code: Language; native: string }> = [
    { code: 'en', native: 'English (EN)' },
    { code: 'tr', native: 'Türkçe (TR)' },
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
      await setLanguage(code);
      installed = Array.from(new Set([...installed, code]));
      onStatus($t.settingsPackError, true);
    } finally {
      downloading = null;
    }
  }

  async function handleCheckUpdates() {
    checking = true;
    try {
      updateInfo = await checkForUpdates();
    } catch (err) {
      updateInfo = {
        currentVersion: '0.6.0',
        latestVersion: '0.6.0',
        hasUpdate: false,
        releaseUrl: 'https://github.com/CenkerSipahi/PDFCake/releases',
        releaseNotes: String(err),
      };
    } finally {
      checking = false;
    }
  }

  async function handleInstallUpdate() {
    if (!updateInfo?.downloadUrl || !updateInfo?.assetName) return;
    installing = true;
    try {
      await downloadAndInstallUpdate(updateInfo.downloadUrl, updateInfo.assetName);
    } catch (err) {
      onStatus(String(err), true);
    } finally {
      installing = false;
    }
  }
</script>

{#if open}
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4"
    role="presentation"
    onclick={(e) => {
      if (e.target === e.currentTarget) onClose();
    }}
  >
    <div
      role="dialog"
      aria-modal="true"
      aria-label={$t.settings}
      class="flex h-[540px] max-h-[90vh] w-full max-w-[780px] flex-col rounded-[4px] border border-line bg-surface shadow-popover"
    >
      <!-- Header -->
      <div class="flex h-11 shrink-0 items-center justify-between border-b border-line px-4">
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

      <!-- Wide Split Body -->
      <div class="flex min-h-0 flex-1">
        <!-- Left Navigation Sidebar -->
        <nav class="flex w-[195px] shrink-0 flex-col gap-1 border-r border-line bg-canvas p-2.5 text-xs">
          <button
            type="button"
            onclick={() => (activeSection = 'general')}
            class={['flex items-center gap-2 rounded-[2px] px-3 py-2 text-left font-medium transition-colors', activeSection === 'general' ? 'bg-accent-solid text-accent-ink' : 'text-ink-muted hover:bg-subtle hover:text-ink'].join(' ')}
          >
            <Settings size={13} /> {$t.generalTab}
          </button>
          <button
            type="button"
            onclick={() => (activeSection = 'customization')}
            class={['flex items-center gap-2 rounded-[2px] px-3 py-2 text-left font-medium transition-colors', activeSection === 'customization' ? 'bg-accent-solid text-accent-ink' : 'text-ink-muted hover:bg-subtle hover:text-ink'].join(' ')}
          >
            <Palette size={13} /> {$t.customizationTab}
          </button>
          <button
            type="button"
            onclick={() => (activeSection = 'languages')}
            class={['flex items-center gap-2 rounded-[2px] px-3 py-2 text-left font-medium transition-colors', activeSection === 'languages' ? 'bg-accent-solid text-accent-ink' : 'text-ink-muted hover:bg-subtle hover:text-ink'].join(' ')}
          >
            <Languages size={13} /> {$t.languageTab}
          </button>
          <button
            type="button"
            onclick={() => (activeSection = 'shortcuts')}
            class={['flex items-center gap-2 rounded-[2px] px-3 py-2 text-left font-medium transition-colors', activeSection === 'shortcuts' ? 'bg-accent-solid text-accent-ink' : 'text-ink-muted hover:bg-subtle hover:text-ink'].join(' ')}
          >
            <Keyboard size={13} /> {$t.shortcutsTab}
          </button>
          <button
            type="button"
            onclick={() => {
              activeSection = 'updates';
              if (!updateInfo) void handleCheckUpdates();
            }}
            class={['flex items-center gap-2 rounded-[2px] px-3 py-2 text-left font-medium transition-colors', activeSection === 'updates' ? 'bg-accent-solid text-accent-ink' : 'text-ink-muted hover:bg-subtle hover:text-ink'].join(' ')}
          >
            <RefreshCw size={13} /> {$t.updatesTab}
          </button>
        </nav>

        <!-- Right Content Panel -->
        <div class="min-h-0 flex-1 overflow-y-auto p-5 text-xs">
          {#if activeSection === 'general'}
            <h3 class="text-sm font-semibold text-ink">{$t.generalTab}</h3>
            <div class="mt-4 space-y-3">
              <label class="flex items-center justify-between border border-line bg-canvas px-3 py-2.5">
                <span class="font-medium text-ink">{$t.gaplessMode}</span>
                <input type="checkbox" checked={gapless} onchange={onToggleGapless} class="h-4 w-4 accent-[rgb(var(--color-accent))]" />
              </label>

              <div class="flex items-center justify-between border border-line bg-canvas px-3 py-2.5">
                <span class="font-medium text-ink">{$t.settingsWalkthroughTitle}</span>
                <button
                  type="button"
                  onclick={() => {
                    onClose();
                    onStartTour();
                  }}
                  class="inline-flex h-7 items-center gap-1.5 rounded-[2px] border border-line bg-surface px-3 font-medium text-ink hover:bg-subtle"
                >
                  <Sparkles size={13} class="text-accent" />
                  {$t.guidedTour}
                </button>
              </div>

              {#if onStartToolsTour}
                <div class="flex items-center justify-between border border-line bg-canvas px-3 py-2.5">
                  <span class="font-medium text-ink">{$t.toolsTourTitle}</span>
                  <button
                    type="button"
                    onclick={() => {
                      onClose();
                      onStartToolsTour();
                    }}
                    class="inline-flex h-7 items-center gap-1.5 rounded-[2px] border border-line bg-surface px-3 font-medium text-ink hover:bg-subtle"
                  >
                    <Wrench size={13} class="text-accent" />
                    {$t.toolsTourBtn}
                  </button>
                </div>
              {/if}
            </div>
          {:else if activeSection === 'customization'}
            <h3 class="text-sm font-semibold text-ink">{$t.customizationTab}</h3>

            <div class="mt-4 flex items-center justify-between border border-line bg-canvas px-3 py-2.5">
              <span class="font-medium text-ink">{$t.settingsAppearanceTitle}</span>
              <button
                type="button"
                onclick={onToggleTheme}
                class="inline-flex h-7 items-center gap-1.5 rounded-[2px] border border-line bg-surface px-3 font-medium text-ink hover:bg-subtle"
              >
                {#if theme === 'dark'}<Sun size={13} /> {$t.themeLight}{:else}<Moon size={13} /> {$t.themeDark}{/if}
              </button>
            </div>

            <div class="mt-5">
              <h4 class="mb-2.5 text-[11px] font-semibold uppercase tracking-wide text-ink-muted">
                {$t.palettesLabel}
              </h4>
              <div class="grid grid-cols-1 gap-2 sm:grid-cols-2">
                {#each PALETTES as pal (pal.id)}
                  {@const isSelected = palette === pal.id}
                  <button
                    type="button"
                    onclick={() => onSelectPalette(pal.id)}
                    class={[
                      'flex flex-col gap-2 border p-3 text-left transition-colors',
                      isSelected ? 'border-accent bg-accent-soft' : 'border-line bg-canvas hover:border-ink-muted',
                    ].join(' ')}
                  >
                    <div class="flex items-center justify-between">
                      <span class="font-semibold text-ink">{pal.name}</span>
                      {#if isSelected}
                        <Check size={13} class="text-accent" />
                      {/if}
                    </div>
                    <div class="flex items-center gap-1.5">
                      {#each pal.swatches as hex}
                        <span
                          class="h-6 w-8 border border-line"
                          style={`background: ${hex};`}
                          title={hex}
                        ></span>
                      {/each}
                    </div>
                  </button>
                {/each}
              </div>
            </div>
          {:else if activeSection === 'languages'}
            <h3 class="text-sm font-semibold text-ink">{$t.settingsLanguageTitle}</h3>
            <p class="mt-1 text-[11px] leading-relaxed text-ink-muted">{$t.settingsLanguageDesc}</p>
            <div class="mt-4 space-y-2">
              {#each ALL_LANGS as item (item.code)}
                {@const isActive = $lang === item.code}
                {@const isInstalled = installed.includes(item.code)}
                <div class="flex items-center justify-between border border-line bg-canvas px-3 py-2.5">
                  <div>
                    <span class="font-medium text-ink">{item.native}</span>
                    {#if isActive}
                      <span class="ml-2 inline-flex items-center gap-0.5 bg-accent-soft px-1.5 py-0.5 text-[10px] font-semibold text-accent">
                        <Check size={10} /> {$t.settingsCurrentLang}
                      </span>
                    {:else if isInstalled}
                      <span class="ml-2 bg-subtle px-1.5 py-0.5 text-[10px] text-ink-muted">{$t.settingsInstalled}</span>
                    {/if}
                  </div>
                  {#if !isActive}
                    <div class="flex items-center gap-1.5">
                      {#if isInstalled}
                        <button
                          type="button"
                          onclick={() => void setLanguage(item.code)}
                          class="inline-flex h-7 items-center rounded-[2px] border border-line bg-surface px-2.5 font-medium text-ink hover:bg-subtle"
                        >
                          {$t.settingsUseLang}
                        </button>
                      {/if}
                      <button
                        type="button"
                        disabled={downloading !== null}
                        onclick={() => void handleDownloadAndActivate(item.code)}
                        class="inline-flex h-7 items-center gap-1 rounded-[2px] bg-accent-solid px-2.5 font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50"
                      >
                        <Download size={11} />
                        {downloading === item.code ? $t.settingsDownloading : $t.settingsDownloadPack}
                      </button>
                    </div>
                  {/if}
                </div>
              {/each}
            </div>
          {:else if activeSection === 'shortcuts'}
            <h3 class="text-sm font-semibold text-ink">{$t.shortcutsTab}</h3>
            <div class="mt-4 divide-y divide-line border border-line bg-canvas">
              {#each [
                ['Ctrl + O', $t.shortcutOpen],
                ['Ctrl + S', $t.save],
                ['Ctrl + P', $t.print],
                ['Ctrl + Z / Y', `${$t.undoBtn} / ${$t.redoBtn}`],
                ['Ctrl + B', $t.shortcutSidebar],
                ['Ctrl + F', $t.shortcutSearch],
                ['Ctrl + T', $t.findTools],
                ['Ctrl + K', $t.shortcutPalette],
                ['← / →', 'Previous / Next page (Single page)'],
                ['F12 / ⌘L', $t.presentationMode],
                ['Ctrl + Wheel', 'Zoom in / out'],
              ] as [keys, label]}
                <div class="flex items-center justify-between px-3 py-2">
                  <span class="text-ink-muted">{label}</span>
                  <kbd class="rounded-[2px] border border-line bg-surface px-2 py-0.5 font-mono text-[10px] text-ink">{keys}</kbd>
                </div>
              {/each}
            </div>
          {:else}
            <h3 class="text-sm font-semibold text-ink">{$t.updatesTab}</h3>
            <div class="mt-4 grid grid-cols-2 gap-2 border border-line bg-canvas p-3">
              <div><span class="block text-ink-muted">{$t.updateCurrent}</span><strong class="text-sm text-ink">v{updateInfo?.currentVersion ?? '0.6.0'}</strong></div>
              <div><span class="block text-ink-muted">{$t.updateLatest}</span><strong class="text-sm text-accent">v{updateInfo?.latestVersion ?? '0.6.0'}</strong></div>
            </div>
            {#if updateInfo}
              <p class="mt-3 font-medium text-ink">{updateInfo.hasUpdate ? $t.updateAvailable : $t.updateUpToDate}</p>
            {/if}
            <div class="mt-3 max-h-56 overflow-y-auto pr-1">
              <ChangelogView maxEntries={3} />
            </div>
            <div class="mt-4 flex flex-wrap items-center gap-2">
              <button
                type="button"
                disabled={checking || installing}
                onclick={() => void handleCheckUpdates()}
                class="inline-flex h-8 items-center gap-1.5 rounded-[2px] border border-line bg-canvas px-3 text-ink hover:bg-subtle disabled:opacity-50"
              >
                <RefreshCw size={13} class={checking ? 'animate-spin' : ''} /> {$t.updateCheckBtn}
              </button>
              {#if updateInfo?.hasUpdate && updateInfo?.downloadUrl && isTauri()}
                <button
                  type="button"
                  disabled={installing}
                  onclick={() => void handleInstallUpdate()}
                  class="inline-flex h-8 items-center gap-1.5 rounded-[2px] bg-accent-solid px-3 font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50"
                >
                  <Download size={12} class={installing ? 'animate-bounce' : ''} />
                  {installing ? $t.updateDownloading : $t.updateDownloadInstall}
                </button>
              {/if}
              <a
                href={updateInfo?.releaseUrl ?? 'https://github.com/CenkerSipahi/PDFCake/releases'}
                onclick={(e) => {
                  e.preventDefault();
                  void openExternalUrl(updateInfo?.releaseUrl ?? 'https://github.com/CenkerSipahi/PDFCake/releases');
                }}
                class="inline-flex h-8 items-center gap-1.5 rounded-[2px] border border-line bg-canvas px-3 font-medium text-ink hover:bg-subtle"
              >
                {$t.updateOpenReleases} <ExternalLink size={12} />
              </a>
            </div>
          {/if}
        </div>
      </div>

      <!-- Footer with Copyright -->
      <div class="flex h-10 shrink-0 items-center justify-between border-t border-line bg-canvas px-4 text-[11px] text-ink-muted">
        <span>© 2026 <a href="https://github.com/CenkerSipahi/" onclick={(e) => { e.preventDefault(); void openExternalUrl('https://github.com/CenkerSipahi/'); }} class="underline hover:opacity-80">Cenker Sipahi</a> · PDFCake</span>
        <button
          type="button"
          onclick={onClose}
          class="h-7 rounded-[2px] border border-line bg-surface px-3 font-medium text-ink hover:bg-subtle"
        >
          {$t.close}
        </button>
      </div>
    </div>
  </div>
{/if}
