<script lang="ts">
  import { BellRing, Download, ExternalLink } from 'lucide-svelte';
  import { t } from '../i18n';
  import { downloadAndInstallUpdate, isTauri, openExternalUrl } from '../pdf/bridge';
  import type { UpdateInfo } from '../types';
  import ChangelogView from './ChangelogView.svelte';

  interface Props {
    open: boolean;
    info: UpdateInfo | null;
    onRemindLater: () => void;
    onDontRemind: () => void;
    onClose: () => void;
  }

  let { open, info, onRemindLater, onDontRemind, onClose }: Props = $props();
  let installing = $state(false);
  let errorMsg = $state('');

  async function handleInstall() {
    if (!info) return;
    if (isTauri() && info.downloadUrl && info.assetName) {
      installing = true;
      errorMsg = '';
      try {
        await downloadAndInstallUpdate(info.downloadUrl, info.assetName);
      } catch (err) {
        errorMsg = String(err);
      } finally {
        installing = false;
      }
      return;
    }
    void openExternalUrl(info.releaseUrl || 'https://github.com/CenkerSipahi/PDFCake/releases');
    onClose();
  }
</script>

{#if open && info}
  <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/55 p-4">
    <div
      role="dialog"
      aria-modal="true"
      aria-label={$t.updateNoticeTitle}
      class="w-full max-w-[500px] overflow-hidden rounded-[4px] border border-line bg-surface shadow-popover"
    >
      <div class="flex items-center gap-2.5 border-b border-line bg-canvas px-5 py-3.5">
        <div class="flex h-8 w-8 items-center justify-center rounded-[2px] bg-accent-soft text-accent">
          <BellRing size={16} />
        </div>
        <div>
          <h2 class="text-sm font-semibold text-ink">{$t.updateNoticeTitle}</h2>
          <p class="text-[11px] text-ink-muted">
            v{info.currentVersion} → <strong class="text-accent">v{info.latestVersion}</strong>
          </p>
        </div>
      </div>

      <div class="min-h-[120px] max-h-72 overflow-y-auto p-4">
        <ChangelogView
          highlightVersion={info.latestVersion}
          maxEntries={1}
          fallbackNotes={info.releaseNotes}
        />
        {#if errorMsg}
          <p class="mt-2 rounded-[2px] border border-accent/50 bg-accent-soft p-2 text-[11px] text-ink">{errorMsg}</p>
        {/if}
      </div>

      <div class="flex flex-wrap items-center justify-between gap-2 border-t border-line bg-canvas px-4 py-3">
        <div class="flex items-center gap-2">
          <button
            type="button"
            onclick={onDontRemind}
            class="h-8 rounded-[2px] border border-line bg-surface px-3 text-[11px] font-medium text-ink-muted hover:bg-subtle hover:text-ink"
          >
            {$t.updateDontRemind}
          </button>
          <button
            type="button"
            onclick={onRemindLater}
            class="h-8 rounded-[2px] border border-line bg-surface px-3 text-[11px] font-medium text-ink hover:bg-subtle"
          >
            {$t.updateRemindLater}
          </button>
        </div>
        <button
          type="button"
          disabled={installing}
          onclick={() => void handleInstall()}
          class="inline-flex h-8 items-center gap-1.5 rounded-[2px] bg-accent-solid px-4 text-xs font-semibold text-accent-ink hover:bg-accent-hover disabled:opacity-50"
        >
          {#if isTauri() && info.downloadUrl}
            <Download size={12} class={installing ? 'animate-bounce' : ''} />
            {installing ? $t.updateDownloading : $t.updateInstallNow}
          {:else}
            <ExternalLink size={12} />
            {$t.updateInstallNow}
          {/if}
        </button>
      </div>
    </div>
  </div>
{/if}
