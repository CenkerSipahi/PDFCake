<script lang="ts">
  import {
    Award,
    BookOpen,
    ClipboardList,
    CornerDownLeft,
    Eraser,
    Eye,
    FileArchive,
    FileCode2,
    FileEdit,
    FilePlus2,
    FolderOpen,
    GitCompare,
    Home,
    Image,
    Info,
    Languages,
    Layers,
    Layers3,
    Moon,
    PenTool,
    Printer,
    RefreshCw,
    RotateCw,
    Save,
    ScanText,
    Scissors,
    Search,
    Settings,
    Shield,
    ShieldOff,
    Sparkles,
    X,
  } from 'lucide-svelte';
  import { t } from '../i18n';

  export type CommandId =
    | 'open'
    | 'open-sample'
    | 'home'
    | 'merge'
    | 'split'
    | 'compress'
    | 'edit-studio'
    | 'convert'
    | 'compare'
    | 'batch'
    | 'cert-sign'
    | 'book-view'
    | 'check-updates'
    | 'settings'
    | 'tour'
    | 'forms'
    | 'signature'
    | 'protect'
    | 'redact'
    | 'ocr'
    | 'export-image'
    | 'metadata'
    | 'strip-metadata'
    | 'rotate-current'
    | 'cycle-filter'
    | 'toggle-theme'
    | 'toggle-lang'
    | 'save'
    | 'save-as'
    | 'print'
    | 'close-tab';

  interface Props {
    open: boolean;
    hasActiveTab: boolean;
    pageCount: number;
    onClose: () => void;
    onExecute: (id: CommandId) => void;
    onJumpPage: (page: number) => void;
  }

  let { open, hasActiveTab, pageCount, onClose, onExecute, onJumpPage }: Props = $props();

  let query = $state('');
  let selectedIndex = $state(0);
  let inputEl = $state<HTMLInputElement | null>(null);

  interface PaletteItem {
    id: CommandId;
    label: string;
    shortcut?: string;
    requiresDoc?: boolean;
    icon: typeof FolderOpen;
  }

  const allCommands = $derived<PaletteItem[]>([
    { id: 'open', label: $t.cmdOpen, shortcut: 'Ctrl+O', icon: FolderOpen },
    { id: 'open-sample', label: $t.cmdOpenSample, icon: FilePlus2 },
    { id: 'home', label: $t.cmdHome, icon: Home },
    { id: 'save', label: $t.cmdSave, shortcut: 'Ctrl+S', requiresDoc: true, icon: Save },
    { id: 'save-as', label: $t.cmdSaveAs, requiresDoc: true, icon: Save },
    { id: 'print', label: $t.cmdPrint, shortcut: 'Ctrl+P', requiresDoc: true, icon: Printer },
    { id: 'merge', label: $t.cmdMerge, icon: Layers },
    { id: 'split', label: $t.cmdSplit, requiresDoc: true, icon: Scissors },
    { id: 'compress', label: $t.cmdCompress, requiresDoc: true, icon: FileArchive },
    { id: 'edit-studio', label: $t.cmdEditStudio, requiresDoc: true, icon: FileEdit },
    { id: 'convert', label: $t.cmdConvert, icon: FileCode2 },
    { id: 'compare', label: $t.cmdCompare, requiresDoc: true, icon: GitCompare },
    { id: 'batch', label: $t.cmdBatch, icon: Layers3 },
    { id: 'cert-sign', label: $t.cmdCertSign, icon: Award },
    { id: 'book-view', label: $t.cmdBookView, requiresDoc: true, icon: BookOpen },
    { id: 'check-updates', label: $t.cmdCheckUpdates, icon: RefreshCw },
    { id: 'settings', label: $t.cmdSettings, icon: Settings },
    { id: 'tour', label: $t.cmdTour, icon: Sparkles },
    { id: 'forms', label: $t.cmdForms, requiresDoc: true, icon: ClipboardList },
    { id: 'signature', label: $t.cmdSignature, requiresDoc: true, icon: PenTool },
    { id: 'protect', label: $t.cmdProtect, requiresDoc: true, icon: Shield },
    { id: 'redact', label: $t.cmdRedact, requiresDoc: true, icon: Eraser },
    { id: 'ocr', label: $t.cmdOcr, requiresDoc: true, icon: ScanText },
    { id: 'export-image', label: $t.cmdExportImage, requiresDoc: true, icon: Image },
    { id: 'metadata', label: $t.cmdMetadata, requiresDoc: true, icon: Info },
    { id: 'strip-metadata', label: $t.cmdStripMetadata, requiresDoc: true, icon: ShieldOff },
    { id: 'rotate-current', label: $t.cmdRotateCurrent, requiresDoc: true, icon: RotateCw },
    { id: 'cycle-filter', label: $t.cmdCycleFilter, shortcut: 'Shift+I', icon: Eye },
    { id: 'toggle-theme', label: $t.cmdToggleTheme, icon: Moon },
    { id: 'toggle-lang', label: $t.cmdToggleLang, icon: Languages },
    { id: 'close-tab', label: $t.cmdCloseTab, requiresDoc: true, icon: X },
  ]);

  const parsedJumpPage = $derived.by(() => {
    const trimmed = query.trim();
    if (!trimmed.startsWith(':')) return null;
    const num = Number(trimmed.slice(1).trim());
    if (!hasActiveTab || !Number.isInteger(num) || num < 1 || num > pageCount) return null;
    return num;
  });

  const filteredCommands = $derived.by(() => {
    const needle = query.trim().toLowerCase();
    const available = allCommands.filter((cmd) => !cmd.requiresDoc || hasActiveTab);
    if (!needle || needle.startsWith(':')) return needle.startsWith(':') ? [] : available;
    return available.filter((cmd) => cmd.label.toLowerCase().includes(needle));
  });

  $effect(() => {
    if (open) {
      query = '';
      selectedIndex = 0;
      setTimeout(() => inputEl?.focus(), 0);
    }
  });

  $effect(() => {
    const count = parsedJumpPage !== null ? 1 : filteredCommands.length;
    if (selectedIndex >= count) {
      selectedIndex = Math.max(0, count - 1);
    }
  });

  function runSelected() {
    if (parsedJumpPage !== null) {
      onJumpPage(parsedJumpPage);
      onClose();
      return;
    }
    const item = filteredCommands[selectedIndex];
    if (!item) return;
    onClose();
    onExecute(item.id);
  }

  function handleKeydown(event: KeyboardEvent) {
    const count = parsedJumpPage !== null ? 1 : filteredCommands.length;
    if (event.key === 'Escape') {
      event.preventDefault();
      onClose();
    } else if (event.key === 'ArrowDown') {
      event.preventDefault();
      if (count > 0) selectedIndex = (selectedIndex + 1) % count;
    } else if (event.key === 'ArrowUp') {
      event.preventDefault();
      if (count > 0) selectedIndex = (selectedIndex - 1 + count) % count;
    } else if (event.key === 'Enter') {
      event.preventDefault();
      runSelected();
    }
  }
</script>

{#if open}
  <div
    class="fixed inset-0 z-50 flex items-start justify-center bg-black/30 px-4 pt-[12vh] "
    role="presentation"
    onclick={(e) => {
      if (e.target === e.currentTarget) onClose();
    }}
  >
    <div
      role="dialog"
      aria-modal="true"
      aria-label={$t.commandPalette}
      class="w-full max-w-[520px] overflow-hidden rounded-[4px] border border-line bg-surface shadow-popover"
    >
      <div class="flex items-center gap-2 border-b border-line px-3.5 py-2.5">
        <Search size={16} class="shrink-0 text-ink-muted" strokeWidth={1.75} />
        <input
          bind:this={inputEl}
          type="text"
          bind:value={query}
          onkeydown={handleKeydown}
          placeholder={$t.palettePlaceholder}
          class="w-full bg-transparent text-sm text-ink placeholder:text-ink-muted focus:outline-none"
        />
        <kbd
          class="shrink-0 rounded border border-line bg-canvas px-1.5 py-0.5 font-mono text-[10px] text-ink-muted"
        >
          Esc
        </kbd>
      </div>

      <div class="max-h-[340px] overflow-y-auto p-1.5">
        {#if parsedJumpPage !== null}
          <button
            type="button"
            onclick={() => {
              onJumpPage(parsedJumpPage);
              onClose();
            }}
            class="flex w-full items-center justify-between rounded-lg bg-accent-soft px-3 py-2 text-left text-sm font-medium text-ink"
          >
            <span>{$t.paletteJumpToPage} {parsedJumpPage}</span>
            <CornerDownLeft size={14} class="text-accent" />
          </button>
        {:else if filteredCommands.length === 0}
          <p class="px-3 py-6 text-center text-xs text-ink-muted">
            {$t.paletteNoResults}
          </p>
        {:else}
          {#each filteredCommands as item, idx (item.id)}
            {@const Icon = item.icon}
            <button
              type="button"
              onmouseenter={() => (selectedIndex = idx)}
              onclick={() => {
                onClose();
                onExecute(item.id);
              }}
              class="flex w-full items-center justify-between gap-3 rounded-lg px-3 py-2 text-left text-sm transition-colors"
              class:bg-subtle={idx === selectedIndex}
              class:text-ink={idx === selectedIndex}
              class:text-ink-muted={idx !== selectedIndex}
            >
              <span class="flex items-center gap-2.5">
                <Icon size={15} strokeWidth={1.75} />
                <span class="text-ink">{item.label}</span>
              </span>
              {#if item.shortcut}
                <kbd
                  class="rounded border border-line bg-canvas px-1.5 py-0.5 font-mono text-[10px] text-ink-muted"
                >
                  {item.shortcut}
                </kbd>
              {/if}
            </button>
          {/each}
        {/if}
      </div>
    </div>
  </div>
{/if}
