<script lang="ts">
  import { Download, ExternalLink, RefreshCw, X } from 'lucide-svelte';
  import { t } from '../i18n';
  import { checkForUpdates, downloadAndInstallUpdate, isTauri, openExternalUrl } from '../pdf/bridge';
  import type { UpdateInfo } from '../types';
  import ChangelogView from './ChangelogView.svelte';

  interface Props {
    open: boolean;
    onClose: () => void;
  }

  let { open, onClose }: Props = $props();

  let checking = $state(false);
  let installing = $state(false);
  let installError = $state('');
  let info = $state<UpdateInfo | null>(null);

  $effect(() => {
    if (open && !info) {
      void runCheck();
    }
  });

  async function runCheck() {
    checking = true;
    installError = '';
    try {
      info = await checkForUpdates();
    } catch (err) {
      info = {
        currentVersion: '0.5.8',
        latestVersion: '0.5.8',
        hasUpdate: false,
        releaseUrl: 'https://github.com/CenkerSipahi/PDFCake/releases',
        releaseNotes: String(err),
      };
    } finally {
      checking = false;
    }
  }

  async function runInstall() {
    if (!info?.downloadUrl || !info?.assetName) return;
    installing = true;
    installError = '';
    try {
      await downloadAndInstallUpdate(info.downloadUrl, info.assetName);
    } catch (err) {
      installError = String(err);
    } finally {
      installing = false;
    }
  }
</script>

{#if open}
  <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-4" role="presentation" onclick={(e) => { if (e.target === e.currentTarget) onClose(); }}>
    <div role="dialog" aria-modal="true" aria-label={$t.updateTitle} class="w-full max-w-[500px] rounded-[4px] border border-line bg-surface shadow-popover">
      <div class="flex items-center justify-between border-b border-line px-4 py-3">
        <span class="text-sm font-semibold text-ink">{$t.updateTitle}</span>
        <button type="button" onclick={onClose} class="inline-flex h-7 w-7 items-center justify-center rounded-[2px] text-ink-muted hover:bg-subtle hover:text-ink" aria-label={$t.close}><X size={15} /></button>
      </div>
      <div class="space-y-3 p-4 text-xs">
        <div class="grid grid-cols-2 gap-2 rounded-[2px] border border-line bg-canvas p-3">
          <div><span class="block text-ink-muted">{$t.updateCurrent}</span><strong class="text-sm text-ink">v{info?.currentVersion ?? '0.5.8'}</strong></div>
          <div><span class="block text-ink-muted">{$t.updateLatest}</span><strong class="text-sm text-accent">v{info?.latestVersion ?? '0.5.8'}</strong></div>
        </div>
        {#if info}
          <p class="font-medium text-ink">{info.hasUpdate ? $t.updateAvailable : $t.updateUpToDate}</p>
        {/if}
        <div class="max-h-56 overflow-y-auto pr-1">
          <ChangelogView maxEntries={3} />
        </div>
        {#if installError}
          <p class="rounded-[2px] border border-accent/50 bg-accent-soft p-2 text-[11px] text-ink">{installError}</p>
        {/if}
        <div class="flex flex-wrap items-center justify-between gap-2 pt-1">
          <button type="button" disabled={checking || installing} onclick={() => void runCheck()} class="inline-flex h-8 items-center gap-1.5 rounded-[2px] border border-line bg-canvas px-3 text-ink hover:bg-subtle disabled:opacity-50">
            <RefreshCw size={13} class={checking ? 'animate-spin' : ''} /> {$t.updateCheckBtn}
          </button>
          <div class="flex items-center gap-2">
            {#if info?.hasUpdate && info?.downloadUrl && isTauri()}
              <button
                type="button"
                disabled={installing}
                onclick={() => void runInstall()}
                class="inline-flex h-8 items-center gap-1.5 rounded-[2px] bg-accent-solid px-3.5 font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50"
              >
                <Download size={12} class={installing ? 'animate-bounce' : ''} />
                {installing ? $t.updateDownloading : $t.updateDownloadInstall}
              </button>
            {/if}
            <a
              href={info?.releaseUrl ?? 'https://github.com/CenkerSipahi/PDFCake/releases'}
              onclick={(e) => {
                e.preventDefault();
                void openExternalUrl(info?.releaseUrl ?? 'https://github.com/CenkerSipahi/PDFCake/releases');
              }}
              class="inline-flex h-8 items-center gap-1.5 rounded-[2px] border border-line bg-canvas px-3 font-medium text-ink hover:bg-subtle"
            >
              {$t.updateOpenReleases} <ExternalLink size={12} />
            </a>
          </div>
        </div>
      </div>
    </div>
  </div>
{/if}
