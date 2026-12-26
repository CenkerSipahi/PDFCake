<script lang="ts">
  import {
    fetchLocalizedChangelog,
    getLocalChangelog,
    parseReleaseNotes,
    type ChangelogEntry,
  } from '../changelogData';
  import { lang } from '../i18n';

  interface Props {
    maxEntries?: number;
    highlightVersion?: string;
    fallbackNotes?: string;
  }

  let { maxEntries = 3, highlightVersion = '', fallbackNotes = '' }: Props = $props();
  let entries = $state<ChangelogEntry[]>([]);

  $effect(() => {
    const currentLang = $lang;
    let cancelled = false;
    entries = getLocalChangelog(currentLang);
    void fetchLocalizedChangelog(currentLang).then((remote) => {
      if (!cancelled && remote.length > 0) entries = remote;
    });
    return () => {
      cancelled = true;
    };
  });

  const exactMatchFound = $derived.by(() => {
    if (!highlightVersion) return false;
    const clean = highlightVersion.replace(/^[vV]/, '');
    return entries.some((e) => e.version === clean);
  });

  const visibleEntries = $derived.by(() => {
    if (highlightVersion) {
      const clean = highlightVersion.replace(/^[vV]/, '');
      const exact = entries.filter((e) => e.version === clean);
      if (exact.length > 0) return exact;
    }
    return entries.slice(0, maxEntries);
  });

  const parsedFallbackLines = $derived(parseReleaseNotes(fallbackNotes));

  const labels = $derived(
    $lang === 'tr'
      ? {
          added: 'Eklenenler',
          changed: 'Değişiklikler',
          fixed: 'Düzeltmeler',
          notes: 'Sürüm Notları',
          empty: 'Bu sürüm için notlar GitHub üzerinde görüntülenebilir.',
        }
      : {
          added: 'Added',
          changed: 'Changed',
          fixed: 'Fixed',
          notes: 'Release Notes',
          empty: 'Release notes for this version are available on GitHub.',
        },
  );
</script>

<div class="space-y-3">
  {#if highlightVersion && !exactMatchFound}
    <section class="rounded-[2px] border border-line bg-canvas p-3">
      <div class="mb-2 flex items-center justify-between gap-2">
        <span class="rounded-[2px] bg-accent-soft px-2 py-0.5 text-[11px] font-bold text-ink">
          v{highlightVersion.replace(/^[vV]/, '')}
        </span>
        <span class="text-[10px] font-semibold uppercase tracking-wide text-accent">{labels.notes}</span>
      </div>
      {#if parsedFallbackLines.length > 0}
        <ul class="space-y-1 pl-4 text-[11px] leading-relaxed text-ink list-disc">
          {#each parsedFallbackLines as line}
            <li>{line}</li>
          {/each}
        </ul>
      {:else}
        <p class="text-[11px] leading-relaxed text-ink-muted">{labels.empty}</p>
      {/if}
    </section>
  {:else}
  {#each visibleEntries as entry (entry.version)}
    <section class="rounded-[2px] border border-line bg-canvas p-3">
      <div class="mb-2 flex items-center justify-between gap-2">
        <span class="rounded-[2px] bg-accent-soft px-2 py-0.5 text-[11px] font-bold text-ink">
          v{entry.version}
        </span>
        <span class="tabular-nums text-[10px] text-ink-muted">{entry.date}</span>
      </div>

      {#if entry.sections.added.length > 0}
        <div class="mt-2">
          <div class="mb-1 text-[10px] font-semibold uppercase tracking-wide text-accent">{labels.added}</div>
          <ul class="space-y-1 pl-4 text-[11px] leading-relaxed text-ink list-disc">
            {#each entry.sections.added as item}
              <li>{item}</li>
            {/each}
          </ul>
        </div>
      {/if}

      {#if entry.sections.changed.length > 0}
        <div class="mt-2">
          <div class="mb-1 text-[10px] font-semibold uppercase tracking-wide text-ink-muted">{labels.changed}</div>
          <ul class="space-y-1 pl-4 text-[11px] leading-relaxed text-ink-muted list-disc">
            {#each entry.sections.changed as item}
              <li>{item}</li>
            {/each}
          </ul>
        </div>
      {/if}

      {#if entry.sections.fixed.length > 0}
        <div class="mt-2">
          <div class="mb-1 text-[10px] font-semibold uppercase tracking-wide text-accent">{labels.fixed}</div>
          <ul class="space-y-1 pl-4 text-[11px] leading-relaxed text-ink list-disc">
            {#each entry.sections.fixed as item}
              <li>{item}</li>
            {/each}
          </ul>
        </div>
      {/if}
    </section>
  {/each}
  {/if}
</div>
