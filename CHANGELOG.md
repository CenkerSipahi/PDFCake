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
