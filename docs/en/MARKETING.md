# Marketing & Launch Kit (EN)

> **Language / Dil:** English | [Türkçe (Pazarlama)](../tr/PAZARLAMA.md)  
> **Navigation:** [README](../../README.md) · [How It Works](HOW_IT_WORKS.md) · [Features](FEATURES.md) · [Changelog](../../CHANGELOG.md)

---

## 1. Positioning Statement

**For** researchers, developers, students, and privacy-conscious professionals  
**who** need to read, annotate, merge, split, and clean PDFs without cloud uploads, subscriptions, or bloated legacy suites,  
**PDFCake** is a lightweight, MIT-licensed cross-platform desktop PDF studio  
**that** combines a native Rust (`lopdf`) + Tauri v2 core with a calm Svelte 5 reading experience and zero AGPL/GPL core dependencies.

**Core Tagline:** *Quiet clarity for PDF documents.*

---

## 2. Value Pillars (Fact-Checked)

1. **Local-First Privacy by Architecture:** Files stay on the user's machine. Built-in metadata stripping removes `Info` and XMP `Metadata` streams before sharing documents externally.
2. **Calm, Focused Interface:** Warm Paper light mode and Charcoal dark mode, three eye-comfort reading filters (`Original`, `Warm sepia`, `Soft invert`), and a keyboard-driven Command Palette (`Ctrl/Cmd+K`).
3. **Desktop-First with Web Portability:** Heavy file operations run natively in Rust (`lopdf`) with atomic writes on desktop, while `bridge.ts` maintains a clean `pdf-lib` fallback for browser/PWA environments.
4. **Permissive Open-Source Stack:** MIT-licensed with zero AGPL/GPL core dependencies (`Tauri v2`, `Svelte 5`, `PDF.js`, `pdf-lib`, `lopdf`, `Tailwind CSS`, `lucide-svelte`).
5. **Version & Release Preservation:** Every milestone (`v*`) is permanently preserved on GitHub Releases with native Windows, macOS, and Linux installers.

---

## 3. Messaging Guardrails

- **Do not** publish unverified RAM usage numbers, startup timings, or synthetic speed comparisons against other PDF apps.
- **Do** emphasize architectural facts: `96 MB` / `16 MB` byte-budgeted LRU canvas caches, `±1` visible-page virtualization, atomic Rust file saves, and permissive MIT/Apache-2.0 licensing.
- **Live Screenshots:** Four `1280×820` screenshots captured from the built app are committed under `docs/assets/` (`light-reader.png`, `dark-soft-invert.png`, `warm-sepia-search.png`, `command-palette.png`).

---

## 4. Ready-to-Use Launch Copy

### GitHub Repository "About" & Topics

- **Description:** `Quiet clarity for PDF documents — lightweight, local-first, MIT-licensed cross-platform PDF desktop studio built with Tauri v2, Rust, Svelte 5, PDF.js, and pdf-lib.`
- **Topics:** `pdf`, `pdf-viewer`, `pdf-editor`, `tauri`, `rust`, `svelte`, `lopdf`, `pdfjs`, `pdf-lib`, `open-source`, `mit-license`, `desktop-app`, `local-first`

### Show HN / Developer Community Post

> **Title:** Show HN: PDFCake v0.1.1 – Lightweight, MIT-licensed cross-platform PDF studio (Tauri v2, Rust, Svelte 5)
>
> Hi everyone,
>
> I built **PDFCake** (`https://github.com/CenkerSipahi/PDFCake`) because everyday PDF tasks—reading cleanly, highlighting, merging a few files, extracting pages, or stripping identifying metadata—often push users toward ad-heavy web uploaders or oversized legacy suites.
>
> **What v0.1.1 includes:**
> - **Desktop-first via Tauri v2 + Rust (`lopdf`):** Native `merge_pdfs`, `split_pdf`, `transform_pages`, `get_metadata`, and `strip_metadata` commands with path validation and atomic temp-file writes.
> - **Bounded-memory PDF.js viewer:** Visible-page virtualization (`±1` buffer) with byte-budgeted LRU canvas caches (`96 MB` viewport, `16 MB` thumbnails) that explicitly zero evicted canvases.
> - **Clean `pdf-lib` fallback (`bridge.ts`):** Handles annotation embedding (`highlight`, `note`, `draw`, `text`) and lets the frontend run in browser/web mode without a desktop shell.
> - **Reading comfort & keyboard UX:** Warm Paper / Charcoal themes, `Original` / `Warm sepia` / `Soft invert` filters, `Ctrl/Cmd+K` Command Palette (`:page` jump), full-text search, and live EN/TR localization.
> - **Permissive stack:** MIT License with zero AGPL/GPL core dependencies.
>
> Feedback on the Rust `lopdf` pipeline, UI ergonomics, and cross-platform packaging is very welcome!

### Short Social Post (X / LinkedIn / Mastodon)

> Introducing **PDFCake v0.1.1** — quiet clarity for PDF documents.
>
> - 100% local: no cloud uploads, no accounts
> - Read, search, annotate, merge, split, rotate, export PNG/JPEG & strip metadata
> - Built with Tauri v2, Rust (`lopdf`), Svelte 5, PDF.js & `pdf-lib`
> - MIT License · Zero AGPL/GPL core dependencies · EN / TR
>
> Repo: https://github.com/CenkerSipahi/PDFCake
