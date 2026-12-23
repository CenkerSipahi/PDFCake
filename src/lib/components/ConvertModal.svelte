<script lang="ts">
  import { FileCode2, FileText, Image, Plus, Trash2, X } from 'lucide-svelte';
  import { t } from '../i18n';
  import { extractPdfText, savePdfBytes, saveTextFile } from '../pdf/bridge';
  import { extractAllPagesText, type LoadedPdfDocument } from '../pdf/viewerEngine';
  import type { PdfTab } from '../types';

  interface Props {
    open: boolean;
    activeTab: PdfTab | null;
    activeDoc: LoadedPdfDocument | null;
    onClose: () => void;
    onOpenCreatedPdf: (name: string, bytes: Uint8Array) => void;
    onStatus: (message: string, isError?: boolean) => void;
  }

  let { open, activeTab, activeDoc, onClose, onOpenCreatedPdf, onStatus }: Props = $props();

  let currentTab = $state<'img' | 'md' | 'txt'>('img');
  let busy = $state(false);

  // Images -> PDF
  interface ImgItem {
    id: string;
    name: string;
    mimeType: string;
    bytes: Uint8Array;
  }
  let images = $state<ImgItem[]>([]);
  let pageSize = $state<'a4' | 'letter' | 'fit'>('a4');

  // Markdown -> PDF
  let mdTitle = $state('PDFCake Notes');
  let mdContent = $state('# PDFCake Notes\n\nWrite Markdown here and export a clean A4 PDF.\n\n- Fast local processing\n- Zero cloud uploads\n');

  // PDF -> TXT / MD
  let extractedText = $state('');

  async function pickImages(e: Event) {
    const list = Array.from((e.currentTarget as HTMLInputElement).files ?? []);
    const next: ImgItem[] = [];
    for (const f of list) {
      next.push({
        id: `${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
        name: f.name,
        mimeType: f.type || (f.name.toLowerCase().endsWith('.png') ? 'image/png' : 'image/jpeg'),
        bytes: new Uint8Array(await f.arrayBuffer()),
      });
    }
    images = [...images, ...next];
  }

  async function pickMdFile(e: Event) {
    const f = (e.currentTarget as HTMLInputElement).files?.[0];
    if (!f) return;
    mdTitle = f.name.replace(/\.(md|txt)$/i, '');
    mdContent = await f.text();
  }

  async function buildFromImages() {
    if (images.length === 0) return;
    busy = true;
    try {
      const { imagesToPdf } = await import('../pdf/webOps');
      const out = await imagesToPdf(images.map((i) => ({ bytes: i.bytes, mimeType: i.mimeType })), pageSize, 24);
      const saved = await savePdfBytes(out, 'images-converted.pdf');
      if (saved) {
        onOpenCreatedPdf('images-converted.pdf', out);
        onStatus($t.statusSaved);
        onClose();
      }
    } catch (err) {
      onStatus(String(err), true);
    } finally {
      busy = false;
    }
  }

  async function buildFromMarkdown() {
    busy = true;
    try {
      const { markdownToPdf } = await import('../pdf/webOps');
      const out = await markdownToPdf(mdContent, mdTitle);
      const name = `${mdTitle.replace(/\s+/g, '-').toLowerCase() || 'markdown'}.pdf`;
      const saved = await savePdfBytes(out, name);
      if (saved) {
        onOpenCreatedPdf(name, out);
        onStatus($t.statusSaved);
        onClose();
      }
    } catch (err) {
      onStatus(String(err), true);
    } finally {
      busy = false;
    }
  }

  async function runExtract() {
    if (!activeDoc) return;
    busy = true;
    try {
      const rustPages = activeTab?.filePath
        ? await extractPdfText({ filePath: activeTab.filePath })
        : null;
      const pages = rustPages ?? (await extractAllPagesText(activeDoc));
      extractedText = pages.map((p, i) => `## Page ${i + 1}\n\n${p}`).join('\n\n---\n\n');
    } catch (err) {
      onStatus(String(err), true);
    } finally {
      busy = false;
    }
  }

  async function exportExtracted(ext: 'txt' | 'md') {
    if (!extractedText) return;
    const stem = activeTab?.title.replace(/\.pdf$/i, '') ?? 'document';
    const content = ext === 'txt' ? extractedText.replace(/^## /gm, '') : extractedText;
    const saved = await saveTextFile(content, `${stem}.${ext}`);
    if (saved) onStatus($t.statusSaved);
  }
</script>

{#if open}
  <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-4 " role="presentation" onclick={(e) => { if (e.target === e.currentTarget) onClose(); }}>
    <div role="dialog" aria-modal="true" aria-label={$t.convertTitle} class="flex max-h-[86vh] w-full max-w-[600px] flex-col rounded-[4px] border border-line bg-surface shadow-popover">
      <div class="flex items-center justify-between border-b border-line px-4 py-3">
        <span class="text-sm font-semibold text-ink">{$t.convertTitle}</span>
        <button type="button" onclick={onClose} class="inline-flex h-7 w-7 items-center justify-center rounded-md text-ink-muted hover:bg-subtle hover:text-ink" aria-label={$t.close}><X size={15} /></button>
      </div>

      <div class="flex border-b border-line px-4 pt-2 text-xs">
        <button type="button" onclick={() => (currentTab = 'img')} class={['flex items-center gap-1.5 border-b-2 px-3 pb-2 font-medium', currentTab === 'img' ? 'border-accent text-ink' : 'border-transparent text-ink-muted'].join(' ')}><Image size={13} /> {$t.tabImgToPdf}</button>
        <button type="button" onclick={() => (currentTab = 'md')} class={['flex items-center gap-1.5 border-b-2 px-3 pb-2 font-medium', currentTab === 'md' ? 'border-accent text-ink' : 'border-transparent text-ink-muted'].join(' ')}><FileCode2 size={13} /> {$t.tabMdToPdf}</button>
        <button type="button" onclick={() => (currentTab = 'txt')} class={['flex items-center gap-1.5 border-b-2 px-3 pb-2 font-medium', currentTab === 'txt' ? 'border-accent text-ink' : 'border-transparent text-ink-muted'].join(' ')}><FileText size={13} /> {$t.tabPdfToText}</button>
      </div>

      <div class="min-h-0 flex-1 space-y-3 overflow-y-auto p-4 text-xs">
        {#if currentTab === 'img'}
          <div class="flex flex-wrap items-center gap-2">
            <label class="inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-md border border-line bg-canvas px-3 text-ink hover:bg-subtle">
              <Plus size={13} /> {$t.convertAddImages}
              <input type="file" multiple accept="image/png,image/jpeg" onchange={(e) => void pickImages(e)} class="hidden" />
            </label>
            <select bind:value={pageSize} class="ml-auto h-8 rounded-md border border-line bg-canvas px-2.5 text-ink">
              <option value="a4">A4</option>
              <option value="letter">Letter</option>
              <option value="fit">Fit Image</option>
            </select>
          </div>
          {#if images.length > 0}
            <div class="divide-y divide-line rounded-lg border border-line bg-canvas">
              {#each images as img, idx (img.id)}
                <div class="flex items-center justify-between px-3 py-1.5">
                  <span class="truncate text-ink">{idx + 1}. {img.name}</span>
                  <button type="button" onclick={() => (images = images.filter((_, i) => i !== idx))} class="text-ink-muted hover:text-accent"><Trash2 size={13} /></button>
                </div>
              {/each}
            </div>
          {/if}
          <button type="button" disabled={busy || images.length === 0} onclick={() => void buildFromImages()} class="h-8 rounded-md bg-accent-solid px-4 font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50">{$t.convertCreatePdf}</button>
        {:else if currentTab === 'md'}
          <div class="flex items-center gap-2">
            <input type="text" bind:value={mdTitle} placeholder={$t.convertMdTitle} class="min-w-0 flex-1 rounded border border-line bg-canvas px-2.5 py-1.5 text-ink" />
            <label class="inline-flex h-8 cursor-pointer items-center rounded-md border border-line bg-canvas px-3 text-ink hover:bg-subtle">
              .md/.txt
              <input type="file" accept=".md,.txt,text/plain,text/markdown" onchange={(e) => void pickMdFile(e)} class="hidden" />
            </label>
          </div>
          <textarea rows="9" bind:value={mdContent} placeholder={$t.convertMdPlaceholder} class="w-full rounded-lg border border-line bg-canvas p-2.5 font-mono text-[11px] text-ink focus:border-accent focus:outline-none"></textarea>
          <button type="button" disabled={busy || !mdContent.trim()} onclick={() => void buildFromMarkdown()} class="h-8 rounded-md bg-accent-solid px-4 font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50">{$t.convertCreatePdf}</button>
        {:else}
          <div class="flex items-center gap-2">
            <button type="button" disabled={busy || !activeDoc} onclick={() => void runExtract()} class="h-8 rounded-md bg-accent-solid px-4 font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50">{busy ? $t.loading : $t.convertExtractBtn}</button>
            <button type="button" disabled={!extractedText} onclick={() => void exportExtracted('txt')} class="h-8 rounded-md border border-line bg-canvas px-3 text-ink hover:bg-subtle disabled:opacity-40">{$t.convertSaveTxt}</button>
            <button type="button" disabled={!extractedText} onclick={() => void exportExtracted('md')} class="h-8 rounded-md border border-line bg-canvas px-3 text-ink hover:bg-subtle disabled:opacity-40">{$t.convertSaveMd}</button>
          </div>
          {#if extractedText}
            <textarea readonly rows="10" value={extractedText} class="w-full rounded-lg border border-line bg-canvas p-2.5 font-mono text-[11px] text-ink"></textarea>
          {/if}
        {/if}
      </div>
    </div>
  </div>
{/if}
