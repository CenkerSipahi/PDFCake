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
