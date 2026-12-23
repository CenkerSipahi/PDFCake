<script lang="ts">
  import { Award, CheckCircle2, KeyRound, ShieldAlert, ShieldCheck, X } from 'lucide-svelte';
  import { t } from '../i18n';
  import { savePdfBytes } from '../pdf/bridge';
  import type { DigitalSignatureInfo } from '../pdf/pkcs7Sign';
  import type { PdfTab } from '../types';

  interface Props {
    open: boolean;
    activeTab: PdfTab | null;
    onClose: () => void;
    onBytesUpdated: (tabId: string, nextBytes: Uint8Array) => void;
    onStatus: (message: string, isError?: boolean) => void;
  }

  let { open, activeTab, onClose, onBytesUpdated, onStatus }: Props = $props();

  let currentTab = $state<'sign' | 'gen' | 'verify'>('sign');
  let busy = $state(false);

  // Sign state
  let p12Bytes = $state<Uint8Array | null>(null);
  let p12Name = $state('');
  let signPassword = $state('');
  let signReason = $state('Approved locally in PDFCake');

  // Generate state
  let cn = $state('');
  let org = $state('');
  let email = $state('');
  let genPassword = $state('');

  // Verify state
  let sigs = $state<DigitalSignatureInfo[] | null>(null);

  $effect(() => {
    if (open && currentTab === 'verify' && activeTab) {
      const bytes = activeTab.bytes;
      void import('../pdf/pkcs7Sign').then(({ verifyPdfSignatures }) => {
        sigs = verifyPdfSignatures(bytes);
      });
    }
  });

  async function pickP12(e: Event) {
    const f = (e.currentTarget as HTMLInputElement).files?.[0];
    if (!f) return;
    p12Name = f.name;
    p12Bytes = new Uint8Array(await f.arrayBuffer());
  }

  async function handleGenerate() {
    if (!cn.trim() || !genPassword) return;
    busy = true;
    try {
      const { generateSelfSignedP12 } = await import('../pdf/pkcs7Sign');
      const res = generateSelfSignedP12({
        commonName: cn,
        organization: org,
        email,
        password: genPassword,
      });
      p12Bytes = res.p12Bytes;
      p12Name = `${cn.trim().replace(/\s+/g, '-').toLowerCase()}.p12`;
      signPassword = genPassword;
      const saved = await savePdfBytes(res.p12Bytes, p12Name);
      if (saved) {
        onStatus($t.statusCertCreated);
        currentTab = 'sign';
      }
    } catch (err) {
      onStatus(String(err), true);
    } finally {
      busy = false;
    }
  }

  async function handleSign() {
    if (!activeTab || !p12Bytes || !signPassword) return;
    busy = true;
    try {
      const { signPdfWithP12, verifyPdfSignatures } = await import('../pdf/pkcs7Sign');
      const signed = signPdfWithP12(activeTab.bytes, p12Bytes, signPassword, signReason);
      const stem = activeTab.title.replace(/\.pdf$/i, '');
      const saved = await savePdfBytes(signed, `${stem}-signed.pdf`);
      if (saved) {
        onBytesUpdated(activeTab.id, signed);
        onStatus($t.statusSignedCert);
        currentTab = 'verify';
        sigs = verifyPdfSignatures(signed);
      }
    } catch (err) {
      onStatus(String(err), true);
    } finally {
      busy = false;
    }
  }

  async function runVerify() {
    if (!activeTab) return;
    const { verifyPdfSignatures } = await import('../pdf/pkcs7Sign');
    sigs = verifyPdfSignatures(activeTab.bytes);
  }
</script>

{#if open}
  <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-4 backdrop-blur-[1px]" role="presentation" onclick={(e) => { if (e.target === e.currentTarget) onClose(); }}>
    <div role="dialog" aria-modal="true" aria-label={$t.signCertTitle} class="w-full max-w-[580px] rounded-xl border border-line bg-surface shadow-popover">
      <div class="flex items-center justify-between border-b border-line px-4 py-3">
        <div class="flex items-center gap-2 text-sm font-semibold text-ink"><Award size={16} class="text-accent" /><span>{$t.signCertTitle}</span></div>
        <button type="button" onclick={onClose} class="inline-flex h-7 w-7 items-center justify-center rounded-md text-ink-muted hover:bg-subtle hover:text-ink" aria-label={$t.close}><X size={15} /></button>
      </div>

      <div class="flex border-b border-line px-4 pt-2 text-xs">
        <button type="button" onclick={() => (currentTab = 'sign')} class={['flex items-center gap-1.5 border-b-2 px-3 pb-2 font-medium', currentTab === 'sign' ? 'border-accent text-ink' : 'border-transparent text-ink-muted'].join(' ')}><Award size={13} /> {$t.tabSignP12}</button>
        <button type="button" onclick={() => (currentTab = 'gen')} class={['flex items-center gap-1.5 border-b-2 px-3 pb-2 font-medium', currentTab === 'gen' ? 'border-accent text-ink' : 'border-transparent text-ink-muted'].join(' ')}><KeyRound size={13} /> {$t.tabGenP12}</button>
        <button type="button" onclick={() => { currentTab = 'verify'; runVerify(); }} class={['flex items-center gap-1.5 border-b-2 px-3 pb-2 font-medium', currentTab === 'verify' ? 'border-accent text-ink' : 'border-transparent text-ink-muted'].join(' ')}><ShieldCheck size={13} /> {$t.tabVerifySig}</button>
      </div>

      <div class="space-y-3 p-4 text-xs">
        {#if currentTab === 'sign'}
          <label class="inline-flex h-8 cursor-pointer items-center gap-2 rounded-md border border-line bg-canvas px-3 text-ink hover:bg-subtle">
            <KeyRound size={13} /> {$t.certPickP12}
            <input type="file" accept=".p12,.pfx" onchange={(e) => void pickP12(e)} class="hidden" />
          </label>
          {#if p12Name}<span class="ml-2 font-medium text-accent">{p12Name}</span>{/if}
          <label class="block font-medium text-ink">{$t.certPasswordLabel}<input type="password" bind:value={signPassword} class="mt-1 w-full rounded border border-line bg-canvas px-2.5 py-1.5 text-ink" /></label>
          <label class="block font-medium text-ink">{$t.certReasonLabel}<input type="text" bind:value={signReason} class="mt-1 w-full rounded border border-line bg-canvas px-2.5 py-1.5 text-ink" /></label>
          <button type="button" disabled={busy || !activeTab || !p12Bytes || !signPassword} onclick={() => void handleSign()} class="h-8 rounded-md bg-accent-solid px-4 font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50">{busy ? $t.loading : $t.certSignBtn}</button>
        {:else if currentTab === 'gen'}
          <label class="block font-medium text-ink">{$t.certCnLabel}<input type="text" bind:value={cn} placeholder="Cenker Sipahi" class="mt-1 w-full rounded border border-line bg-canvas px-2.5 py-1.5 text-ink" /></label>
          <div class="grid grid-cols-2 gap-2">
            <label class="block font-medium text-ink">{$t.certOrgLabel}<input type="text" bind:value={org} class="mt-1 w-full rounded border border-line bg-canvas px-2.5 py-1.5 text-ink" /></label>
            <label class="block font-medium text-ink">{$t.certEmailLabel}<input type="email" bind:value={email} class="mt-1 w-full rounded border border-line bg-canvas px-2.5 py-1.5 text-ink" /></label>
          </div>
          <label class="block font-medium text-ink">{$t.certPasswordLabel}<input type="password" bind:value={genPassword} class="mt-1 w-full rounded border border-line bg-canvas px-2.5 py-1.5 text-ink" /></label>
          <button type="button" disabled={busy || !cn.trim() || !genPassword} onclick={() => void handleGenerate()} class="h-8 rounded-md bg-accent-solid px-4 font-medium text-accent-ink hover:bg-accent-hover disabled:opacity-50">{busy ? $t.loading : $t.certGenerateBtn}</button>
        {:else}
          <button type="button" onclick={runVerify} class="h-8 rounded-md border border-line bg-canvas px-3 text-ink hover:bg-subtle">{$t.certVerifyBtn}</button>
          {#if !sigs || sigs.length === 0}
            <p class="rounded-lg border border-dashed border-line bg-canvas p-4 text-center text-ink-muted">{$t.certNoSigs}</p>
          {:else}
            <div class="space-y-2">
              {#each sigs as s, i (i)}
                <div class="rounded-lg border border-line bg-canvas p-3">
                  <div class="flex items-center justify-between">
                    <strong class="text-ink">{s.signer}{s.organization ? ` (${s.organization})` : ''}</strong>
                    <span class={['inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[10px] font-semibold', s.digestValid ? 'bg-emerald-500/15 text-emerald-700 dark:text-emerald-300' : 'bg-red-500/15 text-red-700 dark:text-red-300'].join(' ')}>
                      {#if s.digestValid}<CheckCircle2 size={11} /> {$t.certValid}{:else}<ShieldAlert size={11} /> {$t.certInvalid}{/if}
                    </span>
                  </div>
                  <p class="mt-1 text-[11px] text-ink-muted">Issuer: {s.issuer} · Valid: {s.validFrom} → {s.validTo}</p>
                  {#if s.reason}<p class="text-[11px] text-ink-muted">Reason: {s.reason}</p>{/if}
                </div>
              {/each}
            </div>
          {/if}
        {/if}
      </div>
    </div>
  </div>
{/if}
