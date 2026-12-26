<script lang="ts">
  import BatchModal from './lib/components/BatchModal.svelte';
  import CommandPalette, { type CommandId } from './lib/components/CommandPalette.svelte';
  import CompareModal from './lib/components/CompareModal.svelte';
  import ConvertModal from './lib/components/ConvertModal.svelte';
  import EditStudioModal from './lib/components/EditStudioModal.svelte';
  import FormsModal from './lib/components/FormsModal.svelte';
  import LanguageSetupModal from './lib/components/LanguageSetupModal.svelte';
  import MetadataModal from './lib/components/MetadataModal.svelte';
  import PageToolsModal, { type ToolsTab } from './lib/components/PageToolsModal.svelte';
  import PaletteSetupModal from './lib/components/PaletteSetupModal.svelte';
  import PdfViewport, { type InteractiveWatermarkDraft } from './lib/components/PdfViewport.svelte';
  import PresentationOverlay from './lib/components/PresentationOverlay.svelte';
  import ProtectModal, { type ProtectTab } from './lib/components/ProtectModal.svelte';
  import SettingsHintOverlay from './lib/components/SettingsHintOverlay.svelte';
  import SettingsModal from './lib/components/SettingsModal.svelte';
  import Sidebar from './lib/components/Sidebar.svelte';
  import SignatureModal from './lib/components/SignatureModal.svelte';
  import SignCertModal from './lib/components/SignCertModal.svelte';
  import ToolTourOverlay from './lib/components/ToolTourOverlay.svelte';
  import TopBar from './lib/components/TopBar.svelte';
  import UpdateModal from './lib/components/UpdateModal.svelte';
  import UpdateNotificationModal from './lib/components/UpdateNotificationModal.svelte';
  import WalkthroughOverlay from './lib/components/WalkthroughOverlay.svelte';
  import { initLanguage, setLanguage, t, toggleLanguage } from './lib/i18n';
  import {
    applyAnnotations,
    checkForUpdates,
    getInitialLanguage,
    getOnboardingState,
    getStartupFiles,
    isTauri,
    openPdfFiles,
    readPdfFile,
    saveOnboardingState,
    savePdfBytes,
    splitPdf,
    stripMetadata,
    transformPages,
  } from './lib/pdf/bridge';
  import {
    extractOutline,
    getPageDimensions,
    loadPdfDocument,
    printPdfDocument,
    renderFirstPageThumbnailDataUrl,
    renderPageWithRedactionsPngBytes,
    type LoadedPdfDocument,
  } from './lib/pdf/viewerEngine';
  import {
    clampZoom,
    computePresentationFitZoom,
    shouldCommitZoomChange,
  } from './lib/pdf/presentationMath';
  import { normalizeExternalPdfPayload } from './lib/pdf/externalOpen';
  import { applyPalette, loadPalette, type PaletteId } from './lib/theme';
  import {
    clearRecentFiles,
    loadRecentFiles,
    loadSessionPaths,
    recordRecentFile,
    saveSessionPaths,
  } from './lib/storage';
  import type {
    AnnotationItem,
    AnnotationTool,
    Language,
    OutlineItem,
    PagePlanItem,
    PdfTab,
    ReadingFilter,
    RecentFileEntry,
    ThemeMode,
    UpdateInfo,
  } from './lib/types';

  function readInitialTheme(): ThemeMode {
    if (typeof document !== 'undefined' && document.documentElement.classList.contains('dark')) {
      return 'dark';
    }
    return 'light';
  }

  let tabs = $state<PdfTab[]>([]);
  let activeTabId = $state<string | null>(null);
  let showingHome = $state(true);
  let sidebarOpen = $state(true);
  let theme = $state<ThemeMode>(readInitialTheme());
  let palette = $state<PaletteId>(loadPalette());
  let readingFilter = $state<ReadingFilter>('original');
  let saving = $state(false);
  let gapless = $state(false);
  let editRibbonOpen = $state(false);
  let editFontSize = $state(14);
  let editBold = $state(false);
  let editColor = $state('#BA1200');
  let watermarkDraft = $state<InteractiveWatermarkDraft | null>(null);

  // Per-tab annotation Undo/Redo stacks
  const undoStacks = new Map<string, AnnotationItem[][]>();
  const redoStacks = new Map<string, AnnotationItem[][]>();
  let historyTick = $state(0);

  let activeTool = $state<AnnotationTool>('cursor');
  let activeSignatureUrl = $state('');

  let recentFiles = $state<RecentFileEntry[]>(loadRecentFiles());
  const sessionPaths = loadSessionPaths();
  let startupChecked = false;

  const WALKTHROUGH_KEY = 'pdfcake_walkthrough_done';
  const WALKTHROUGH_VERSION_KEY = 'pdfcake_walkthrough_version';
  const CURRENT_WALKTHROUGH_VERSION = 1;
  const PALETTE_ONBOARD_KEY = 'pdfcake_palette_onboarded';
  const ORGANIZE_TOUR_KEY = 'pdfcake_organize_tour_done';
  const UPDATE_SNOOZE_KEY = 'pdfcake_update_snooze_until';
  const UPDATE_DISMISS_KEY = 'pdfcake_update_dismissed_ver';

  let persistedWalkthroughVersion = $state(0);
  let persistedPaletteOnboarded = $state(false);
  let onboardingHydrated = $state(false);

  let languageSetupOpen = $state(false);
  let paletteSetupOpen = $state(false);
  let settingsHintOpen = $state(false);
  let settingsHintCustom = $state<{ title?: string; body?: string }>({});
  let walkthroughOpen = $state(false);
  let tourSavedSidebarOpen = $state<boolean | null>(null);

  function handleTourEnsureSidebar(wantOpen: boolean) {
    if (wantOpen && !sidebarOpen) {
      if (tourSavedSidebarOpen === null) tourSavedSidebarOpen = sidebarOpen;
      sidebarOpen = true;
    }
  }

  function restoreSidebarAfterTour() {
    if (tourSavedSidebarOpen !== null) {
      sidebarOpen = tourSavedSidebarOpen;
      tourSavedSidebarOpen = null;
    }
  }
  let organizeMode = $state(false);
  let presentationMode = $state(false);
  let presentationTransitioning = false;
  let prePresentationSnapshot: {
    tabId: string;
    zoom: number;
    bookView: boolean;
    wasFullscreen: boolean;
  } | null = null;
  let presentationFitTimer: ReturnType<typeof setTimeout> | null = null;
  const isMac =
    typeof navigator !== 'undefined' &&
    /Mac|iPhone|iPad|iPod/i.test(navigator.platform || navigator.userAgent);
  const presentationShortcut = isMac ? '⌘L' : 'F12';
  const sidebarShortcut = isMac ? '⌘B' : 'Ctrl+B';

  async function fitPresentationPage(targetPage?: number) {
    if (!presentationMode || !activeTab || !activeDoc) return;
    const startTabId = activeTab.id;
    const p = targetPage ?? activeTab.currentPage;
    try {
      const dims = await getPageDimensions(
        activeDoc,
        p,
        activeTab.rotationByPage[p] ?? 0,
      );
      if (!presentationMode || activeTab?.id !== startTabId) return;
      const avail = viewportRef?.getContainerSize() ?? {
        width: Math.max(480, window.innerWidth - 32),
        height: Math.max(360, window.innerHeight - 94),
      };
      const fit = computePresentationFitZoom(dims, avail);
      handleZoomChange(fit);
    } catch {
      // ignore if doc swapped mid-transition
    }
  }

  function handleToggleSidebar() {
    sidebarOpen = !sidebarOpen;
    if (presentationMode) {
      requestAnimationFrame(() => {
        requestAnimationFrame(() => {
          if (presentationMode) void fitPresentationPage(activeTab?.currentPage);
        });
      });
    }
  }

  $effect(() => {
    if (!presentationMode || typeof window === 'undefined') return;
    let timer: ReturnType<typeof setTimeout> | null = null;
    const onResize = () => {
      if (timer) clearTimeout(timer);
      timer = setTimeout(() => {
        if (presentationMode) void fitPresentationPage(activeTab?.currentPage);
      }, 120);
    };
    window.addEventListener('resize', onResize);
    return () => {
      if (timer) clearTimeout(timer);
      window.removeEventListener('resize', onResize);
    };
  });

  async function enterPresentationMode() {
    if (!activeTab || showingHome || presentationMode || presentationTransitioning) return;
    presentationTransitioning = true;
    const entryTabId = activeTab.id;
    const currentZoom = activeTab.zoom;
    const prevBookView = bookView;
    let wasFullscreen = false;
    try {
      if (isTauri()) {
        try {
          const { getCurrentWindow } = await import('@tauri-apps/api/window');
          const win = getCurrentWindow();
          wasFullscreen = await win.isFullscreen();
          if (!wasFullscreen) {
            await win.setFullscreen(true);
          }
        } catch {
          // ignore if fullscreen denied
        }
      }
      // Guard against tab close / home switch happening while awaiting fullscreen
      if (activeTabId !== entryTabId || showingHome) {
        if (isTauri() && !wasFullscreen) {
          try {
            const { getCurrentWindow } = await import('@tauri-apps/api/window');
            await getCurrentWindow().setFullscreen(false);
          } catch {
            // ignore
          }
        }
        return;
      }
      organizeMode = false;
      editRibbonOpen = false;
      paletteOpen = false;
      searchOpen = false;
      prePresentationSnapshot = {
        tabId: entryTabId,
        zoom: currentZoom,
        bookView: prevBookView,
        wasFullscreen,
      };
      bookView = false;
      presentationMode = true;
      requestAnimationFrame(() => {
        requestAnimationFrame(() => {
          if (presentationMode) void fitPresentationPage(activeTab?.currentPage);
        });
      });
      if (presentationFitTimer) clearTimeout(presentationFitTimer);
      presentationFitTimer = setTimeout(() => {
        presentationFitTimer = null;
        if (presentationMode) void fitPresentationPage(activeTab?.currentPage);
      }, 220);
    } finally {
      presentationTransitioning = false;
    }
  }

  async function exitPresentationMode() {
    if (!presentationMode || presentationTransitioning) return;
    presentationTransitioning = true;
    if (presentationFitTimer) {
      clearTimeout(presentationFitTimer);
      presentationFitTimer = null;
    }
    const snap = prePresentationSnapshot;
    prePresentationSnapshot = null;
    presentationMode = false;
    try {
      if (isTauri() && !snap?.wasFullscreen) {
        try {
          const { getCurrentWindow } = await import('@tauri-apps/api/window');
          await getCurrentWindow().setFullscreen(false);
        } catch {
          // ignore
        }
      }
      bookView = snap?.bookView ?? false;
      if (snap && activeTab && activeTab.id === snap.tabId) {
        const restoreZoom = snap.zoom;
        requestAnimationFrame(() => {
          requestAnimationFrame(() => {
            if (!presentationMode && activeTabId === snap.tabId) {
              handleZoomChange(restoreZoom);
            }
          });
        });
      }
    } finally {
      presentationTransitioning = false;
    }
  }
  let toolTourOpen = $state(false);
  let toolTourMode = $state<'organize' | 'full'>('full');
  let availableUpdate = $state<UpdateInfo | null>(null);
  let updateNoticeOpen = $state(false);

  function handleToggleOrganizeMode() {
    organizeMode = !organizeMode;
    if (organizeMode) {
      sidebarOpen = true;
      try {
        if (localStorage.getItem(ORGANIZE_TOUR_KEY) !== '1') {
          localStorage.setItem(ORGANIZE_TOUR_KEY, '1');
          toolTourMode = 'organize';
          setTimeout(() => {
            toolTourOpen = true;
          }, 80);
        }
      } catch {
        // ignore
      }
    }
  }

  function handleStartToolsTour() {
    if (tabs.length === 0) {
      showStatus($t.noRecentFiles, true);
      return;
    }
    showingHome = false;
    handleTourEnsureSidebar(true);
    toolTourMode = 'full';
    setTimeout(() => {
      toolTourOpen = true;
    }, 80);
  }

  function handleRemindUpdateLater() {
    updateNoticeOpen = false;
    try {
      localStorage.setItem(UPDATE_SNOOZE_KEY, String(Date.now() + 2 * 24 * 60 * 60 * 1000));
    } catch {
      // ignore
    }
  }

  function handleDontRemindUpdate() {
    updateNoticeOpen = false;
    if (availableUpdate) {
      try {
        localStorage.setItem(UPDATE_DISMISS_KEY, availableUpdate.latestVersion);
      } catch {
        // ignore
      }
    }
    settingsHintCustom = {
      title: $t.updateSettingsHintTitle,
      body: $t.updateSettingsHintBody,
    };
    setTimeout(() => {
      settingsHintOpen = true;
    }, 100);
  }

  function readLocalWalkthroughVersion(): number {
    try {
      const ver = Number(localStorage.getItem(WALKTHROUGH_VERSION_KEY) || '0') || 0;
      const legacy = localStorage.getItem(WALKTHROUGH_KEY) === '1' ? 1 : 0;
      return Math.max(ver, legacy);
    } catch {
      return 0;
    }
  }

  function readLocalPaletteOnboarded(): boolean {
    try {
      return localStorage.getItem(PALETTE_ONBOARD_KEY) === '1';
    } catch {
      return false;
    }
  }

  function persistOnboarding(next: { walkthroughVersion?: number; paletteOnboarded?: boolean }) {
    if (next.walkthroughVersion !== undefined) {
      persistedWalkthroughVersion = Math.max(persistedWalkthroughVersion, next.walkthroughVersion);
    }
    if (next.paletteOnboarded !== undefined) {
      persistedPaletteOnboarded = persistedPaletteOnboarded || next.paletteOnboarded;
    }
    try {
      localStorage.setItem(WALKTHROUGH_VERSION_KEY, String(persistedWalkthroughVersion));
      if (persistedWalkthroughVersion >= 1) {
        localStorage.setItem(WALKTHROUGH_KEY, '1');
      }
      if (persistedPaletteOnboarded) {
        localStorage.setItem(PALETTE_ONBOARD_KEY, '1');
      }
    } catch {
      // ignore
    }
    void saveOnboardingState({
      walkthroughVersion: persistedWalkthroughVersion,
      paletteOnboarded: persistedPaletteOnboarded,
    });
  }

  function shouldShowPaletteSetup(): boolean {
    return !persistedPaletteOnboarded && !readLocalPaletteOnboarded();
  }

  function handleConfirmPaletteSetup() {
    paletteSetupOpen = false;
    persistOnboarding({ paletteOnboarded: true });
    setTimeout(() => {
      settingsHintCustom = {};
      settingsHintOpen = true;
    }, 100);
  }

  function shouldShowWalkthrough(): boolean {
    return (
      onboardingHydrated &&
      Math.max(persistedWalkthroughVersion, readLocalWalkthroughVersion()) <
        CURRENT_WALKTHROUGH_VERSION
    );
  }

  async function maybeStartWalkthrough() {
    if (!shouldShowWalkthrough()) return;
    if (tabs.length === 0) return;
    showingHome = false;
    persistOnboarding({ walkthroughVersion: CURRENT_WALKTHROUGH_VERSION });
    walkthroughOpen = true;
  }

  async function handleStartTourManually() {
    paletteOpen = false;
    if (tabs.length === 0) {
      await handleOpenSample();
    } else {
      showingHome = false;
    }
    walkthroughOpen = true;
  }

  function handleFinishWalkthrough() {
    walkthroughOpen = false;
    restoreSidebarAfterTour();
    persistOnboarding({ walkthroughVersion: CURRENT_WALKTHROUGH_VERSION });
  }

  async function handleSelectInitialLanguage(choice: Language) {
    await setLanguage(choice);
    languageSetupOpen = false;
    if (shouldShowPaletteSetup()) {
      paletteSetupOpen = true;
    } else if (tabs.length > 0) {
      await maybeStartWalkthrough();
    }
  }

  $effect(() => {
    if (startupChecked) return;
    startupChecked = true;
    applyPalette(palette, theme);
    void (async () => {
      // Register external open & drag-drop listeners immediately to avoid startup event races
      if (isTauri()) {
        try {
          const { listen } = await import('@tauri-apps/api/event');
          await listen<string | string[]>('open-external-pdf', async (event) => {
            const incoming = normalizeExternalPdfPayload(event.payload);
            for (const p of incoming) {
              await openDiskPath(p);
            }
          });
        } catch {
          // ignore if event bridge unavailable
        }

        try {
          const { getCurrentWindow } = await import('@tauri-apps/api/window');
          await getCurrentWindow().onDragDropEvent(async (event) => {
            if (event.payload.type === 'drop') {
              const pdfPaths = (event.payload.paths ?? []).filter((p) =>
                p.toLowerCase().endsWith('.pdf'),
              );
              for (const p of pdfPaths) {
                await openDiskPath(p);
              }
            }
          });
        } catch {
          // ignore if window drag-drop bridge unavailable
        }
      }

      const installerLang = await getInitialLanguage();
      const resolved = await initLanguage(installerLang);

      const remoteOnboarding = await getOnboardingState();
      const localWalkthroughVer = readLocalWalkthroughVersion();
      const localPaletteDone = readLocalPaletteOnboarded();
      persistedWalkthroughVersion = Math.max(
        remoteOnboarding?.walkthroughVersion ?? 0,
        localWalkthroughVer,
      );
      persistedPaletteOnboarded = Boolean(
        remoteOnboarding?.paletteOnboarded || localPaletteDone,
      );
      onboardingHydrated = true;

      if (
        remoteOnboarding &&
        (persistedWalkthroughVersion > remoteOnboarding.walkthroughVersion ||
          (persistedPaletteOnboarded && !remoteOnboarding.paletteOnboarded))
      ) {
        persistOnboarding({
          walkthroughVersion: persistedWalkthroughVersion,
          paletteOnboarded: persistedPaletteOnboarded,
        });
      }

      if (isTauri()) {
        const paths = await getStartupFiles();
        for (const p of paths) {
          await openDiskPath(p);
        }
      }

      if (!resolved) {
        languageSetupOpen = true;
      } else if (shouldShowPaletteSetup()) {
        paletteSetupOpen = true;
      }

      // Background update check (shows bell dot & optional startup popup)
      void checkForUpdates()
        .then((info) => {
          if (!info.hasUpdate) return;
          availableUpdate = info;
          try {
            const dismissedVer = localStorage.getItem(UPDATE_DISMISS_KEY);
            const snoozeUntil = Number(localStorage.getItem(UPDATE_SNOOZE_KEY) || '0');
            if (dismissedVer === info.latestVersion) return;
            if (Date.now() < snoozeUntil) return;
          } catch {
            // ignore
          }
          if (!languageSetupOpen && !paletteSetupOpen) {
            updateNoticeOpen = true;
          }
        })
        .catch(() => {
          // silent offline ignore
        });
      // Stay on Home Screen on startup unless a PDF was opened via file association!
    })();
  });

  let paletteOpen = $state(false);
  let searchOpen = $state(false);
  let toolsOpen = $state(false);
  let toolsInitialTab = $state<ToolsTab>('merge');
  let metadataOpen = $state(false);
  let formsOpen = $state(false);
  let signatureOpen = $state(false);
  let protectOpen = $state(false);
  let protectInitialTab = $state<ProtectTab>('encrypt');
  let editStudioOpen = $state(false);
  let compareOpen = $state(false);
  let batchOpen = $state(false);
  let convertOpen = $state(false);
  let certSignOpen = $state(false);
  let updateOpen = $state(false);
  let settingsOpen = $state(false);
  let bookView = $state(false);

  // Password prompt when opening an encrypted PDF
  let passwordPrompt = $state<{ name: string; bytes: Uint8Array; filePath?: string } | null>(null);
  let passwordInput = $state('');
  let passwordError = $state('');

  let toast = $state<{ message: string; isError: boolean } | null>(null);
  let toastTimer: ReturnType<typeof setTimeout> | null = null;

  let viewportRef = $state<PdfViewport | null>(null);

  const docCache = new Map<string, LoadedPdfDocument>();
  let activeDoc = $state<LoadedPdfDocument | null>(null);
  let activeOutline = $state<OutlineItem[]>([]);

  const activeTab = $derived(tabs.find((item) => item.id === activeTabId) ?? null);
  const canUndo = $derived.by(() => {
    void historyTick;
    return activeTab ? (undoStacks.get(activeTab.id)?.length ?? 0) > 0 : false;
  });
  const canRedo = $derived.by(() => {
    void historyTick;
    return activeTab ? (redoStacks.get(activeTab.id)?.length ?? 0) > 0 : false;
  });

  function showStatus(message: string, isError = false) {
    if (toastTimer) clearTimeout(toastTimer);
    toast = { message, isError };
    toastTimer = setTimeout(() => {
      toast = null;
    }, 3200);
  }

  function persistSession() {
    saveSessionPaths(tabs.map((item) => item.filePath).filter((p): p is string => Boolean(p)));
  }

  function applyTheme(next: ThemeMode) {
    theme = next;
    applyPalette(palette, next);
  }

  function handleSelectPalette(next: PaletteId) {
    palette = next;
    applyPalette(next, theme);
  }

  function handleToggleTheme() {
    applyTheme(theme === 'dark' ? 'light' : 'dark');
  }

  function handleCycleFilter() {
    const order: ReadingFilter[] = ['original', 'sepia', 'soft-invert'];
    readingFilter = order[(order.indexOf(readingFilter) + 1) % order.length];
  }

  /**
   * Keeps ONLY the active tab's PDFDocumentProxy alive in RAM; inactive tabs sleep
   * and re-hydrate cleanly from bytes when selected again.
   */
  function sleepInactiveDocs(keepTabId: string | null) {
    for (const [id, doc] of docCache.entries()) {
      if (id !== keepTabId) {
        docCache.delete(id);
        void doc.destroy();
      }
    }
  }

  async function activateTabDocument(tab: PdfTab | null) {
    if (!tab) {
      sleepInactiveDocs(null);
      activeDoc = null;
      activeOutline = [];
      return;
    }
    sleepInactiveDocs(tab.id);
    let doc = docCache.get(tab.id);
    if (!doc) {
      doc = await loadPdfDocument(tab.bytes, tab.password);
      docCache.set(tab.id, doc);
    }
    activeDoc = doc;
    activeOutline = await extractOutline(doc);
  }

  async function replaceTabBytes(
    tabId: string,
    nextBytes: Uint8Array,
    options: {
      dirty?: boolean;
      annotations?: AnnotationItem[];
      currentPage?: number;
      rotationByPage?: Record<number, number>;
      filePath?: string;
    } = {},
  ) {
    const oldDoc = docCache.get(tabId);
    const nextDoc = await loadPdfDocument(nextBytes);
    docCache.set(tabId, nextDoc);
    if (oldDoc) void oldDoc.destroy();

    const nextCount = nextDoc.numPages;
    tabs = tabs.map((item) => {
      if (item.id !== tabId) return item;
      const clampedPage = Math.min(Math.max(1, options.currentPage ?? item.currentPage), nextCount);
      return {
        ...item,
        bytes: nextBytes,
        pageCount: nextCount,
        currentPage: clampedPage,
        dirty: options.dirty ?? item.dirty,
        annotations: options.annotations ?? item.annotations,
        rotationByPage: options.rotationByPage ?? {},
        filePath: options.filePath !== undefined ? options.filePath : item.filePath,
      };
    });

    if (activeTabId === tabId) {
      activeDoc = nextDoc;
      activeOutline = await extractOutline(nextDoc);
    }
    persistSession();
  }

  async function openTabFromBytes(
    name: string,
    bytes: Uint8Array,
    filePath?: string,
    password?: string,
  ) {
    let doc: LoadedPdfDocument;
    try {
      doc = await loadPdfDocument(bytes, password);
    } catch (err) {
      const errName = (err as { name?: string })?.name ?? '';
      if (errName === 'PasswordException') {
        passwordPrompt = { name, bytes, filePath };
        passwordError = password ? $t.errorDecrypt : '';
        return;
      }
      throw err;
    }

    // Landscape auto-fit: initial estimate before viewport mounts
    let initialZoom = 1;
    let firstPageDims: { width: number; height: number } | null = null;
    try {
      const dims = await getPageDimensions(doc, 1);
      firstPageDims = dims;
      if (dims.width > dims.height) {
        const avail = viewportRef?.getContainerSize() ?? {
          width: Math.max(480, window.innerWidth - 360),
          height: Math.max(360, window.innerHeight - 140),
        };
        initialZoom = Number(
          Math.min(1, Math.max(0.15, Math.min(avail.width / Math.max(1, dims.width), avail.height / Math.max(1, dims.height)))).toFixed(2),
        );
      }
    } catch {
      initialZoom = 1;
    }

    const id = `tab-${Date.now()}-${Math.random().toString(36).slice(2, 7)}`;
    const newTab: PdfTab = {
      id,
      title: name,
      filePath,
      bytes,
      pageCount: doc.numPages,
      currentPage: 1,
      zoom: initialZoom,
      dirty: false,
      annotations: [],
      rotationByPage: {},
      password,
    };
    sleepInactiveDocs(id);
    docCache.set(id, doc);
    tabs = [...tabs, newTab];
    activeTabId = id;
    showingHome = false;
    activeDoc = doc;
    activeOutline = await extractOutline(doc);

    // Re-measure true viewport size after mount so landscape/wide PDFs fit cleanly without left-edge crop
    if (firstPageDims) {
      const measuredDims = firstPageDims;
      requestAnimationFrame(() => {
        requestAnimationFrame(() => {
          if (activeTabId !== id || !viewportRef) return;
          const avail = viewportRef.getContainerSize();
          const isLandscape = measuredDims.width > measuredDims.height;
          if (isLandscape || measuredDims.width > avail.width) {
            const fitZoom = Number(
              Math.min(
                1,
                Math.max(
                  0.15,
                  Math.min(
                    avail.width / Math.max(1, measuredDims.width),
                    isLandscape ? avail.height / Math.max(1, measuredDims.height) : 1,
                  ),
                ),
              ).toFixed(2),
            );
            tabs = tabs.map((item) =>
              item.id === id && item.zoom !== fitZoom ? { ...item, zoom: fitZoom } : item,
            );
            viewportRef.resetScrollOrigin();
          }
        });
      });
    }

    const thumbnailDataUrl = await renderFirstPageThumbnailDataUrl(doc);
    recentFiles = recordRecentFile({ name, filePath, pageCount: doc.numPages, thumbnailDataUrl });
    persistSession();
    // Show guided walkthrough only if the current walkthrough version hasn't been seen yet
    if (shouldShowWalkthrough() && !languageSetupOpen) {
      persistOnboarding({ walkthroughVersion: CURRENT_WALKTHROUGH_VERSION });
      setTimeout(() => {
        walkthroughOpen = true;
      }, 120);
    }
  }

  async function submitPassword() {
    if (!passwordPrompt) return;
    const { name, bytes, filePath } = passwordPrompt;
    const pw = passwordInput;
    passwordPrompt = null;
    passwordInput = '';
    passwordError = '';
    try {
      await openTabFromBytes(name, bytes, filePath, pw);
    } catch {
      showStatus($t.errorDecrypt, true);
    }
  }

  async function openDiskPath(filePath: string) {
    if (!isTauri()) {
      showStatus($t.desktopOnlyNote, true);
      return;
    }
    try {
      const data = await readPdfFile(filePath);
      const parts = filePath.split(/[/\\]/);
      const name = parts[parts.length - 1] || 'document.pdf';
      await openTabFromBytes(name, data, filePath);
    } catch (err) {
      console.error('[PDFCake] Failed to open disk PDF:', filePath, err);
      showStatus($t.errorOpen, true);
    }
  }

  async function handleOpenFiles() {
    try {
      const files = await openPdfFiles(true);
      for (const file of files) {
        await openTabFromBytes(file.name, file.bytes, file.filePath);
      }
    } catch {
      showStatus($t.errorOpen, true);
    }
  }

  async function handleOpenSample() {
    try {
      const { createSamplePdf } = await import('./lib/pdf/webOps');
      const bytes = await createSamplePdf();
      await openTabFromBytes('pdfcake-sample-guide.pdf', bytes);
    } catch {
      showStatus($t.errorOpen, true);
    }
  }

  async function handleOpenRecent(entry: RecentFileEntry) {
    if (entry.filePath) {
      await openDiskPath(entry.filePath);
    } else if (entry.name === 'pdfcake-sample-guide.pdf') {
      await handleOpenSample();
    } else {
      showStatus($t.desktopOnlyNote, true);
    }
  }

  async function handleRestoreSession() {
    for (const p of sessionPaths) {
      await openDiskPath(p);
    }
  }

  async function handleDropFiles(files: File[]) {
    for (const file of files) {
      try {
        const buffer = await file.arrayBuffer();
        await openTabFromBytes(file.name, new Uint8Array(buffer));
      } catch {
        showStatus($t.errorOpen, true);
      }
    }
  }

  async function handleSelectTab(id: string) {
    viewportRef?.saveScrollPosition(activeTabId ?? undefined);
    showingHome = false;
    if (id === activeTabId) return;
    activeTabId = id;
    const tab = tabs.find((item) => item.id === id) ?? null;
    await activateTabDocument(tab);
  }

  function handleReorderTabs(fromIndex: number, toIndex: number) {
    if (
      fromIndex === toIndex ||
      fromIndex < 0 ||
      toIndex < 0 ||
      fromIndex >= tabs.length ||
      toIndex >= tabs.length
    ) {
      return;
    }
    const next = [...tabs];
    const [moved] = next.splice(fromIndex, 1);
    next.splice(toIndex, 0, moved);
    tabs = next;
  }

  async function handleCloseTab(id: string) {
    const idx = tabs.findIndex((item) => item.id === id);
    if (idx === -1) return;

    const oldDoc = docCache.get(id);
    docCache.delete(id);
    if (oldDoc) void oldDoc.destroy();

    const remaining = tabs.filter((item) => item.id !== id);
    tabs = remaining;

    if (activeTabId === id) {
      const fallback = remaining[Math.max(0, idx - 1)] ?? null;
      if (presentationMode) {
        void exitPresentationMode();
      }
      activeTabId = fallback ? fallback.id : null;
      await activateTabDocument(fallback);
    }
    persistSession();
  }

  function handleJumpPage(page: number) {
    if (!activeTab || !Number.isFinite(page)) return;
    const clamped = Math.min(Math.max(1, page), activeTab.pageCount);
    if (clamped !== activeTab.currentPage) {
      tabs = tabs.map((item) =>
        item.id === activeTab.id ? { ...item, currentPage: clamped } : item,
      );
    }
    viewportRef?.scrollToPage(clamped, presentationMode);
  }

  function handleCurrentPageChange(page: number) {
    if (!activeTab || activeTab.currentPage === page) return;
    tabs = tabs.map((item) =>
      item.id === activeTab.id ? { ...item, currentPage: page } : item,
    );
  }

  function handleZoomChange(zoom: number) {
    if (!activeTab) return;
    const clamped = clampZoom(zoom);
    if (!shouldCommitZoomChange(activeTab.zoom, clamped)) return;
    const anchorPage = activeTab.currentPage;
    tabs = tabs.map((item) => (item.id === activeTab.id ? { ...item, zoom: clamped } : item));
    viewportRef?.anchorToPageAfterZoom(anchorPage);
  }

  async function handleFitWidth() {
    if (!activeTab || !activeDoc) return;
    const anchorPage = activeTab.currentPage;
    const dims = await getPageDimensions(
      activeDoc,
      anchorPage,
      activeTab.rotationByPage[anchorPage] ?? 0,
    );
    const avail = viewportRef?.getContainerSize() ?? { width: 760, height: 640 };
    const isLandscape = dims.width > dims.height;
    const rawFit = isLandscape
      ? Math.min(avail.width / Math.max(1, dims.width), avail.height / Math.max(1, dims.height))
      : avail.width / Math.max(1, dims.width);
    const fit = Math.min(2.5, Math.max(0.15, rawFit));
    handleZoomChange(Number(fit.toFixed(2)));
  }

  async function handleRotatePage(pageNum: number) {
    if (!activeTab) return;
    try {
      const plan: PagePlanItem[] = Array.from({ length: activeTab.pageCount }, (_, i) => ({
        sourcePage: i + 1,
        rotation: i + 1 === pageNum ? 90 : 0,
      }));
      const nextBytes = await transformPages({ bytes: activeTab.bytes }, plan);
      await replaceTabBytes(activeTab.id, nextBytes, { dirty: true });
      showStatus($t.statusRotated);
    } catch {
      showStatus($t.errorSave, true);
    }
  }

  async function handleDeletePage(pageNum: number) {
    if (!activeTab) return;
    if (activeTab.pageCount <= 1) {
      showStatus($t.cannotDeleteLastPage, true);
      return;
    }
    try {
      const plan: PagePlanItem[] = [];
      for (let p = 1; p <= activeTab.pageCount; p++) {
        if (p !== pageNum) plan.push({ sourcePage: p, rotation: 0 });
      }
      const nextBytes = await transformPages({ bytes: activeTab.bytes }, plan);
      const nextAnnotations = activeTab.annotations
        .filter((a) => a.page !== pageNum)
        .map((a) => (a.page > pageNum ? { ...a, page: a.page - 1 } : a));
      await replaceTabBytes(activeTab.id, nextBytes, {
        dirty: true,
        annotations: nextAnnotations,
        currentPage: Math.min(activeTab.currentPage, activeTab.pageCount - 1),
      });
      showStatus($t.statusDeleted);
    } catch {
      showStatus($t.errorSave, true);
    }
  }

  async function handleApplyPageOrder(order: number[]): Promise<boolean> {
    if (!activeTab || order.length !== activeTab.pageCount) return false;
    if (order.every((p, idx) => p === idx + 1)) return false;
    try {
      const pageRemap = new Map<number, number>();
      order.forEach((orig, idx) => pageRemap.set(orig, idx + 1));

      const plan: PagePlanItem[] = order.map((src) => ({ sourcePage: src, rotation: 0 }));
      const nextBytes = await transformPages({ bytes: activeTab.bytes }, plan);
      const nextAnnotations = activeTab.annotations.map((a) => ({
        ...a,
        page: pageRemap.get(a.page) ?? a.page,
      }));
      await replaceTabBytes(activeTab.id, nextBytes, {
        dirty: true,
        annotations: nextAnnotations,
        currentPage: 1,
      });
      showStatus($t.statusReordered);
      return true;
    } catch {
      showStatus($t.errorSave, true);
      return false;
    }
  }

  async function handleSaveOrganize(order: number[]) {
    await handleApplyPageOrder(order);
    await handleSave(false);
    organizeMode = false;
  }

  async function handleReorderPages(fromPage: number, toPage: number) {
    if (!activeTab || fromPage === toPage) return;
    const order = Array.from({ length: activeTab.pageCount }, (_, i) => i + 1);
    const [moved] = order.splice(fromPage - 1, 1);
    order.splice(toPage - 1, 0, moved);
    await handleApplyPageOrder(order);
  }

  async function handleExtractSinglePage(pageNum: number) {
    if (!activeTab) return;
    try {
      const extracted = await splitPdf({ bytes: activeTab.bytes }, [pageNum]);
      const stem = activeTab.title.replace(/\.pdf$/i, '');
      await openTabFromBytes(`${stem}-p${pageNum}.pdf`, extracted);
      showStatus($t.statusExtracted);
    } catch {
      showStatus($t.errorSplit, true);
    }
  }

  function pushUndoSnapshot(tab: PdfTab) {
    const stack = undoStacks.get(tab.id) ?? [];
    stack.push(tab.annotations.map((a) => ({ ...a })));
    if (stack.length > 50) stack.shift();
    undoStacks.set(tab.id, stack);
    redoStacks.set(tab.id, []);
    historyTick += 1;
  }

  function handleAddAnnotation(item: AnnotationItem) {
    if (!activeTab) return;
    pushUndoSnapshot(activeTab);
    tabs = tabs.map((tab) =>
      tab.id === activeTab.id
        ? { ...tab, annotations: [...tab.annotations, item], dirty: true }
        : tab,
    );
  }

  function handleUpdateAnnotation(id: string, patch: Partial<AnnotationItem>) {
    if (!activeTab) return;
    tabs = tabs.map((tab) =>
      tab.id === activeTab.id
        ? {
            ...tab,
            annotations: tab.annotations.map((a) => (a.id === id ? { ...a, ...patch } : a)),
            dirty: true,
          }
        : tab,
    );
  }

  function handleDeleteAnnotation(id: string) {
    if (!activeTab) return;
    pushUndoSnapshot(activeTab);
    tabs = tabs.map((tab) =>
      tab.id === activeTab.id
        ? {
            ...tab,
            annotations: tab.annotations.filter((a) => a.id !== id),
            dirty: true,
          }
        : tab,
    );
  }

  function handleUndoAnnotation() {
    if (!activeTab) return;
    const undo = undoStacks.get(activeTab.id) ?? [];
    if (undo.length === 0) {
      if (activeTab.annotations.length === 0) return;
      tabs = tabs.map((tab) =>
        tab.id === activeTab.id
          ? { ...tab, annotations: tab.annotations.slice(0, -1), dirty: true }
          : tab,
      );
      return;
    }
    const prev = undo.pop()!;
    const redo = redoStacks.get(activeTab.id) ?? [];
    redo.push(activeTab.annotations.map((a) => ({ ...a })));
    undoStacks.set(activeTab.id, undo);
    redoStacks.set(activeTab.id, redo);
    historyTick += 1;
    tabs = tabs.map((tab) =>
      tab.id === activeTab.id ? { ...tab, annotations: prev, dirty: true } : tab,
    );
  }

  function handleRedoAnnotation() {
    if (!activeTab) return;
    const redo = redoStacks.get(activeTab.id) ?? [];
    if (redo.length === 0) return;
    const next = redo.pop()!;
    const undo = undoStacks.get(activeTab.id) ?? [];
    undo.push(activeTab.annotations.map((a) => ({ ...a })));
    undoStacks.set(activeTab.id, undo);
    redoStacks.set(activeTab.id, redo);
    historyTick += 1;
    tabs = tabs.map((tab) =>
      tab.id === activeTab.id ? { ...tab, annotations: next, dirty: true } : tab,
    );
  }

  function handleClearPageAnnotations(pageNum: number) {
    if (!activeTab) return;
    pushUndoSnapshot(activeTab);
    tabs = tabs.map((tab) =>
      tab.id === activeTab.id
        ? {
            ...tab,
            annotations: tab.annotations.filter((a) => a.page !== pageNum),
            dirty: true,
          }
        : tab,
    );
  }

  function handleOpenInteractiveWatermark() {
    if (!activeTab) return;
    watermarkDraft = {
      kind: 'text',
      text: 'CONFIDENTIAL',
      color: editColor,
      fontSize: 32,
      rotation: -35,
      opacity: 0.35,
      x: 0.5,
      y: 0.5,
      scale: 1,
      applyAllPages: true,
    };
  }

  async function handleCommitWatermark(draft: InteractiveWatermarkDraft) {
    if (!activeTab) return;
    try {
      const { PDFDocument, StandardFonts, degrees, rgb } = await import('pdf-lib');
      const doc = await PDFDocument.load(activeTab.bytes, { updateMetadata: false });
      const pages = doc.getPages();
      const targetIndices = draft.applyAllPages
        ? pages.map((_, i) => i)
        : [Math.min(Math.max(0, activeTab.currentPage - 1), pages.length - 1)];

      const hexToRgb = (hex: string) => {
        const clean = hex.replace('#', '');
        const r = parseInt(clean.slice(0, 2) || 'ba', 16) / 255;
        const g = parseInt(clean.slice(2, 4) || '12', 16) / 255;
        const b = parseInt(clean.slice(4, 6) || '00', 16) / 255;
        return rgb(r, g, b);
      };

      if (draft.kind === 'image' && draft.imageDataUrl) {
        const base64 = draft.imageDataUrl.split(',')[1] ?? '';
        const raw = Uint8Array.from(atob(base64), (c) => c.charCodeAt(0));
        const img = draft.imageMime?.includes('jpeg')
          ? await doc.embedJpg(raw)
          : await doc.embedPng(raw);
        for (const idx of targetIndices) {
          const p = pages[idx];
          const { width, height } = p.getSize();
          const drawW = Math.min(width * 0.85, 160 * draft.scale);
          const drawH = (img.height / Math.max(1, img.width)) * drawW;
          p.drawImage(img, {
            x: width * draft.x - drawW / 2,
            y: height * (1 - draft.y) - drawH / 2,
            width: drawW,
            height: drawH,
            opacity: draft.opacity,
            rotate: degrees(-draft.rotation),
          });
        }
      } else {
        const font = await doc.embedFont(StandardFonts.HelveticaBold);
        const safeText = (draft.text || 'WATERMARK').replace(/[^\x20-\x7E]/g, '?');
        const size = Math.max(8, draft.fontSize * draft.scale);
        const textWidth = font.widthOfTextAtSize(safeText, size);
        for (const idx of targetIndices) {
          const p = pages[idx];
          const { width, height } = p.getSize();
          p.drawText(safeText, {
            x: width * draft.x - textWidth / 2,
            y: height * (1 - draft.y) - size / 3,
            size,
            font,
            color: hexToRgb(draft.color),
            opacity: draft.opacity,
            rotate: degrees(-draft.rotation),
          });
        }
      }
      const nextBytes = await doc.save();
      watermarkDraft = null;
      await replaceTabBytes(activeTab.id, nextBytes, { dirty: true });
      showStatus($t.statusSaved);
    } catch {
      showStatus($t.errorSave, true);
    }
  }

  async function handleApplyRedactions() {
    if (!activeTab || !activeDoc) return;
    const redactions = activeTab.annotations.filter((a) => a.type === 'redact');
    if (redactions.length === 0) return;
    try {
      const { applyPermanentRedaction } = await import('./lib/pdf/webOps');
      const redactedBytes = await applyPermanentRedaction(
        activeTab.bytes,
        redactions,
        (pageNum, pageRects) =>
          renderPageWithRedactionsPngBytes(
            activeDoc!,
            pageNum,
            pageRects,
            2,
            activeTab.rotationByPage[pageNum] ?? 0,
          ),
      );
      const remaining = activeTab.annotations.filter((a) => a.type !== 'redact');
      await replaceTabBytes(activeTab.id, redactedBytes, {
        dirty: true,
        annotations: remaining,
      });
      activeTool = 'cursor';
      showStatus($t.statusRedacted);
    } catch {
      showStatus($t.errorRedact, true);
    }
  }

  async function handleSave(saveAs = false): Promise<boolean> {
    if (!activeTab || saving) return false;
    saving = true;
    try {
      const outputBytes =
        activeTab.annotations.length > 0
          ? await applyAnnotations(activeTab.bytes, activeTab.annotations)
          : activeTab.bytes;
      const savedPath = await savePdfBytes(
        outputBytes,
        activeTab.title,
        saveAs ? undefined : activeTab.filePath,
      );
      if (savedPath) {
        await replaceTabBytes(activeTab.id, outputBytes, {
          dirty: false,
          annotations: [],
          filePath: activeTab.filePath ? savedPath : undefined,
        });
        showStatus($t.statusSaved);
        return true;
      }
      return false;
    } catch {
      showStatus($t.errorSave, true);
      return false;
    } finally {
      saving = false;
    }
  }

  async function handleQuickStripMetadata() {
    if (!activeTab) return;
    try {
      const clean = await stripMetadata({
        bytes: activeTab.bytes,
        filePath: activeTab.filePath,
      });
      const stem = activeTab.title.replace(/\.pdf$/i, '');
      const saved = await savePdfBytes(clean, `${stem}-clean.pdf`);
      if (saved) {
        await replaceTabBytes(activeTab.id, clean, { dirty: false });
        showStatus($t.statusStripped);
      }
    } catch {
      showStatus($t.errorMetadata, true);
    }
  }

  async function handlePrint() {
    if (!activeTab || !activeDoc) return;
    paletteOpen = false;
    toolsOpen = false;
    metadataOpen = false;
    formsOpen = false;
    signatureOpen = false;
    protectOpen = false;
    editStudioOpen = false;
    compareOpen = false;
    batchOpen = false;
    convertOpen = false;
    certSignOpen = false;
    updateOpen = false;
    showStatus($t.loading);
    try {
      await printPdfDocument(activeDoc, activeTab.rotationByPage);
    } catch {
      showStatus($t.errorSave, true);
    }
  }

  function openTools(tab: ToolsTab = 'merge') {
    toolsInitialTab = tab;
    toolsOpen = true;
  }

  function openProtect(tab: ProtectTab = 'encrypt') {
    protectInitialTab = tab;
    protectOpen = true;
  }

  function handleCommand(id: CommandId) {
    switch (id) {
      case 'open':
        void handleOpenFiles();
        break;
      case 'open-sample':
        void handleOpenSample();
        break;
      case 'home':
        if (presentationMode) void exitPresentationMode();
        showingHome = true;
        break;
      case 'merge':
        openTools('merge');
        break;
      case 'split':
        openTools('split');
        break;
      case 'compress':
        openTools('compress');
        break;
      case 'edit-studio':
        editStudioOpen = true;
        break;
      case 'convert':
        convertOpen = true;
        break;
      case 'compare':
        compareOpen = true;
        break;
      case 'batch':
        batchOpen = true;
        break;
      case 'cert-sign':
        certSignOpen = true;
        break;
      case 'book-view':
        if (!presentationMode) bookView = !bookView;
        break;
      case 'check-updates':
        updateOpen = true;
        break;
      case 'settings':
        settingsOpen = true;
        break;
      case 'tour':
        void handleStartTourManually();
        break;
      case 'forms':
        formsOpen = true;
        break;
      case 'signature':
        signatureOpen = true;
        break;
      case 'protect':
        openProtect('encrypt');
        break;
      case 'redact':
        activeTool = 'redact';
        break;
      case 'ocr':
        openProtect('ocr');
        break;
      case 'export-image':
        openTools('export');
        break;
      case 'metadata':
        metadataOpen = true;
        break;
      case 'strip-metadata':
        void handleQuickStripMetadata();
        break;
      case 'rotate-current':
        if (activeTab) void handleRotatePage(activeTab.currentPage);
        break;
      case 'cycle-filter':
        handleCycleFilter();
        break;
      case 'toggle-theme':
        handleToggleTheme();
        break;
      case 'toggle-lang':
        toggleLanguage();
        break;
      case 'save':
        void handleSave(false);
        break;
      case 'save-as':
        void handleSave(true);
        break;
      case 'print':
        handlePrint();
        break;
      case 'close-tab':
        if (activeTab) void handleCloseTab(activeTab.id);
        break;
    }
  }

  function handleGlobalKeydown(event: KeyboardEvent) {
    const mod = event.ctrlKey || event.metaKey;
    const key = event.key.toLowerCase();

    // Native desktop guards: block WebView reload (F5 / Ctrl+R)
    if (event.key === 'F5' || (mod && key === 'r')) {
      event.preventDefault();
      return;
    }

    // Intercept Ctrl+Plus / Ctrl+Minus / Ctrl+0 for PDF zoom (not WebView UI scale)
    if (mod && (event.key === '+' || event.key === '=')) {
      if (activeTab) {
        event.preventDefault();
        handleZoomChange(Number(Math.min(3, activeTab.zoom + 0.15).toFixed(2)));
      }
      return;
    }
    if (mod && event.key === '-') {
      if (activeTab) {
        event.preventDefault();
        handleZoomChange(Number(Math.max(0.15, activeTab.zoom - 0.15).toFixed(2)));
      }
      return;
    }
    if (mod && event.key === '0') {
      if (activeTab) {
        event.preventDefault();
        handleZoomChange(1);
      }
      return;
    }

    if (mod && (key === 'k' || key === 't')) {
      event.preventDefault();
      paletteOpen = !paletteOpen;
      return;
    }
    if (mod && key === 'b') {
      event.preventDefault();
      handleToggleSidebar();
      return;
    }
    if (mod && key === 'z') {
      const targetEl = event.target as HTMLElement | null;
      const isField =
        targetEl?.tagName === 'INPUT' ||
        targetEl?.tagName === 'TEXTAREA' ||
        targetEl?.isContentEditable;
      if (!isField && activeTab && !showingHome) {
        event.preventDefault();
        if (event.shiftKey) handleRedoAnnotation();
        else handleUndoAnnotation();
      }
      return;
    }
    if (mod && key === 'y') {
      const targetEl = event.target as HTMLElement | null;
      const isField =
        targetEl?.tagName === 'INPUT' ||
        targetEl?.tagName === 'TEXTAREA' ||
        targetEl?.isContentEditable;
      if (!isField && activeTab && !showingHome) {
        event.preventDefault();
        handleRedoAnnotation();
      }
      return;
    }
    if (mod && key === 'o') {
      event.preventDefault();
      void handleOpenFiles();
      return;
    }
    if (mod && key === 's') {
      event.preventDefault();
      if (activeTab) void handleSave(event.shiftKey);
      return;
    }
    if (mod && key === 'p') {
      if (activeTab) {
        event.preventDefault();
        handlePrint();
      }
      return;
    }
    if (mod && key === 'f') {
      if (activeTab && !showingHome) {
        event.preventDefault();
        searchOpen = true;
      }
      return;
    }

    const target = event.target as HTMLElement | null;
    const isEditing =
      target?.tagName === 'INPUT' ||
      target?.tagName === 'TEXTAREA' ||
      target?.tagName === 'SELECT' ||
      target?.isContentEditable;

    if (!isEditing && !mod && !showingHome && activeTab) {
      if (event.key === 'ArrowDown') {
        event.preventDefault();
        viewportRef?.scrollByDelta(110);
        return;
      }
      if (event.key === 'ArrowUp') {
        event.preventDefault();
        viewportRef?.scrollByDelta(-110);
        return;
      }
      if (event.key === 'PageDown') {
        event.preventDefault();
        handleJumpPage(activeTab.currentPage + 1);
        return;
      }
      if (event.key === 'PageUp') {
        event.preventDefault();
        handleJumpPage(activeTab.currentPage - 1);
        return;
      }
      if (!bookView) {
        if (event.key === 'ArrowRight') {
          event.preventDefault();
          handleJumpPage(activeTab.currentPage + 1);
          return;
        }
        if (event.key === 'ArrowLeft') {
          event.preventDefault();
          handleJumpPage(activeTab.currentPage - 1);
          return;
        }
      }
    }

    const hasOpenModal =
      paletteOpen ||
      toolsOpen ||
      metadataOpen ||
      formsOpen ||
      signatureOpen ||
      protectOpen ||
      editStudioOpen ||
      compareOpen ||
      batchOpen ||
      convertOpen ||
      certSignOpen ||
      updateOpen ||
      updateNoticeOpen ||
      settingsOpen ||
      Boolean(passwordPrompt) ||
      walkthroughOpen ||
      toolTourOpen ||
      settingsHintOpen;

    if (!isEditing && !showingHome && activeTab && !hasOpenModal) {
      const isTogglePresentation =
        (!isMac && event.key === 'F12' && !event.ctrlKey && !event.altKey && !event.shiftKey && !event.metaKey) ||
        (isMac && event.metaKey && !event.ctrlKey && !event.altKey && !event.shiftKey && key === 'l');
      if (isTogglePresentation) {
        event.preventDefault();
        if (presentationMode) void exitPresentationMode();
        else void enterPresentationMode();
        return;
      }
    }

    if (!isEditing && event.shiftKey && !mod && key === 'i') {
      event.preventDefault();
      handleCycleFilter();
      return;
    }

    if (event.key === 'Escape') {
      if (paletteOpen) paletteOpen = false;
      else if (toolsOpen) toolsOpen = false;
      else if (metadataOpen) metadataOpen = false;
      else if (formsOpen) formsOpen = false;
      else if (signatureOpen) signatureOpen = false;
      else if (protectOpen) protectOpen = false;
      else if (editStudioOpen) editStudioOpen = false;
      else if (compareOpen) compareOpen = false;
      else if (batchOpen) batchOpen = false;
      else if (convertOpen) convertOpen = false;
      else if (certSignOpen) certSignOpen = false;
      else if (updateOpen) updateOpen = false;
      else if (updateNoticeOpen) updateNoticeOpen = false;
      else if (settingsOpen) settingsOpen = false;
      else if (passwordPrompt) passwordPrompt = null;
      else if (walkthroughOpen) handleFinishWalkthrough();
      else if (toolTourOpen) {
        toolTourOpen = false;
        restoreSidebarAfterTour();
      }
      else if (settingsHintOpen) settingsHintOpen = false;
      else if (searchOpen) searchOpen = false;
      else if (presentationMode) {
        event.preventDefault();
        void exitPresentationMode();
      }
    }
  }
</script>

<svelte:window
  onkeydown={handleGlobalKeydown}
  oncontextmenu={(e) => {
    const target = e.target as HTMLElement | null;
    if (
      target?.tagName === 'INPUT' ||
      target?.tagName === 'TEXTAREA' ||
      target?.isContentEditable
    ) {
      return;
    }
    e.preventDefault();
  }}
  ondragover={(e) => {
    if (e.dataTransfer?.types.includes('Files')) e.preventDefault();
  }}
  ondrop={(e) => {
    e.preventDefault();
    const files = Array.from(e.dataTransfer?.files ?? []).filter(
      (f) => f.type === 'application/pdf' || f.name.toLowerCase().endsWith('.pdf'),
    );
    if (files.length > 0) {
      void handleDropFiles(files);
    }
  }}
/>

<div class="flex h-screen w-screen flex-col overflow-hidden bg-canvas text-ink">
  {#if !presentationMode}
  <TopBar
    {tabs}
    {activeTab}
    {showingHome}
    {theme}
    {readingFilter}
    {sidebarOpen}
    {editRibbonOpen}
    {organizeMode}
    updateAvailable={Boolean(availableUpdate?.hasUpdate)}
    {saving}
    {canUndo}
    {canRedo}
    {editFontSize}
    {editBold}
    {editColor}
    onGoHome={() => {
      viewportRef?.saveScrollPosition(activeTabId ?? undefined);
      showingHome = true;
    }}
    onToggleSidebar={handleToggleSidebar}
    onToggleEditRibbon={() => (editRibbonOpen = !editRibbonOpen)}
    onToggleOrganizeMode={handleToggleOrganizeMode}
    onEditPdfText={() => {
      activeTool = activeTool === 'edit-text' ? 'cursor' : 'edit-text';
      showingHome = false;
    }}
    onOpenUpdateNotice={() => {
      if (availableUpdate?.hasUpdate) updateNoticeOpen = true;
      else updateOpen = true;
    }}
    onEditFontSizeChange={(s) => (editFontSize = Math.min(72, Math.max(8, s)))}
    onEditBoldToggle={() => (editBold = !editBold)}
    onEditColorChange={(c) => (editColor = c)}
    onUndo={handleUndoAnnotation}
    onRedo={handleRedoAnnotation}
    onQuickTool={(tool) => {
      activeTool = tool;
      showingHome = false;
    }}
    onOpenWatermark={handleOpenInteractiveWatermark}
    onSelectTab={handleSelectTab}
    onReorderTabs={handleReorderTabs}
    onCloseTab={handleCloseTab}
    onOpenFiles={handleOpenFiles}
    onOpenTools={openTools}
    onOpenEditStudio={() => (editStudioOpen = true)}
    onOpenConvert={() => (convertOpen = true)}
    onOpenCompare={() => (compareOpen = true)}
    onOpenBatch={() => (batchOpen = true)}
    onOpenCertSign={() => (certSignOpen = true)}
    onOpenUpdates={() => (updateOpen = true)}
    onOpenForms={() => (formsOpen = true)}
    onOpenSignature={() => (signatureOpen = true)}
    onOpenProtect={openProtect}
    onOpenMetadata={() => (metadataOpen = true)}
    onOpenSearch={() => (searchOpen = true)}
    onOpenPalette={() => (paletteOpen = true)}
    onCycleFilter={handleCycleFilter}
    onToggleTheme={handleToggleTheme}
    onSave={() => void handleSave(false)}
    onSaveAs={() => void handleSave(true)}
    onPrint={handlePrint}
    onStartTour={() => void handleStartTourManually()}
    onOpenSettings={() => (settingsOpen = true)}
  />
  {/if}

  <div class="flex min-h-0 flex-1 overflow-hidden">
    {#if !showingHome && activeTab}
      <Sidebar
        open={sidebarOpen}
        pdfDoc={activeDoc}
        docKey={activeTab?.id ?? ''}
        pageCount={activeTab?.pageCount ?? 0}
        currentPage={activeTab?.currentPage ?? 1}
        outline={activeOutline}
        rotationByPage={activeTab?.rotationByPage ?? {}}
        organizeMode={presentationMode ? false : organizeMode}
        onSaveOrganize={handleSaveOrganize}
        onApplyPageOrder={(order) => void handleApplyPageOrder(order)}
        onJumpPage={handleJumpPage}
        onRotatePage={handleRotatePage}
        onDeletePage={handleDeletePage}
        onExtractPage={handleExtractSinglePage}
        onReorderPages={handleReorderPages}
      />
    {/if}

    <PdfViewport
      bind:this={viewportRef}
      {activeTab}
      pdfDoc={activeDoc}
      {showingHome}
      {recentFiles}
      hasSessionToRestore={sessionPaths.length > 0}
      {readingFilter}
      {searchOpen}
      {activeTool}
      {activeSignatureUrl}
      {bookView}
      {gapless}
      {presentationMode}
      {presentationShortcut}
      {sidebarOpen}
      {sidebarShortcut}
      onToggleSidebar={handleToggleSidebar}
      onEnterPresentation={() => void enterPresentationMode()}
      {editFontSize}
      {editBold}
      {editColor}
      {watermarkDraft}
      onWatermarkDraftChange={(next) => (watermarkDraft = next)}
      onCommitWatermark={(draft) => void handleCommitWatermark(draft)}
      onToggleBookView={() => (bookView = !bookView)}
      onToggleGapless={() => (gapless = !gapless)}
      onToolChange={(tool) => (activeTool = tool)}
      onCloseSearch={() => (searchOpen = false)}
      onCurrentPageChange={handleCurrentPageChange}
      onJumpPage={handleJumpPage}
      onZoomChange={handleZoomChange}
      onFitWidth={handleFitWidth}
      onRotateCurrent={() => {
        if (activeTab) void handleRotatePage(activeTab.currentPage);
      }}
      onOpenFiles={handleOpenFiles}
      onOpenRecent={handleOpenRecent}
      onClearRecents={() => {
        clearRecentFiles();
        recentFiles = [];
      }}
      onRestoreSession={() => void handleRestoreSession()}
      onOpenSignature={() => (signatureOpen = true)}
      onApplyRedactions={() => void handleApplyRedactions()}
      onAddAnnotation={handleAddAnnotation}
      onUpdateAnnotation={handleUpdateAnnotation}
      onDeleteAnnotation={handleDeleteAnnotation}
      onUndoAnnotation={handleUndoAnnotation}
      onClearPageAnnotations={handleClearPageAnnotations}
      onDropFiles={handleDropFiles}
    />
  </div>

  {#if presentationMode && activeTab && !showingHome}
    <PresentationOverlay
      currentPage={activeTab.currentPage}
      pageCount={activeTab.pageCount}
      zoom={activeTab.zoom}
      {readingFilter}
      {sidebarOpen}
      shortcutLabel={presentationShortcut}
      onPrevPage={() => handleJumpPage(activeTab.currentPage - 1)}
      onNextPage={() => handleJumpPage(activeTab.currentPage + 1)}
      onZoomIn={() => handleZoomChange(Number(Math.min(3, activeTab.zoom + 0.15).toFixed(2)))}
      onZoomOut={() => handleZoomChange(Number(Math.max(0.15, activeTab.zoom - 0.15).toFixed(2)))}
      onFitPage={() => void fitPresentationPage(activeTab.currentPage)}
      onCycleFilter={handleCycleFilter}
      onExit={() => void exitPresentationMode()}
    />
  {/if}

  {#if toast}
    <div
      role="status"
      aria-live="polite"
      class={[
        'fixed left-1/2 z-50 -translate-x-1/2 rounded-lg border px-3.5 py-2 text-xs font-medium shadow-popover',
        presentationMode ? 'bottom-16' : 'bottom-4',
      ].join(' ')}
      class:border-accent={toast.isError}
      class:bg-accent-soft={toast.isError}
      class:text-ink={true}
      class:border-line={!toast.isError}
      class:bg-surface={!toast.isError}
    >
      {toast.message}
    </div>
  {/if}

  <CommandPalette
    open={paletteOpen}
    hasActiveTab={Boolean(activeTab)}
    pageCount={activeTab?.pageCount ?? 0}
    onClose={() => (paletteOpen = false)}
    onExecute={handleCommand}
    onJumpPage={handleJumpPage}
  />

  <PageToolsModal
    open={toolsOpen}
    initialTab={toolsInitialTab}
    {activeTab}
    pdfDoc={activeDoc}
    onClose={() => (toolsOpen = false)}
    onOpenExtractedTab={(name, bytes) => void openTabFromBytes(name, bytes)}
    onStatus={showStatus}
  />

  <MetadataModal
    open={metadataOpen}
    {activeTab}
    onClose={() => (metadataOpen = false)}
    onMetadataStripped={(tabId, cleanBytes) =>
      void replaceTabBytes(tabId, cleanBytes, { dirty: false })}
    onStatus={showStatus}
  />

  <FormsModal
    open={formsOpen}
    {activeTab}
    onClose={() => (formsOpen = false)}
    onBytesUpdated={(tabId, nextBytes) =>
      void replaceTabBytes(tabId, nextBytes, { dirty: true })}
    onStatus={showStatus}
  />

  <SignatureModal
    open={signatureOpen}
    onClose={() => (signatureOpen = false)}
    onSelectSignature={(dataUrl) => {
      activeSignatureUrl = dataUrl;
      activeTool = 'signature';
      showStatus($t.signatureReadyHint);
    }}
  />

  <ProtectModal
    open={protectOpen}
    initialTab={protectInitialTab}
    {activeTab}
    pdfDoc={activeDoc}
    onClose={() => (protectOpen = false)}
    onApplyRedactions={handleApplyRedactions}
    onBytesUpdated={(tabId, nextBytes) =>
      void replaceTabBytes(tabId, nextBytes, { dirty: true })}
    onStatus={showStatus}
  />

  <EditStudioModal
    open={editStudioOpen}
    {activeTab}
    onClose={() => (editStudioOpen = false)}
    onBytesUpdated={(tabId, nextBytes) =>
      void replaceTabBytes(tabId, nextBytes, { dirty: true })}
    onStatus={showStatus}
  />

  <CompareModal
    open={compareOpen}
    {activeTab}
    {activeDoc}
    {tabs}
    onClose={() => (compareOpen = false)}
    onStatus={showStatus}
  />

  <BatchModal
    open={batchOpen}
    {tabs}
    onClose={() => (batchOpen = false)}
    onStatus={showStatus}
  />

  <ConvertModal
    open={convertOpen}
    {activeTab}
    {activeDoc}
    onClose={() => (convertOpen = false)}
    onOpenCreatedPdf={(name, bytes) => void openTabFromBytes(name, bytes)}
    onStatus={showStatus}
  />

  <SignCertModal
    open={certSignOpen}
    {activeTab}
    onClose={() => (certSignOpen = false)}
    onBytesUpdated={(tabId, nextBytes) =>
      void replaceTabBytes(tabId, nextBytes, { dirty: false })}
    onStatus={showStatus}
  />

  <UpdateModal
    open={updateOpen}
    onClose={() => (updateOpen = false)}
  />

  <SettingsModal
    open={settingsOpen}
    {theme}
    {palette}
    {gapless}
    onClose={() => (settingsOpen = false)}
    onToggleTheme={handleToggleTheme}
    onSelectPalette={handleSelectPalette}
    onToggleGapless={() => (gapless = !gapless)}
    onStartTour={() => void handleStartTourManually()}
    onStartToolsTour={handleStartToolsTour}
    onStatus={showStatus}
  />

  <UpdateNotificationModal
    open={updateNoticeOpen}
    info={availableUpdate}
    onRemindLater={handleRemindUpdateLater}
    onDontRemind={handleDontRemindUpdate}
    onClose={() => (updateNoticeOpen = false)}
  />

  <ToolTourOverlay
    open={toolTourOpen}
    mode={toolTourMode}
    onEnsureSidebar={handleTourEnsureSidebar}
    onFinish={() => {
      toolTourOpen = false;
      restoreSidebarAfterTour();
    }}
  />

  <LanguageSetupModal
    open={languageSetupOpen}
    onSelect={(choice) => void handleSelectInitialLanguage(choice)}
  />

  <PaletteSetupModal
    open={paletteSetupOpen}
    {theme}
    {palette}
    onToggleTheme={handleToggleTheme}
    onSelectPalette={handleSelectPalette}
    onContinue={handleConfirmPaletteSetup}
  />

  <SettingsHintOverlay
    open={settingsHintOpen}
    title={settingsHintCustom.title}
    body={settingsHintCustom.body}
    onDismiss={() => (settingsHintOpen = false)}
  />

  <WalkthroughOverlay
    open={walkthroughOpen}
    onEnsureSidebar={handleTourEnsureSidebar}
    onFinish={handleFinishWalkthrough}
  />

  {#if passwordPrompt}
    <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/45 p-4 backdrop-blur-[1px]">
      <div class="w-full max-w-[380px] rounded-xl border border-line bg-surface p-5 shadow-popover">
        <h2 class="text-sm font-semibold text-ink">{$t.passwordPromptTitle}</h2>
        <p class="mt-1 text-xs text-ink-muted">{$t.passwordPromptDesc}</p>
        <input
          type="password"
          bind:value={passwordInput}
          placeholder={$t.passwordPlaceholder}
          onkeydown={(e) => {
            if (e.key === 'Enter') void submitPassword();
          }}
          class="mt-3 w-full rounded-md border border-line bg-canvas px-3 py-2 text-xs text-ink focus:border-accent focus:outline-none"
        />
        {#if passwordError}
          <p class="mt-1.5 text-[11px] text-accent">{passwordError}</p>
        {/if}
        <div class="mt-4 flex justify-end gap-2">
          <button
            type="button"
            onclick={() => {
              passwordPrompt = null;
              passwordInput = '';
            }}
            class="h-8 rounded-md border border-line px-3 text-xs text-ink hover:bg-subtle"
          >
            {$t.cancel}
          </button>
          <button
            type="button"
            onclick={() => void submitPassword()}
            class="h-8 rounded-md bg-accent-solid px-4 text-xs font-medium text-accent-ink hover:bg-accent-hover"
          >
            {$t.unlockButton}
          </button>
        </div>
      </div>
    </div>
  {/if}
</div>
