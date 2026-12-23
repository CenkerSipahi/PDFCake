<script lang="ts">
  import { ExternalLink, RefreshCw, X } from 'lucide-svelte';
  import { t } from '../i18n';
  import { checkForUpdates } from '../pdf/bridge';
  import type { UpdateInfo } from '../types';

  interface Props {
    open: boolean;
    onClose: () => void;
  }

  let { open, onClose }: Props = $props();

  let checking = $state(false);
  let info = $state<UpdateInfo | null>(null);

  $effect(() => {
    if (open && !info) {
      void runCheck();
    }
  });

  async function runCheck() {
    checking = true;
    try {
      info = await checkForUpdates();
    } catch (err) {
      info = {
        currentVersion: '0.4.0',
        latestVersion: '0.4.0',
        hasUpdate: false,
        releaseUrl: 'https://github.com/CenkerSipahi/PDFCake/releases',
        releaseNotes: String(err),
      };
    } finally {
      checking = false;
    }
  }
</script>

{#if open}
  <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-4 backdrop-blur-[1px]" role="presentation" onclick={(e) => { if (e.target === e.currentTarget) onClose(); }}>
    <div role="dialog" aria-modal="true" aria-label={$t.updateTitle} class="w-full max-w-[440px] rounded-xl border border-line bg-surface shadow-popover">
      <div class="flex items-center justify-between border-b border-line px-4 py-3">
        <span class="text-sm font-semibold text-ink">{$t.updateTitle}</span>
        <button type="button" onclick={onClose} class="inline-flex h-7 w-7 items-center justify-center rounded-md text-ink-muted hover:bg-subtle hover:text-ink" aria-label={$t.close}><X size={15} /></button>
      </div>
      <div class="space-y-3 p-4 text-xs">
        <div class="grid grid-cols-2 gap-2 rounded-lg border border-line bg-canvas p-3">
          <div><span class="block text-ink-muted">{$t.updateCurrent}</span><strong class="text-sm text-ink">v{info?.currentVersion ?? '0.4.0'}</strong></div>
          <div><span class="block text-ink-muted">{$t.updateLatest}</span><strong class="text-sm text-accent">v{info?.latestVersion ?? '0.4.0'}</strong></div>
        </div>
        {#if info}
          <p class="font-medium text-ink">{info.hasUpdate ? $t.updateAvailable : $t.updateUpToDate}</p>
          {#if info.releaseNotes}
            <p class="max-h-32 overflow-y-auto rounded border border-line bg-canvas p-2.5 text-[11px] text-ink-muted">{info.releaseNotes}</p>
          {/if}
        {/if}
        <div class="flex items-center justify-between pt-1">
          <button type="button" disabled={checking} onclick={() => void runCheck()} class="inline-flex h-8 items-center gap-1.5 rounded-md border border-line bg-canvas px-3 text-ink hover:bg-subtle disabled:opacity-50">
            <RefreshCw size={13} class={checking ? 'animate-spin' : ''} /> {$t.updateCheckBtn}
          </button>
          <a href={info?.releaseUrl ?? 'https://github.com/CenkerSipahi/PDFCake/releases'} target="_blank" rel="noreferrer" class="inline-flex h-8 items-center gap-1.5 rounded-md bg-accent-solid px-3.5 font-medium text-accent-ink hover:bg-accent-hover">
            {$t.updateOpenReleases} <ExternalLink size={12} />
          </a>
        </div>
      </div>
    </div>
  </div>
{/if}
