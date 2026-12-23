<script lang="ts">
  import { Copy, Eraser, Lock, ScanText, Shield, Unlock, X } from 'lucide-svelte';
  import { t } from '../i18n';
  import { decryptPdf, encryptPdf, isTauri, runPageOcr } from '../pdf/bridge';
  import { renderPageToPngBytes, type LoadedPdfDocument } from '../pdf/viewerEngine';
  import type { PdfTab } from '../types';

  export type ProtectTab = 'encrypt' | 'redact' | 'ocr';

  interface Props {
    open: boolean;
    initialTab: ProtectTab;
    activeTab: PdfTab | null;
    pdfDoc: LoadedPdfDocument | null;
    onClose: () => void;
    onApplyRedactions: () => Promise<void>;
    onBytesUpdated: (tabId: string, nextBytes: Uint8Array) => void;
    onStatus: (message: string, isError?: boolean) => void;
  }

  let {
    open,
    initialTab,
    activeTab,
    pdfDoc,
    onClose,
    onApplyRedactions,
    onBytesUpdated,
    onStatus,
  }: Props = $props();

  let currentTab = $state<ProtectTab>('encrypt');
  let userPassword = $state('');
  let ownerPassword = $state('');
  let decryptPassword = $state('');
  let working = $state(false);

  // OCR state
  let ocrLang = $state<'tur+eng' | 'tur' | 'eng'>('tur+eng');
  let ocrPage = $state(1);
  let ocrText = $state('');
  let ocrEngine = $state('');

  $effect(() => {
    if (open) {
      currentTab = initialTab;
      ocrPage = activeTab?.currentPage ?? 1;
      ocrText = '';
      ocrEngine = '';
    }
  });

  const queuedRedactions = $derived(
    activeTab ? activeTab.annotations.filter((a) => a.type === 'redact').length : 0,
  );

  async function handleEncrypt() {
    if (!activeTab || !isTauri() || !activeTab.filePath) {
      onStatus($t.encryptDesktopOnly, true);
      return;
    }
    if (!userPassword.trim()) {
      onStatus($t.errorEncrypt, true);
      return;
    }
    working = true;
    try {
      const { save } = await import('@tauri-apps/plugin-dialog');
      const suggested = activeTab.title.replace(/\.pdf$/i, '') + '-encrypted.pdf';
      const outPath = await save({
        defaultPath: suggested,
        filters: [{ name: 'PDF', extensions: ['pdf'] }],
      });
      if (!outPath) return;
      await encryptPdf(activeTab.filePath, outPath, userPassword, ownerPassword);
      userPassword = '';
      ownerPassword = '';
      onStatus($t.statusEncrypted, false);
    } catch {
      onStatus($t.errorEncrypt, true);
    } finally {
      working = false;
    }
  }

  async function handleDecrypt() {
    if (!activeTab || !isTauri() || !activeTab.filePath) {
      onStatus($t.encryptDesktopOnly, true);
      return;
    }
    working = true;
    try {
      const { save } = await import('@tauri-apps/plugin-dialog');
      const suggested = activeTab.title.replace(/\.pdf$/i, '') + '-decrypted.pdf';
      const outPath = await save({
        defaultPath: suggested,
        filters: [{ name: 'PDF', extensions: ['pdf'] }],
      });
      if (!outPath) return;
      const bytes = await decryptPdf(activeTab.filePath, outPath, decryptPassword);
      decryptPassword = '';
      onBytesUpdated(activeTab.id, bytes);
      onStatus($t.statusDecrypted, false);
    } catch {
      onStatus($t.errorDecrypt, true);
    } finally {
      working = false;
    }
  }

  async function handleRedactNow() {
    if (!activeTab || queuedRedactions === 0) return;
    working = true;
    try {
      await onApplyRedactions();
      onClose();
    } finally {
      working = false;
    }
  }

  async function handleRunOcr() {
    if (!activeTab || !pdfDoc) return;
    const targetPage = Math.min(Math.max(1, ocrPage), activeTab.pageCount);
    working = true;
    ocrText = '';
    ocrEngine = '';
    try {
      const pngBytes = await renderPageToPngBytes(
        pdfDoc,
        targetPage,
        2,
        activeTab.rotationByPage[targetPage] ?? 0,
      );
      const res = await runPageOcr(pngBytes, ocrLang);
      ocrText = res.text;
      ocrEngine = res.engine;
    } catch {
      onStatus($t.errorOcr, true);
    } finally {
      working = false;
    }
  }

  async function handleCopyOcr() {
    if (!ocrText) return;
    try {
      await navigator.clipboard.writeText(ocrText);
      onStatus($t.ocrCopied, false);
    } catch {
      // ignore clipboard errors
    }
  }

  async function handleEmbedOcr() {
    if (!activeTab || !ocrText.trim()) return;
    working = true;
    try {
      const { embedOcrTextLayer } = await import('../pdf/webOps');
      const next = await embedOcrTextLayer(activeTab.bytes, ocrPage, ocrText);
      onBytesUpdated(activeTab.id, next);
      onStatus($t.statusOcrEmbedded, false);
    } catch {
      onStatus($t.errorOcr, true);
    } finally {
      working = false;
    }
  }
</script>

{#if open}
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-4 backdrop-blur-[1px]"
    role="presentation"
    onclick={(e) => {
      if (e.target === e.currentTarget) onClose();
    }}
  >
    <div
      role="dialog"
      aria-modal="true"
      aria-label={$t.protectTitle}
      class="w-full max-w-[580px] rounded-xl border border-line bg-surface shadow-popover"
    >
      <div class="flex items-center justify-between border-b border-line px-4 py-3">
        <div class="flex items-center gap-2 text-sm font-semibold text-ink">
          <Shield size={16} class="text-accent" />
          <span>{$t.protectTitle}</span>
        </div>
        <button
          type="button"
          onclick={onClose}
          class="inline-flex h-7 w-7 items-center justify-center rounded-md text-ink-muted hover:bg-subtle hover:text-ink"
          aria-label={$t.close}
        >
          <X size={15} />
        </button>
      </div>

      <div class="flex border-b border-line px-4 pt-2 text-xs">
        <button
          type="button"
          onclick={() => (currentTab = 'encrypt')}
          class={[
            'flex items-center gap-1.5 border-b-2 px-3 pb-2 font-medium transition-colors',
            currentTab === 'encrypt' ? 'border-accent text-ink' : 'border-transparent text-ink-muted hover:text-ink',
          ].join(' ')}
        >
          <Lock size={13} /> {$t.tabEncrypt}
        </button>
        <button
          type="button"
          onclick={() => (currentTab = 'redact')}
          class={[
            'flex items-center gap-1.5 border-b-2 px-3 pb-2 font-medium transition-colors',
            currentTab === 'redact' ? 'border-accent text-ink' : 'border-transparent text-ink-muted hover:text-ink',
          ].join(' ')}
        >
          <Eraser size={13} /> {$t.tabRedact}
        </button>
        <button
          type="button"
          onclick={() => (currentTab = 'ocr')}
          class={[
            'flex items-center gap-1.5 border-b-2 px-3 pb-2 font-medium transition-colors',
            currentTab === 'ocr' ? 'border-accent text-ink' : 'border-transparent text-ink-muted hover:text-ink',
          ].join(' ')}
        >
          <ScanText size={13} /> {$t.tabOcr}
        </button>
      </div>

      <div class="space-y-4 p-4 text-xs">
        {#if currentTab === 'encrypt'}
          <p class="leading-relaxed text-ink-muted">{$t.encryptDescription}</p>
          {#if !isTauri() || !activeTab?.filePath}
            <div class="rounded-lg border border-line bg-canvas px-3 py-2 text-ink-muted">
              {$t.encryptDesktopOnly}
            </div>
          {/if}

          <div class="space-y-2 rounded-lg border border-line bg-canvas p-3">
            <label class="block font-medium text-ink">
              {$t.userPasswordLabel}
              <input
                type="password"
                bind:value={userPassword}
                placeholder={$t.passwordPlaceholder}
                class="mt-1 w-full rounded-md border border-line bg-surface px-2.5 py-1.5 text-ink focus:border-accent focus:outline-none"
              />
            </label>
            <label class="block font-medium text-ink">
              {$t.ownerPasswordLabel}
              <input
                type="password"
                bind:value={ownerPassword}
                placeholder={$t.passwordPlaceholder}
                class="mt-1 w-full rounded-md border border-line bg-surface px-2.5 py-1.5 text-ink focus:border-accent focus:outline-none"
              />
            </label>
            <button
              type="button"
              disabled={working || !userPassword.trim() || !activeTab?.filePath}
              onclick={() => void handleEncrypt()}
              class="inline-flex h-8 items-center gap-1.5 rounded-md bg-accent-solid px-3.5 font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50"
            >
              <Lock size={13} /> {$t.encryptButton}
            </button>
          </div>

          <div class="space-y-2 rounded-lg border border-line bg-canvas p-3">
            <label class="block font-medium text-ink">
              {$t.decryptPasswordLabel}
              <input
                type="password"
                bind:value={decryptPassword}
                placeholder={$t.passwordPlaceholder}
                class="mt-1 w-full rounded-md border border-line bg-surface px-2.5 py-1.5 text-ink focus:border-accent focus:outline-none"
              />
            </label>
            <button
              type="button"
              disabled={working || !activeTab?.filePath}
              onclick={() => void handleDecrypt()}
              class="inline-flex h-8 items-center gap-1.5 rounded-md border border-line bg-surface px-3.5 font-medium text-ink hover:bg-subtle disabled:opacity-50"
            >
              <Unlock size={13} /> {$t.decryptButton}
            </button>
          </div>
        {:else if currentTab === 'redact'}
          <p class="leading-relaxed text-ink-muted">{$t.redactDescription}</p>
          <div class="flex items-center justify-between rounded-lg border border-line bg-canvas px-3 py-3">
            <span class="font-medium text-ink">{$t.redactCountLabel}</span>
            <span class="tabular-nums rounded-full bg-accent-soft px-2.5 py-0.5 font-semibold text-accent">
              {queuedRedactions}
            </span>
          </div>
          {#if queuedRedactions === 0}
            <p class="text-ink-muted">{$t.redactNoMarks}</p>
          {/if}
          <button
            type="button"
            disabled={working || queuedRedactions === 0}
            onclick={() => void handleRedactNow()}
            class="inline-flex h-8 items-center gap-1.5 rounded-md bg-accent-solid px-4 font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50"
          >
            <Eraser size={13} /> {$t.redactApplyButton}
          </button>
        {:else}
          <p class="leading-relaxed text-ink-muted">{$t.ocrDescription}</p>
          <div class="grid grid-cols-2 gap-3">
            <label class="block font-medium text-ink">
              {$t.ocrLangLabel}
              <select
                bind:value={ocrLang}
                class="mt-1 w-full rounded-md border border-line bg-canvas px-2.5 py-1.5 text-ink focus:border-accent focus:outline-none"
              >
                <option value="tur+eng">Türkçe + English (tur+eng)</option>
                <option value="tur">Türkçe (tur)</option>
                <option value="eng">English (eng)</option>
              </select>
            </label>
            <label class="block font-medium text-ink">
              {$t.ocrPageLabel}
              <input
                type="number"
                min="1"
                max={activeTab?.pageCount ?? 1}
                bind:value={ocrPage}
                class="mt-1 w-full rounded-md border border-line bg-canvas px-2.5 py-1.5 text-ink focus:border-accent focus:outline-none"
              />
            </label>
          </div>
          <div class="flex items-center gap-2">
            <button
              type="button"
              disabled={working || !activeTab || !pdfDoc}
              onclick={() => void handleRunOcr()}
              class="inline-flex h-8 items-center gap-1.5 rounded-md bg-accent-solid px-3.5 font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50"
            >
              <ScanText size={13} />
              {working ? $t.ocrRunning : $t.ocrRunButton}
            </button>
            {#if ocrEngine}
              <span class="rounded bg-subtle px-2 py-0.5 text-[10px] font-medium text-ink-muted">
                {ocrEngine}
              </span>
            {/if}
          </div>
          {#if ocrText}
            <div class="space-y-2">
              <div class="flex items-center justify-between">
                <span class="font-medium text-ink">{$t.ocrResultLabel}</span>
                <div class="flex items-center gap-1.5">
                  <button
                    type="button"
                    onclick={() => void handleCopyOcr()}
                    class="inline-flex items-center gap-1 rounded border border-line bg-canvas px-2 py-1 text-[11px] text-ink hover:bg-subtle"
                  >
                    <Copy size={11} /> {$t.ocrCopyButton}
                  </button>
                  <button
                    type="button"
                    disabled={working}
                    onclick={() => void handleEmbedOcr()}
                    class="inline-flex items-center gap-1 rounded bg-accent-soft px-2 py-1 text-[11px] font-medium text-accent hover:opacity-90"
                  >
                    {$t.ocrEmbedButton}
                  </button>
                </div>
              </div>
              <textarea
                readonly
                rows="6"
                value={ocrText}
                class="w-full rounded-lg border border-line bg-canvas p-2.5 font-mono text-[11px] text-ink focus:outline-none"
              ></textarea>
            </div>
          {/if}
        {/if}
      </div>
    </div>
  </div>
{/if}
