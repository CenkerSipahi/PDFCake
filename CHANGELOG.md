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
