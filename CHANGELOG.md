# Changelog

All notable changes to **PDFCake** (`https://github.com/CenkerSipahi/PDFCake`) are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## Version & Release Preservation Policy

- Every project milestone is tagged in Git as `v*` (starting with `v0.1.0`).
- Every tagged milestone is **permanently preserved via GitHub Releases** and is never deleted or overwritten retroactively.
- Each release provides native desktop installers for:
  - **Windows:** `.msi` / `.exe`
  - **macOS:** `.dmg`
  - **Linux:** `.AppImage` / `.deb` / `.rpm`

---

## [0.6.0] - 2026-12-26

### Added

- **Scrollable & Auto-Shrinking Tab Bar:** Opening many PDFs smoothly shrinks tab width down to 65% (`210 px` → `136 px`), reveals left/right scroll arrows on overflow, and supports mouse wheel / touchpad horizontal scrolling while auto-keeping the active tab visible.
- **3 New Color Palettes (7 Total):** Added **Azure Breeze** (`#5AA9E6`, `#7FC8F8`, `#F9F9F9`), **Crimson Harbor** (`#C33C54`, `#254E70`, `#37718E`), and **Mint Midnight** (`#F7FFF7`, `#343434`, `#2F3061`) to Settings → Customization and the first-run palette picker.
- **Presentation Mode Annotation Toolbar:** Added a hairline divider and the full annotation tools rail (Cursor, 3-Mode Highlighter, Note, Freehand Pen, Text, Signature, Single-Element Eraser, Undo, Clear Page) directly beneath the top-left sidebar toggle in Presentation Mode.
- **Expanded 8+8 Guided Tours:** Upgraded both the App Tour and Tools Tour to 8 steps each with keyboard shortcut badges (`Shift+I`, `F12 / ⌘L`, `Ctrl+B`, `Ctrl+F`, `Ctrl+T / K`, `Ctrl+Z / Y`) and automatic temporary sidebar opening (existing users are not re-interrupted; launch anytime from Settings → General or `Ctrl+K`).

### Changed

- **Recent Files 3×2 + Show More (Max 3×4):** The Home screen displays up to 6 recent PDFs in a 3×2 grid with a centered **Show More / Daha Fazla** toggle revealing up to 12 recent files (3×4).
- **Update Notification Release Notes:** The startup update popup now displays the new release's notes cleanly in its center section, automatically falling back to GitHub release notes when no exact localized JSON entry exists yet.

---

## [0.5.9] - 2026-12-25

### Fixed

- **Update Detection from `v0.5.8`:** Existing `v0.5.8` installations used a 3-part version parser that truncated the `.1` segment of `v0.5.8.1`, treating `v0.5.8.1` as already installed. Publishing these fixes as `v0.5.9` ensures both the startup update notification and the in-app update dialog detect the release immediately.
- **4-Part Patch Detection Going Forward:** Retains the 4-part SemVer comparison so future `x.y.z.n` hotfix tags are also detected properly after upgrading to `v0.5.9`.
- **Includes All `v0.5.8.1` Fixes:** Windows "Open With" / default-app PDF opening (`string[]` payload alignment & sequential multi-file open), UTF-8 byte-safe handling for Turkish/quoted/`file://`/relative paths, OneDrive Files On-Demand compatibility with symlink rejection preserved, early launch listener registration, and Tauri binary IPC PDF loading.

---

## [0.5.8.1] - 2026-12-24

### Fixed

- **Windows "Open With" / Default App PDF Opening:** Fixed an event payload mismatch where launching a second `.pdf` while PDFCake was already running sent a single path string to a listener expecting a string array, causing JavaScript to iterate characters instead of paths and show an open error. Both the desktop backend and frontend now send and normalize `string[]` payloads safely and open multiple files sequentially.
- **Quoted Paths, `file://` URIs, Relative Paths & Turkish UTF-8 Characters:** Added UTF-8 byte-safe path normalization (removing surrounding quotes, decoding `file://` URIs and percent-encoded characters, resolving relative paths against the working directory, and rejecting `..` traversal) so paths with spaces or Turkish characters (`ş`, `ğ`, `ı`, `ü`, `ö`, `ç`) open reliably without panics.
- **OneDrive Cloud Files & Binary IPC Loading:** Updated Windows file validation to preserve real symbolic link rejection while allowing OneDrive Files On-Demand cloud placeholders to open normally. Switched `read_pdf_file` from JSON byte arrays to Tauri binary IPC responses (`tauri::ipc::Response`) for faster, lower-memory file loading.
- **Early Event Registration & 4-Part Version Check:** Registered external open and drag-and-drop listeners before startup initialization to avoid missing launch events, and updated update version parsing to compare 4-part patch releases (`0.5.8` → `0.5.8.1`).

---

## [0.5.8] - 2026-12-24 (Stable)

### Added

- **Presentation Mode (`PresentationOverlay.svelte`, `PdfViewport.svelte`, `App.svelte`, `capabilities/default.json`):** Added a fullscreen Presentation Mode button right below the Reading Mode toggle in the right utility rail with platform-aware shortcuts (`F12` on Windows/Linux, `⌘L` on macOS). Includes smooth vertical scrolling, centered bottom controls (Previous/Next page arrows, page count, Zoom In/Out, Fit Page, Eye-Comfort Reading Filter `Shift+I`, Exit), collapsible left preview sidebar (`PanelLeft` / `Ctrl+B`), automatic portrait & landscape fit-to-page on entry/sidebar-toggle/resize, and a bottom-right 5-second shrinking exit breadcrumb (3× faster on hover, instant dismiss on click).

### Fixed & Audited

- **Independent Review Hardening:** Added async fullscreen transition locking and tab-close/Home exit guards, `stopPropagation()` on nested `Escape` handlers (Search, Command Palette, inline notes), exact `94px` floored fit-to-page height calculation (no spurious scrollbars), horizontal centering on page change, responsive breadcrumb/toast positioning (`bottom-16 xl:bottom-4`), proper `prevPage`/`nextPage` accessibility labels, and WCAG AA contrast updates.
- **Bugfix — Infinite Fit Loop, Scroll Lock & White Pages (`presentationMath.ts`, `App.svelte`, `PdfViewport.svelte`):** Removed the reactive `sidebarOpen` `$effect` that read `activeTab?.currentPage` and endlessly re-triggered `handleZoomChange` / `anchorToPageAfterZoom`, added a no-op zoom commit guard (`shouldCommitZoomChange`), added explicit `handleToggleSidebar()` re-fitting, and used instant slide switching with bounded `jumpLockUntil` protection in Presentation Mode so scrolling, arrow-key navigation, and page rendering stay responsive and crisp.

---

## [0.5.7] - 2026-12-24 (Stable)

### Fixed

- **Native External Link Opener (`pdf_ops.rs`, `lib.rs`, `bridge.ts`):** Added a validated `open_external_url` Tauri command (`https://` only, shell-free `rundll32`/`open`/`xdg-open`) and wired all 5 external GitHub links (`PdfViewport.svelte`, `SettingsModal.svelte`, `UpdateModal.svelte`, `UpdateNotificationModal.svelte`) so links open reliably in the user's default browser on desktop.

### Security & Stability

- **Hardened `.gitignore`:** Added `*.pfx`, `*.p12`, `*.key`, and `*.pem` exclusions alongside existing `.env`/`target/`/`node_modules/` rules after a full repository audit of all tracked files (zero secrets found).
- **Startup-Only Update Check Verified:** Confirmed update checks execute strictly once per application launch (`startupChecked` guard, zero background polling intervals), surfacing updates via the titlebar bell indicator and optional startup popup.

---

## [0.5.6] - 2026-12-24

### Fixed

- **True Landscape Auto-Fit & Min Zoom (`App.svelte`, `PdfViewport.svelte`):** Re-measures the mounted viewport size after opening a PDF and lowers minimum zoom to `15%` so wide landscape documents fit completely on screen instead of zooming into the left edge.
- **Sidebar Thumbnail Auto-Scroll (`Sidebar.svelte`):** Left preview thumbnails now smoothly scroll to follow the active page as you scroll or jump through a document.
- **Locked Viewport & Container-Only Arrow Key Scrolling (`app.css`, `viewerEngine.ts`, `PdfViewport.svelte`, `App.svelte`):** Eliminated all `scrollIntoView()` calls and locked `html, body, #app` with `position: fixed; inset: 0; overflow: hidden;` so pressing arrow keys never pushes the titlebar off-screen; added `ArrowUp`/`ArrowDown`/`PageUp`/`PageDown` navigation inside the PDF container.
- **Per-Tab Scroll Memory (`PdfViewport.svelte`, `App.svelte`):** Switching between open PDF tabs or returning from Home now restores each document's exact scroll position instead of jumping back to page 1.
- **Fit-to-Width Anchored to Current Page (`App.svelte`, `PdfViewport.svelte`):** Fit Width and zoom changes now stay anchored on the page you are reading (`anchorToPageAfterZoom`), and landscape pages fit both width and height cleanly.
- **Organize Pages Drag-Reorder & Save Reliability (`Sidebar.svelte`, `pdf_ops.rs`, `webOps.ts`, `App.svelte`):** Fixed the `draftOrder` effect feedback loop using `untrack()`, switched to continuous gap-free midpoint drag tracking with `e.preventDefault()` and `touch-none`, granted `fs_scope().allow_file` on `read_pdf_file`, and added `{ ignoreEncryption: true }` when reordering/annotating owner-restricted PDFs.

---

## [0.5.5] - 2026-12-24

### Added

- **Embedded PDF Text Editing (`edit-text`):** Click **Edit PDF text** in the Edit sub-ribbon and click any line on a PDF page to cover and replace it in place, saved permanently via `pdf-lib`.
- **Practical PDF Tools (`PageToolsModal.svelte`, `webOps.ts`):** Added **Page Numbers**, **Crop PDF margins**, **Grayscale conversion**, and **2-Up A4 landscape layout**.
- **Organize Pages Mode & Tools Tour (`Sidebar.svelte`, `ToolTourOverlay.svelte`):** Added an **Organize** ribbon mode with a **Save** button, drag handles, reliable up/down reorder buttons, a first-time spotlight, and a **Tools tour** button inside Settings → General.
- **Update Notification Bell & Localized Structured Changelog (`UpdateNotificationModal.svelte`, `ChangelogView.svelte`, `locales/changelog.{en,tr}.json`):** Startup popup offers *Install update*, *Remind in 2 days*, or *Don't remind me* (pointing to Settings), and renders clean bilingual changelog cards instead of raw Markdown.
- **Drag-to-Reorder Open PDF Tabs (`TopBar.svelte`, `App.svelte`):** Drag open document tabs horizontally in the custom titlebar to reorder them live without triggering window drag.

### Changed

- **Landscape Auto-Fit (`App.svelte`):** Landscape PDFs now calculate initial zoom so the entire page width fits cleanly when opened.
- **Clean Home Footer & SignPath Status (`PdfViewport.svelte`, `SettingsModal.svelte`, `README.md`):** Simplified footer to `© 2026 Cenker Sipahi · PDFCake` with underlined GitHub link, updated SignPath status note, and regenerated all 10 bilingual PDF documentation guides.

### Fixed

- **Turkish-Safe `Ctrl+F` Search Highlighting (`viewerEngine.ts`, `PdfViewport.svelte`):** Clicking matches now highlights exact text spans on the page (`mark.pdfcake-search-mark-active`) with case-insensitive and Turkish `İ`/`I`/`ı`/`i` normalization.
- **Instant Organize Pages Drag-Reorder (`Sidebar.svelte`, `App.svelte`):** Replaced HTML5 drag-and-drop with zero-lag pointer-based live page reordering (batches PDF rebuild on Save) and automatically exits Organize mode when Save is clicked.
- **Persistent Walkthrough State Across Updates (`pdf_ops.rs`, `bridge.ts`, `App.svelte`):** Saved versioned onboarding state (`walkthroughVersion`, `paletteOnboarded`) in `app_config_dir()/onboarding-state.json` alongside `localStorage` so updates never re-trigger the initial walkthrough unless new tour content is added.

---

## [0.5.4] - 2026-12-24

### Added

- **Custom Installer Icon (`src-tauri/icons/installer.ico`):** Embedded the selected `installer-1-download-badge` multi-resolution icon (`16×16`–`256×256`) into Windows NSIS setup (`bundle.windows.nsis.installerIcon`).
- **Clickable Drag & Drop Zone on Home Screen (`PdfViewport.svelte`):** Added a clean dashed dropzone directly beneath the primary **Open** button — drop PDF files onto it or click to browse.
- **SignPath.io Foundation Signing Integration & Code Signing Policy (`.github/workflows/release.yml`, `README.md`):** Added `signpath/github-action-submit-signing-request@v1` release signing hook and mandatory SignPath Foundation acknowledgment + local-only privacy policy in `README.md`.
- **Real Idle RAM Comparison in README:** Added Windows Task Manager idle memory bar comparison (`148.8 MB` / 7 processes vs. `639.1 MB` / 15 processes) and real screenshots.

### Changed

- **Streamlined Launch-Ready Home Screen:** Removed the *Open sample PDF* button (Home, Menu, Command Palette) and the bottom keyboard shortcut card so the **Open** button and dropzone stay front and center.

---

## [0.5.3] - 2026-12-24

### Added

- **In-App 1-Click Update Downloader & Installer (`download_and_install_update`):** `check_for_updates` now selects the matching OS installer asset (`.exe`/`.msi`, `.dmg`, `.AppImage`/`.deb`) and shows a primary **Download & update** button in both **UpdateModal** and **Settings → Updates & Changelog**, launching the installer safely from temp storage.
- **First-Run Color Palette Picker & Settings Spotlight (`PaletteSetupModal.svelte`, `SettingsHintOverlay.svelte`):** On first launch, PDFCake lets you pick Dark/Light mode and one of the 4 palettes once, then highlights the Settings gear button with a concise one-time hint explaining where to customize later.
- **Single-Element Eraser Tool (`PdfViewport.svelte`):** Added a dedicated **Eraser** tool on the left rail (redaction now uses `ShieldOff` icon for clarity). Left-clicking any single annotation (highlight, note, text, signature, redact box, or freehand stroke) removes only that element and supports `Ctrl+Z` undo.
- **Real Release Notes & Authenticode Signing Hook (`.github/workflows/release.yml`):** Release workflow now extracts the matching `CHANGELOG.md` section into GitHub Releases and configures `signtool.exe` automatically when `CODESIGN_PFX_BASE64` and `CODESIGN_PASSWORD` secrets are present.

### Fixed

- **Locked Text-Selected Highlights:** Highlights created via **Text select** mode are now anchored (`locked: true`) so you cannot accidentally drag or move them in cursor mode — remove them cleanly anytime with the **Eraser** tool.
- **Updated In-App License Notice:** Bundled binary now displays **GNU GPLv3** license notice (matching `LICENSE`).

---

## [0.5.2] - 2026-12-24

### Fixed

- **Eliminated White Flickering on Scroll & Annotation Drag (`PdfViewport.svelte`):** Fixed the root cause where updating `activeTab` immutably on scroll page changes or annotation dragging re-ran the document reset `$effect` and wiped all rendered canvases (`pageCache.clear()`). Caches now reset strictly when `pdfDoc` or `activeTabId` actually changes, and clean up only on component destroy.
- **Crisper Page Rendering & Pre-Render Buffer (`viewerEngine.ts`, `PdfViewport.svelte`):** Enforced a minimum `2.0×` supersampling floor (`MAX_VIEWPORT_DPR = 2.5`, `MAX_CANVAS_PIXELS = 16_000_000`) for razor-sharp PDF text even on standard 100% displays. Added `±1` adjacent page pre-rendering, raised viewport LRU cache budget to `96 MB`, and extended off-screen eviction debounce to `600ms`.
- **Native Drag-and-Drop Anywhere on Window (`App.svelte`):** Registered Tauri v2 `getCurrentWindow().onDragDropEvent(...)` so dropping `.pdf` files anywhere over the desktop window opens them immediately in new tabs with full disk paths; added web HTML5 `<svelte:window ondrop>` fallback.
- **Removed Duplicate Sidebar Toggle on Right Rail (`PdfViewport.svelte`):** Removed the redundant left-sidebar toggle button above Book View on the right utility rail (`Ctrl+B` stays on the left).
- **Always-Visible Vertical Zoom Slider (`PdfViewport.svelte`):** Replaced the click-to-open popup zoom slider with a permanently visible vertical `50%–200%` slider directly above the editable `%` input.
- **Updater Modal Version Fallback (`UpdateModal.svelte`):** Updated stale `0.5.0` fallbacks to `0.5.2`.

---

## [0.5.1] - 2026-12-24

### Added

- **Single-Instance IPC & Reliable Disk Loading (`tauri-plugin-single-instance`, `read_pdf_file`):** Fixed Recent Files, Restore Last Session, and Windows "Open With" so secondary launches open `.pdf` files in a **new tab** inside the existing running window.
- **Slate Dark Mode & 4 Customizable Color Palettes (`theme.ts`):** Added Slate Dark surfaces (`#323339`, `#36373e`, `#414248`, `#4C4E57`) and 4 selectable palettes (*Crimson Mint* default, *Nordic Dusk*, *Sky Porcelain*, *Berry Lavender*) in Settings → Customization.
- **Wide Split-Sidebar Settings & Copyright:** Rebuilt Settings as a 5-section split modal (*General*, *Customization*, *Language packs*, *Shortcuts*, *Updates & Changelog*) with `© 2026 Cenker Sipahi · PDFCake` footer.
- **3-Mode Highlight Popup & Freehand Pen Popup:** Color swatches, thickness sliders, and labeled Highlight modes (*Text select* / *Free crop* / *Highlight pen*) plus draggable/movable annotations in cursor mode.
- **Edit Sub-Ribbon & Interactive Watermark:** Undo/Redo (`Ctrl+Z` / `Ctrl+Y`), font size, bold, color picker, quick text/note insertion, and draggable/resizable text or image watermark overlay with Confirm/Cancel.
- **Search Match List, Gapless Mode & Vertical Zoom Slider:** Separated `Ctrl+F` (Find Text with clickable match list + page ring highlight) from `Ctrl+T` (Find Tools), added Gapless (Comic) reading toggle, draggable vertical Zoom slider (`50%–200%` + manual override), and `ArrowLeft`/`ArrowRight` single-page navigation.
- **Custom NSIS Artwork & SmartScreen Prep:** Wired `src-tauri/nsis/sidebar.bmp` and `header.bmp` in `tauri.conf.json` and added optional Authenticode signing support (`CODESIGN_PFX_BASE64`) in `.github/workflows/release.yml`.

### Changed

- **Home Screen Startup & First-PDF Walkthrough:** App launches on Home Screen (stacked `logo-mark.svg` + wordmark, thumbnail recent cards with full paths, Action Ribbon hidden until a PDF opens) and triggers the walkthrough only when the first PDF is opened, with a single crisp accent border.
- **Docked Non-Overlapping Rails & Render Clarity:** Converted left and right rails to docked flex columns (never overlapping pages on Fit Width), renamed sidebar tab to **Preview / Önizleme**, moved `Ctrl+B` left, raised `MAX_VIEWPORT_DPR` to `2.0` / `MAX_CANVAS_DIM` to `4096` with offscreen double-buffering and `300ms` eviction debounce.
- **README & Locale Sync:** Added the humorous *PDFCake* name Q&A and SmartScreen/SignPath note to `README.md`, and synced `locales/{en,tr}.json` (`384` keys each).

---

## [0.5.0] — More Native Rust Ops, Web Edition Archive, Settings Language Packs, Open With & Sharp Desktop UI

### Added

- **Expanded Native Rust PDF Engine (`src-tauri/src/pdf_ops.rs`):** Moved `add_watermark_pdf`, `add_header_footer_pdf`, `extract_pdf_text_rust`, and `compare_pdfs_rust` (per-page LCS line diff without a second PDF.js worker) into Rust (`lopdf 0.42`) with atomic writes and full unit test coverage.
- **GitHub Language Pack Downloader & Settings Modal (`SettingsModal.svelte`, `locales/{en,tr}.json`):** Users can now install with a single language and later download/activate `English` or `Türkçe` packs directly from GitHub via Rust `reqwest` (`download_language_pack`, `list_installed_languages`, `load_installed_language_pack`).
- **Web Edition Archive (`web-edition/`):** Clearly documented and manifested the browser/PWA-ready edition (`bridge.ts` + `webOps.ts` + `viewerEngine.ts`) for independent future web deployment.
- **Windows "Open With" & GitHub Finish Link (`tauri.conf.json`, `nsis/hooks.nsh`):** Added `bundle.fileAssociations` for `.pdf` (`application/pdf`, `role: "Editor"`), `publisher`, `homepage`, `maximized: true` startup window, Start Menu GitHub shortcut, and `MUI_FINISHPAGE_LINK` on NSIS setup completion. Both `.msi` and `-setup.exe` remain enabled.
- **Illustrated "Why Rust?" Architecture Reports:** Generated `docs/en/WHY_RUST.pdf` and `docs/tr/NEDEN_RUST.pdf` with inline SVG comparison charts (installer size, RAM footprint, startup speed) and weighted language selection matrix.

### Changed

- **Sharp Desktop UI:** Replaced excessive `rounded-xl`/`rounded-full`/`backdrop-blur` styling with crisp architectural geometry (`0px` for rails/cards/pages/tabs, `2px` for buttons/inputs, `4px` for dialogs).
- **Deduplicated Controls:** Removed duplicate `Tools`/`Metadata` buttons from the right utility rail, removed the top-bar `EN/TR` toggle (moved into Settings), and unified `⌘K` with the single ribbon search/command box.
- **Bolder Walkthrough Spotlight Frame:** Added a high-contrast `3px solid #D95D39` border + outer white outline around every highlighted tour region.
- **Centered Stacked README Logo:** Replaced the left-drifting horizontal banner with centered `logo-mark.svg` above centered `<h1>PDFCake</h1>`.

### Verified

- **Rust Unit Tests (`cargo test`):** `11 passed; 0 failed` (including new watermark, header/footer, text extraction, LCS diff, and locale JSON validation tests).
- **Frontend Verification:** `svelte-check` (`0 errors`), `vitest run` (`14 passed (14)`), `vite build` clean.
- **Headless Edge Visual Check:** Verified sharp corners, zero duplicate controls, bold walkthrough border, and Settings modal layout.

---

## [0.4.0] — Low-RAM 1px Virtualization, Selectable Text, Walkthrough, Installer Languages & New PDF Icon

### Added

- **Selectable PDF Text (`viewerEngine.ts`, `PdfViewport.svelte`, `src/app.css`):** Rendered synchronized PDF.js `TextLayer` spans over every visible page (active in `cursor` mode, non-blocking during annotation tools) with terracotta selection highlights so users can select and `Ctrl+C` copy real text directly from PDFs.
- **First-Run Interactive Walkthrough (`WalkthroughOverlay.svelte`):** 6-step spotlight tour guiding users across Titlebar & Tabs, Action Ribbon, Sidebar, Left Quick-Annotation Rail, Right Utility Rail, and Command Palette (`Ctrl+K`), persisted via `pdfcake_walkthrough_done` and replayable anytime via Menu or Command Palette.
- **Installer Language Selection & Single-Language Lazy Loading (`src/lib/locales/`, `nsis/hooks.nsh`, `LanguageSetupModal.svelte`, `get_initial_language`):**
  - Windows NSIS installer displays an interactive **English / Türkçe** selector (`displayLanguageSelector: true`) and records the chosen language via `NSIS_HOOK_POSTINSTALL`.
  - macOS / Linux / Web fall back to a clean first-run language picker modal so only the chosen language pack loads into memory.
  - Split EN/TR dictionaries into lazy chunks (`tr` emits as a separate `15.58 kB` chunk).
- **Updated PDFCake Logo & App Icons:** Redesigned Concept 1 as a rounded terracotta **dog-ear PDF document** combining the signature layered cake slice and bold white **`PDF`** label; regenerated all SVGs and Tauri desktop icons (`32x32.png`, `128x128.png`, `128x128@2x.png`, `icon.png`, `icon.ico`, `icon.svg`).
- **Video-Like Animated Demo GIF (`docs/assets/pdfcake-demo.gif`) & Walkthrough Screenshot (`docs/assets/walkthrough.png`):** Rebuilt with smooth moving cursor, terracotta click ripples, smooth zoom-in camera pans, and floating feature callout badges.

### Changed

- **Strict 1-Pixel Virtualization & RAM Reduction (`PdfViewport.svelte`, `Sidebar.svelte`, `App.svelte`):**
  - Removed off-screen buffers (`rootMargin: '0px'`, `threshold: 0`) so only pages/thumbnails with **≥1 visible pixel** render; off-screen canvases and text layers are immediately evicted.
  - Tightened LRU budgets (`96 MB → 36 MB` main viewport, `16 MB → 6 MB` thumbnails), thumbnail scale (`0.24 → 0.16`), and DPR cap (`2.0 → 1.5`).
  - Added inactive background tab sleeping (`sleepInactiveDocs`) so only 1 `PDFDocumentProxy` stays alive in RAM at a time.
  - Lazy-loaded heavy modules (`pdf-lib` → `448.43 kB`, `node-forge` → `307.20 kB`, `tesseract.js`) via dynamic `import()`.

### Fixed

- **Black Canvas Pages on Partial Scroll / High Zoom:** Added GPU-safe backing-store caps (`MAX_CANVAS_DIM = 3072`, `MAX_CANVAS_PIXELS = 8_000_000`, `computeSafeRenderScale`), switched canvas context to `{ alpha: true }` so resized/evicted/cancelled canvases expose the white card background instead of black, and cleared `renderedSignature` on LRU eviction.

### Verified

- **Rust Unit Tests (`cargo test`):** `9 passed; 0 failed` (added `parses_installer_language_codes`; validated `tauri.conf.json` NSIS hooks).
- **Frontend Verification:** `svelte-check` (`0 errors`), `vitest run` (`14 passed (14)` including `computeSafeRenderScale` and split-locale EN/TR parity), `vite build` clean code-split bundles.
- **Headless Edge Live Check:** Confirmed `walkthroughVisible: true`, strict 1px virtualization (Page 1 `595×841`, off-screen pages 2–4 `0×0`), `17` selectable text spans on Page 1, and `300%` zoom white/terracotta pixels (`[255,255,255,255]` / `[217,92,56,255]`, zero black canvas).

---

## [0.3.1] — Thumbnail Reliability, Zoom Overlap Fix, Native Print & Desktop Polish

### Fixed

- **Blank Sidebar Thumbnails (`Sidebar.svelte`):** Replaced fragile `IntersectionObserver` action root-binding with a reactive mounted-root observer, `min-h-[140px]` thumbnail cards, `${docKey}:${pageNum}` keying, eager initial rendering (`1..8`), `onscroll` fallback, and per-page `RenderTask` cancellation so every thumbnail renders reliably.
- **Zoom Page Overlap (`PdfViewport.svelte` & `viewerEngine.ts`):** Switched page containers to `w-max min-w-full`, explicit `grid-template-columns: repeat(2, max-content)` in book spread mode, exact container `height` matching scaled page dimensions, `px-16` rail clearance, wider `±2` book-mode buffer, and removed conflicting inline `canvas.style.width/height` overrides so pages never overlap at any zoom level (`40%–300%`).
- **Native PDF Printing (`src/app.css` & `printPdfDocument`):** Clicking Print (`Ctrl+P`) now renders **only** the actual PDF pages into a dedicated `#pdfcake-print-root` container while hiding `#app` via `@media print`, eliminating menus/toolbars/UI chrome from print output.

### Added

- **Native Desktop UX Polish (`App.svelte`, `pdf_ops.rs`):** Disabled browser right-click context menu outside text inputs, blocked `F5`/`Ctrl+R` reloads, intercepted `Ctrl++`/`Ctrl+-`/`Ctrl+0` for PDF zoom (instead of scaling WebView2 chrome), added global drop navigation guard, and added `get_startup_files()` so OS "Open With" `.pdf` arguments auto-open on launch.

---

## [0.3.0] — Edit Studio, PDF Diff, Book Spread, Batch Studio, Conversion Hub, X.509 Signing & Update Checker

### Added

- **Edit Studio (`EditStudioModal.svelte`):** Angled translucent **Watermarks**, dynamic **Header & Footer** (`{page}` / `{total}`), **PNG/JPEG Image Insertion**, and **Styled Text Boxes** (`Helvetica` / `Times` / `Courier`, size, color, optional border).
- **PDF Compare (`CompareModal.svelte`) & Two-Page Book Spread:** Per-page LCS line diff comparing the active PDF against another tab or disk file (`+add` / `-del` highlights and changed-page counter), plus a side-by-side book spread toggle in the right utility rail.
- **Batch Studio (`BatchModal.svelte`):** Queue multiple PDFs or open tabs for one-pass Compress, Strip Metadata, Watermark, or AES-256 Encrypt with live progress bar.
- **Conversion Hub (`ConvertModal.svelte`):** Multi-image `PNG/JPEG → PDF` (`A4` / `Letter` / `Fit`), `Markdown → PDF`, and `PDF → TXT / Markdown` extractor.
- **X.509 / `.p12` PKCS#7 Digital Signatures (`src/lib/pdf/pkcs7Sign.ts`, `SignCertModal.svelte`):** RSA-2048 self-signed `.p12` generator, real `/Filter /Adobe.PPKLite /SubFilter /adbe.pkcs7.detached` PDF signing with exact patched `/ByteRange`, and SHA-256 digest tamper-detection verifier.
- **Update Checker (`check_for_updates`, `UpdateModal.svelte`):** Async Rust `reqwest` SemVer checker against GitHub Releases latest tag with graceful offline handling.

### Fixed

- **PDF.js Concurrent Render Overlap on Rapid Zoom:** Added `activeRenderTasks` cancellation in `PdfViewport.svelte` and `ctx.setTransform(1, 0, 0, 1, 0, 0)` reset in `viewerEngine.ts` so rapid zoom steps or spread switches never interleave on a shared `<canvas>`.

### Updated

- Regenerated `docs/assets/pdfcake-demo.gif`, added `book-spread.png`, `studio-edit.png`, and `tools-cert-sign.png`, and refreshed all 8 EN/TR PDF documents (`ACROBAT_COMPARISON.pdf` / `ACROBAT_KARSILASTIRMA.pdf` updated for `v0.3.0`).
- Bumped version to `0.3.0` across `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `README.md`, and `THIRD_PARTY_NOTICES.md`.

### Verified

- **Rust Unit Tests (`cargo test`):** `8 passed; 0 failed` on Windows (added `compares_semver_versions_for_updates`; `rejects_symlink_paths` runs on Unix).
- **Frontend Verification:** `svelte-check` (`0 errors`), `vitest run` (`13/13 passed` including full X.509 PKCS#7 signing + tamper detection round-trip), and `vite build` clean.

---

## [0.2.0] — Acrobat-Style Frameless UI, Security Suite, Offline OCR & PDF Docs

### Added

- **Adobe Acrobat-Inspired Frameless Shell:** Disabled OS titlebar (`decorations: false`) and replaced it with a 2-row custom header integrating `Menu` dropdown, `Home` button, open PDF tabs, draggable spacer, custom Minimize / Maximize / Close window controls, and an Action Ribbon (`All Tools`, `Edit`, `Convert`, `E-Sign`, `Protect`, `Forms`).
- **Floating Rails & `Ctrl + Wheel` Zoom:** Slim floating left quick-tools rail (Select, Highlight, Note, Draw, Text, Signature, Redact, Undo, Clear), right utility rail (page counter/arrows, rotate, fit width, zoom controls), and smooth non-passive `Ctrl + Mouse Wheel` zoom (`40%–300%`).
- **Home / Recent Files Dashboard & Session Restore:** Tracks up to 12 recent files and previous open tab paths locally (`src/lib/storage.ts`).
- **PDF Compression Profiles:** Native Rust `compress_pdf` + `pdf-lib` fallback (`Web` / `Balanced` / `Print`) reporting byte savings percentage.
- **AcroForm Filling & Flatten:** `FormsModal.svelte` backed by `inspectFormFields` and `fillFormFields` (Text, Checkbox, Dropdown, Radio) with optional permanent flattening.
- **E-Sign Studio:** `SignatureModal.svelte` supporting Draw, Type, and PNG Upload signatures stored locally and stamped directly onto PDF pages.
- **AES-256 Encryption / Decryption (PDF 2.0 V5/R6):** Native Rust `encrypt_pdf` & `decrypt_pdf` commands (`getrandom` CSPRNG keys + `lopdf 0.42` `Aes256CryptFilter` + `Document::load_with_password`) plus in-app password prompt when opening encrypted PDFs.
- **True Permanent Redaction:** Marked pages are rasterized at 2× DPI onto an offscreen canvas with opaque `#000000` boxes permanently erasing underlying content; unmarked pages remain lossless.
- **Offline Turkish & English OCR:** Local `tesseract` CLI command (`run_ocr_local`, sanitized allowlist) with `tesseract.js` fallback, copy button, and invisible searchable text layer embedding.
- **Demo GIF & 8 Publication-Grade PDF Docs:** Looping `docs/assets/pdfcake-demo.gif` (`668 KB`), fresh `v0.2.0` screenshots, and EN/TR PDF editions of `HOW_IT_WORKS`/`NASIL_CALISIR`, `FEATURES`/`OZELLIKLER`, `MARKETING`/`PAZARLAMA`, and `ACROBAT_COMPARISON`/`ACROBAT_KARSILASTIRMA` with inline SVG architecture, installer, memory, and comparison charts.

### Changed

- Replaced the 6 Markdown doc copies under `docs/en/` and `docs/tr/` with generated `.pdf` editions.
- Updated version to `0.2.0` across `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, and `README.md`.

### Verified

- **Rust Unit Tests (`cargo test`):** `7 passed; 0 failed` on Windows (including `compresses_pdf_profiles_and_strips_web_metadata` and `encrypts_and_decrypts_aes256_round_trip`; `rejects_symlink_paths` runs on Unix via `#[cfg(unix)]`).
- **Frontend Verification:** `svelte-check` (`0 errors`), `vitest run` (`10/10 passed`), and `vite build` clean.

---

## [0.1.1] — Verified Release, Locked Dependencies & Screenshot Docs

### Added

- **Real Application Screenshots (`docs/assets/`):** Added four `1280×820` screenshots (`light-reader.png`, `dark-soft-invert.png`, `warm-sepia-search.png`, `command-palette.png`) captured from the built app rendering `pdfcake-sample-guide.pdf`, embedded across `README.md`, `docs/en/FEATURES.md`, and `docs/tr/OZELLIKLER.md`.
- **Deterministic Rust Dependency Lock (`src-tauri/Cargo.lock`):** Committed `Cargo.lock` so local and CI cross-platform builds remain reproducible and auditable.

### Changed

- **Finalized Brand Mark:** Locked **Concept 1 — Layered Slice** (`public/brand/concepts/concept-1-layered-slice.svg`) as the finalized active PDFCake brand icon and desktop mark.
- **Documentation & Launch Copy Polish:** Updated EN/TR feature guides, marketing kits, and README badges from `0.1.0` to `0.1.1`.

### Verified

- **Rust Unit Tests (`cargo test`):** `5 passed; 0 failed` on Windows (`rejects_symlink_paths` runs on Unix via `#[cfg(unix)]`).
- **Frontend Verification:** `svelte-check` (`0 errors`), `vitest run` (`7/7 passed`), and `vite build` clean.

---

## [0.1.0] — Initial Desktop Release

### Added

- **Tauri v2 + Rust Desktop Core (`src-tauri/`)**
  - Native PDF command handlers powered by `lopdf` (`0.42`): `merge_pdfs`, `split_pdf`, `transform_pages`, `get_metadata`, and `strip_metadata`.
  - Path traversal (`..`) rejection, `.pdf` output extension enforcement, encrypted PDF detection with clear error reporting, inherited page attribute resolution (`MediaBox`, `CropBox`, `Resources`, `Rotate`), and atomic temporary-file writes (`sync_all` + `rename`).
  - Least-privilege Tauri capability configuration (`src-tauri/capabilities/default.json`) scoped to `dialog:allow-open`, `dialog:allow-save`, `fs:allow-read-file`, and `fs:allow-write-file`.
- **Svelte 5 Desktop-First UI & Hybrid Bridge (`src/`)**
  - Desktop-first `src/lib/pdf/bridge.ts` invoking Rust `lopdf` commands in Tauri, with a clean `pdf-lib` (`src/lib/pdf/webOps.ts`) fallback for in-memory edits and optional future web/PWA publishing.
  - Multi-tab workspace with native open/save dialogs, drag-and-drop PDF opening, and a built-in sample document (`pdfcake-sample-guide.pdf`).
  - PDF.js (`pdfjs-dist`) viewport with `±1` visible-page virtualization and byte-budgeted LRU canvas caches (`96 MB` main viewport, `16 MB` thumbnails) with explicit canvas memory release.
  - Light (`Warm Paper`) and Dark (`Charcoal`) themes, plus three reading filters (`Original`, `Warm sepia`, `Soft invert`).
  - Collapsible sidebar with page thumbnails, outline bookmarks, rotate (`90°`), delete, extract single page, and drag-and-drop page reordering.
  - Full-text document search bar with snippet previews and match navigation.
  - Command Palette (`Ctrl/Cmd+K`) with action search and `:page` direct page jumping.
  - Four annotation tools (Highlight, Sticky Note, Freehand Draw, Text Label) with undo, per-page clear, and PDF embedding on Save.
  - Page Tools modal for multi-file PDF merging, page-range splitting/extraction (`1-3, 5, 7-9`), and raster image export (`PNG` / `JPEG` at `1x`, `1.5x`, `2x`, `3x`).
  - Metadata modal for inspecting PDF properties and stripping trailer `Info` + XMP `Metadata` streams.
  - Bilingual English and Turkish (`EN` / `TR`) localization (`src/lib/i18n.ts`).
- **Brand Assets & Tests**
  - SVG brand suite and three logo concepts under `public/brand/` and `public/brand/concepts/`.
  - Automated unit tests in `tests/pdfcake.test.ts` (Vitest) and `src-tauri/src/pdf_ops.rs` (`cargo test`).
