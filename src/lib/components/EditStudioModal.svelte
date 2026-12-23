<script lang="ts">
  import { Droplets, Heading, ImagePlus, Type, X } from 'lucide-svelte';
  import { t } from '../i18n';
  import { addHeaderFooter, addWatermark } from '../pdf/bridge';
  import type { PdfTab } from '../types';

  interface Props {
    open: boolean;
    activeTab: PdfTab | null;
    onClose: () => void;
    onBytesUpdated: (tabId: string, nextBytes: Uint8Array) => void;
    onStatus: (message: string, isError?: boolean) => void;
  }

  let { open, activeTab, onClose, onBytesUpdated, onStatus }: Props = $props();

  let currentTab = $state<'watermark' | 'hf' | 'image' | 'text'>('watermark');
  let busy = $state(false);

  // Watermark
  let wmText = $state('CONFIDENTIAL');
  let wmOpacity = $state(0.2);
  let wmAngle = $state(45);
  let wmSize = $state(48);
  let wmColor = $state('#D95D39');
  let wmRange = $state('');

  // Header/Footer
  let headerLeft = $state('');
  let headerCenter = $state('');
  let headerRight = $state('');
  let footerLeft = $state('PDFCake');
  let footerCenter = $state('');
  let footerRight = $state('{page} / {total}');
  let hfSize = $state(9);
  let hfColor = $state('#5F636F');

  // Image insert
  let imgBytes = $state<Uint8Array | null>(null);
  let imgMime = $state('image/png');
  let imgName = $state('');
  let imgPage = $state(1);
  let imgX = $state(10);
  let imgY = $state(10);
  let imgWidth = $state(28);

  // Styled text
  let stText = $state('');
  let stPage = $state(1);
  let stFont = $state<'helvetica' | 'times' | 'courier'>('helvetica');
  let stSize = $state(14);
  let stColor = $state('#1F242D');
  let stX = $state(12);
  let stY = $state(15);
  let stBox = $state(true);

  $effect(() => {
    if (open && activeTab) {
      imgPage = activeTab.currentPage;
      stPage = activeTab.currentPage;
    }
  });

  async function handleImagePick(e: Event) {
    const file = (e.currentTarget as HTMLInputElement).files?.[0];
    if (!file) return;
    imgMime = file.type || (file.name.toLowerCase().endsWith('.png') ? 'image/png' : 'image/jpeg');
    imgName = file.name;
    imgBytes = new Uint8Array(await file.arrayBuffer());
  }

  async function applyWatermark() {
    if (!activeTab) return;
    busy = true;
    try {
      const next = await addWatermark(
        { bytes: activeTab.bytes, filePath: activeTab.filePath },
        {
          text: wmText,
          opacity: wmOpacity,
          angle: wmAngle,
          fontSize: wmSize,
          color: wmColor,
          pageRange: wmRange,
        },
      );
      onBytesUpdated(activeTab.id, next);
      onStatus($t.statusEdited);
      onClose();
    } catch (err) {
      onStatus(String(err), true);
    } finally {
      busy = false;
    }
  }

  async function applyHf() {
    if (!activeTab) return;
    busy = true;
    try {
      const next = await addHeaderFooter(
        { bytes: activeTab.bytes, filePath: activeTab.filePath },
        {
          headerLeft,
          headerCenter,
          headerRight,
          footerLeft,
          footerCenter,
          footerRight,
          fontSize: hfSize,
          color: hfColor,
        },
      );
      onBytesUpdated(activeTab.id, next);
      onStatus($t.statusEdited);
      onClose();
    } catch (err) {
      onStatus(String(err), true);
    } finally {
      busy = false;
    }
  }

  async function applyImage() {
    if (!activeTab || !imgBytes) return;
    busy = true;
    try {
      const { insertImageIntoPdf } = await import('../pdf/webOps');
      const next = await insertImageIntoPdf(activeTab.bytes, {
        imageBytes: imgBytes,
        mimeType: imgMime,
        pageNum: Math.min(Math.max(1, imgPage), activeTab.pageCount),
        xRatio: imgX / 100,
        yRatio: imgY / 100,
        widthRatio: imgWidth / 100,
      });
      onBytesUpdated(activeTab.id, next);
      onStatus($t.statusEdited);
      onClose();
    } catch (err) {
      onStatus(String(err), true);
    } finally {
      busy = false;
    }
  }

  async function applyStyledText() {
    if (!activeTab || !stText.trim()) return;
    busy = true;
    try {
      const { addStyledTextToPdf } = await import('../pdf/webOps');
      const next = await addStyledTextToPdf(activeTab.bytes, {
        pageNum: Math.min(Math.max(1, stPage), activeTab.pageCount),
        text: stText,
        xRatio: stX / 100,
        yRatio: stY / 100,
        fontFamily: stFont,
        fontSize: stSize,
        color: stColor,
        withBox: stBox,
      });
      onBytesUpdated(activeTab.id, next);
      onStatus($t.statusEdited);
      onClose();
    } catch (err) {
      onStatus(String(err), true);
    } finally {
      busy = false;
    }
  }
</script>

{#if open}
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-4 "
    role="presentation"
    onclick={(e) => { if (e.target === e.currentTarget) onClose(); }}
  >
    <div role="dialog" aria-modal="true" aria-label={$t.editStudioTitle} class="w-full max-w-[580px] rounded-[4px] border border-line bg-surface shadow-popover">
      <div class="flex items-center justify-between border-b border-line px-4 py-3">
        <span class="text-sm font-semibold text-ink">{$t.editStudioTitle}</span>
        <button type="button" onclick={onClose} class="inline-flex h-7 w-7 items-center justify-center rounded-md text-ink-muted hover:bg-subtle hover:text-ink" aria-label={$t.close}>
          <X size={15} />
        </button>
      </div>

      <div class="flex overflow-x-auto border-b border-line px-4 pt-2 text-xs">
        {#each [
          { id: 'watermark' as const, label: $t.tabWatermark, icon: Droplets },
          { id: 'hf' as const, label: $t.tabHeaderFooter, icon: Heading },
          { id: 'image' as const, label: $t.tabInsertImage, icon: ImagePlus },
          { id: 'text' as const, label: $t.tabStyledText, icon: Type },
        ] as tab (tab.id)}
          {@const Icon = tab.icon}
          <button
            type="button"
            onclick={() => (currentTab = tab.id)}
            class={[
              'flex shrink-0 items-center gap-1.5 border-b-2 px-3 pb-2 font-medium transition-colors',
              currentTab === tab.id ? 'border-accent text-ink' : 'border-transparent text-ink-muted hover:text-ink',
            ].join(' ')}
          >
            <Icon size={13} /> {tab.label}
          </button>
        {/each}
      </div>

      <div class="space-y-3 p-4 text-xs">
        {#if currentTab === 'watermark'}
          <label class="block font-medium text-ink">
            {$t.watermarkTextLabel}
            <input type="text" bind:value={wmText} class="mt-1 w-full rounded border border-line bg-canvas px-2.5 py-1.5 text-ink focus:border-accent focus:outline-none" />
          </label>
          <div class="grid grid-cols-3 gap-2">
            <label class="block font-medium text-ink">
              {$t.watermarkOpacityLabel}
              <input type="number" step="0.05" min="0.05" max="0.95" bind:value={wmOpacity} class="mt-1 w-full rounded border border-line bg-canvas px-2 py-1.5 text-ink" />
            </label>
            <label class="block font-medium text-ink">
              {$t.watermarkAngleLabel}
              <input type="number" min="-90" max="90" bind:value={wmAngle} class="mt-1 w-full rounded border border-line bg-canvas px-2 py-1.5 text-ink" />
            </label>
            <label class="block font-medium text-ink">
              {$t.styledTextSize}
              <input type="number" min="12" max="120" bind:value={wmSize} class="mt-1 w-full rounded border border-line bg-canvas px-2 py-1.5 text-ink" />
            </label>
          </div>
          <div class="grid grid-cols-2 gap-2">
            <label class="block font-medium text-ink">
              {$t.watermarkRangeLabel}
              <input type="text" bind:value={wmRange} placeholder="1-3, 5" class="mt-1 w-full rounded border border-line bg-canvas px-2.5 py-1.5 text-ink" />
            </label>
            <label class="block font-medium text-ink">
              Color
              <input type="color" bind:value={wmColor} class="mt-1 h-8 w-full cursor-pointer rounded border border-line bg-canvas" />
            </label>
          </div>
          <button type="button" disabled={busy || !wmText.trim()} onclick={() => void applyWatermark()} class="h-8 rounded-md bg-accent-solid px-4 font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50">
            {$t.applyWatermarkBtn}
          </button>
        {:else if currentTab === 'hf'}
          <p class="text-ink-muted">{$t.hfHelp}</p>
          <div class="grid grid-cols-3 gap-2">
            <label class="block font-medium text-ink">{$t.hfHeaderLeft}<input type="text" bind:value={headerLeft} class="mt-1 w-full rounded border border-line bg-canvas px-2 py-1.5 text-ink" /></label>
            <label class="block font-medium text-ink">{$t.hfHeaderCenter}<input type="text" bind:value={headerCenter} class="mt-1 w-full rounded border border-line bg-canvas px-2 py-1.5 text-ink" /></label>
            <label class="block font-medium text-ink">{$t.hfHeaderRight}<input type="text" bind:value={headerRight} class="mt-1 w-full rounded border border-line bg-canvas px-2 py-1.5 text-ink" /></label>
            <label class="block font-medium text-ink">{$t.hfFooterLeft}<input type="text" bind:value={footerLeft} class="mt-1 w-full rounded border border-line bg-canvas px-2 py-1.5 text-ink" /></label>
            <label class="block font-medium text-ink">{$t.hfFooterCenter}<input type="text" bind:value={footerCenter} class="mt-1 w-full rounded border border-line bg-canvas px-2 py-1.5 text-ink" /></label>
            <label class="block font-medium text-ink">{$t.hfFooterRight}<input type="text" bind:value={footerRight} class="mt-1 w-full rounded border border-line bg-canvas px-2 py-1.5 text-ink" /></label>
          </div>
          <div class="grid grid-cols-2 gap-2">
            <label class="block font-medium text-ink">{$t.styledTextSize}<input type="number" min="7" max="24" bind:value={hfSize} class="mt-1 w-full rounded border border-line bg-canvas px-2 py-1.5 text-ink" /></label>
            <label class="block font-medium text-ink">Color<input type="color" bind:value={hfColor} class="mt-1 h-8 w-full rounded border border-line bg-canvas" /></label>
          </div>
          <button type="button" disabled={busy} onclick={() => void applyHf()} class="h-8 rounded-md bg-accent-solid px-4 font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50">
            {$t.hfApplyBtn}
          </button>
        {:else if currentTab === 'image'}
          <p class="text-ink-muted">{$t.insertImageHint}</p>
          <input type="file" accept="image/png,image/jpeg" onchange={(e) => void handleImagePick(e)} class="block w-full text-xs text-ink-muted file:mr-3 file:rounded file:border file:border-line file:bg-canvas file:px-3 file:py-1.5 file:text-ink" />
          {#if imgName}<p class="font-medium text-ink">{imgName}</p>{/if}
          <div class="grid grid-cols-4 gap-2">
            <label class="block font-medium text-ink">{$t.pageLabel}<input type="number" min="1" max={activeTab?.pageCount ?? 1} bind:value={imgPage} class="mt-1 w-full rounded border border-line bg-canvas px-2 py-1.5 text-ink" /></label>
            <label class="block font-medium text-ink">X (%)<input type="number" min="0" max="90" bind:value={imgX} class="mt-1 w-full rounded border border-line bg-canvas px-2 py-1.5 text-ink" /></label>
            <label class="block font-medium text-ink">Y (%)<input type="number" min="0" max="90" bind:value={imgY} class="mt-1 w-full rounded border border-line bg-canvas px-2 py-1.5 text-ink" /></label>
            <label class="block font-medium text-ink">{$t.insertImageWidth}<input type="number" min="5" max="95" bind:value={imgWidth} class="mt-1 w-full rounded border border-line bg-canvas px-2 py-1.5 text-ink" /></label>
          </div>
          <button type="button" disabled={busy || !imgBytes} onclick={() => void applyImage()} class="h-8 rounded-md bg-accent-solid px-4 font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50">
            {$t.insertImageBtn}
          </button>
        {:else}
          <textarea rows="3" bind:value={stText} placeholder={$t.textPrompt} class="w-full rounded border border-line bg-canvas p-2.5 text-ink focus:border-accent focus:outline-none"></textarea>
          <div class="grid grid-cols-4 gap-2">
            <label class="block font-medium text-ink">{$t.pageLabel}<input type="number" min="1" max={activeTab?.pageCount ?? 1} bind:value={stPage} class="mt-1 w-full rounded border border-line bg-canvas px-2 py-1.5 text-ink" /></label>
            <label class="block font-medium text-ink">{$t.styledTextFont}
              <select bind:value={stFont} class="mt-1 w-full rounded border border-line bg-canvas px-2 py-1.5 text-ink">
                <option value="helvetica">Helvetica</option>
                <option value="times">Times</option>
                <option value="courier">Courier</option>
              </select>
            </label>
            <label class="block font-medium text-ink">{$t.styledTextSize}<input type="number" min="8" max="72" bind:value={stSize} class="mt-1 w-full rounded border border-line bg-canvas px-2 py-1.5 text-ink" /></label>
            <label class="block font-medium text-ink">Color<input type="color" bind:value={stColor} class="mt-1 h-8 w-full rounded border border-line bg-canvas" /></label>
          </div>
          <div class="flex items-center gap-4">
            <label class="flex items-center gap-1.5 font-medium text-ink">X (%)<input type="number" min="0" max="90" bind:value={stX} class="w-16 rounded border border-line bg-canvas px-2 py-1 text-ink" /></label>
            <label class="flex items-center gap-1.5 font-medium text-ink">Y (%)<input type="number" min="0" max="90" bind:value={stY} class="w-16 rounded border border-line bg-canvas px-2 py-1 text-ink" /></label>
            <label class="flex items-center gap-1.5 text-ink"><input type="checkbox" bind:checked={stBox} class="accent-[#D95D39]" /> {$t.styledTextBox}</label>
          </div>
          <button type="button" disabled={busy || !stText.trim()} onclick={() => void applyStyledText()} class="h-8 rounded-md bg-accent-solid px-4 font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50">
            {$t.styledTextBtn}
          </button>
        {/if}
      </div>
    </div>
  </div>
{/if}
