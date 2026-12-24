<script lang="ts">
  import { fetchLocalizedChangelog, getLocalChangelog, type ChangelogEntry } from '../changelogData';
  import { lang } from '../i18n';

  interface Props {
    maxEntries?: number;
    highlightVersion?: string;
  }

  let { maxEntries = 3, highlightVersion = '' }: Props = $props();
  let entries = $state<ChangelogEntry[]>([]);

  $effect(() => {
    const currentLang = $lang;
    entries = getLocalChangelog(currentLang);
    void fetchLocalizedChangelog(currentLang).then((remote) => {
      if (remote.length > 0) entries = remote;
    });
  });

  const visibleEntries = $derived.by(() => {
    if (highlightVersion) {
      const clean = highlightVersion.replace(/^[vV]/, '');
      const exact = entries.filter((e) => e.version === clean);
      if (exact.length > 0) return exact;
    }
    return entries.slice(0, maxEntries);
  });

  const labels = $derived(
    $lang === 'tr'
      ? { added: 'Eklenenler', changed: 'Değişiklikler', fixed: 'Düzeltmeler' }
      : { added: 'Added', changed: 'Changed', fixed: 'Fixed' },
  );
</script>

<div class="space-y-3">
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
</div>
