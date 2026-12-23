<p align="center">
  <img src="public/brand/logo-mark.svg" alt="PDFCake logo" width="80" />
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="public/brand/wordmark-dark.svg" />
    <img src="public/brand/wordmark.svg" alt="PDFCake" width="172" />
  </picture>
</p>

<p align="center">
  <strong>Quiet clarity for PDF documents.</strong><br />
  A lightweight, local-first, open-source cross-platform PDF desktop studio built with Tauri v2, Rust, Svelte 5, PDF.js, and <code>pdf-lib</code>.
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-439775.svg" alt="MIT License" /></a>
  <img src="https://img.shields.io/badge/Version-0.6.0--native-BA1200.svg" alt="Version 0.6.0 Pure Rust Native" />
  <img src="https://img.shields.io/badge/Engine-Pure%20Rust%20%2B%20PDFium-2C2D32.svg" alt="Pure Rust + PDFium" />
  <img src="https://img.shields.io/badge/Core-MIT%20%2F%20Apache--2.0-2E7D32.svg" alt="Zero AGPL/GPL core dependencies" />
</p>

> **Previous Tauri v2 + Svelte 5 + Web Edition** is permanently archived on GitHub branch [`archive/tauri-v0.5`](https://github.com/CenkerSipahi/PDFCake/tree/archive/tauri-v0.5) and under [`web-edition/`](web-edition/README.md).

---

## "UHHH WHY THE NAME IS PDFCAKE? IT DOESN'T MAKE SENSE UHHH"

Think of **the whole cake** as your computer's RAM.  
Most PDF apps sit down and eat half the cake before you even open a single document.  
**PDFCake** only takes one tiny slice — *hence the logo is a piece of cake :)* 🍰

---

<p align="center">
  <img src="docs/assets/pdfcake-demo.gif" alt="PDFCake v0.4.0 animated walkthrough demo" width="840" />
</p>

---

## Documentation Hub / Dokümantasyon (PDF)

| Language | How It Works | Features | Marketing & Launch Kit | Acrobat Comparison | Why Rust? |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **English** | [HOW_IT_WORKS.pdf](docs/en/HOW_IT_WORKS.pdf) | [FEATURES.pdf](docs/en/FEATURES.pdf) | [MARKETING.pdf](docs/en/MARKETING.pdf) | [ACROBAT_COMPARISON.pdf](docs/en/ACROBAT_COMPARISON.pdf) | [WHY_RUST.pdf](docs/en/WHY_RUST.pdf) |
| **Türkçe** | [NASIL_CALISIR.pdf](docs/tr/NASIL_CALISIR.pdf) | [OZELLIKLER.pdf](docs/tr/OZELLIKLER.pdf) | [PAZARLAMA.pdf](docs/tr/PAZARLAMA.pdf) | [ACROBAT_KARSILASTIRMA.pdf](docs/tr/ACROBAT_KARSILASTIRMA.pdf) | [NEDEN_RUST.pdf](docs/tr/NEDEN_RUST.pdf) |

- [Web / PWA Edition Archive (`web-edition/`)](web-edition/README.md) — client-side browser build guide
- [Changelog & Release History](CHANGELOG.md)
- [Third-Party Notices & License Audit](THIRD_PARTY_NOTICES.md)
- - **Windows SmartScreen & Code Signing:** GitHub Actions (`.github/workflows/release.yml`) supports Authenticode signing via `CODESIGN_PFX_BASE64` / `CODESIGN_PASSWORD` secrets and publishes `SHA256SUMS-windows.txt` for every release. For free open-source code signing, connect [SignPath.io](https://signpath.io/).

© 2026 **Cenker Sipahi** · Licensed under [MIT](LICENSE).

---

## Why PDFCake?

PDFCake is a **desktop-first** PDF reader, annotator, and page studio designed around calm typography, low-noise tools, and strict local privacy:

- **100% Local Processing:** Documents stay on your device. No cloud uploads, no telemetry, no account prompts.
- **Native Rust Backend + Clean Web Abstraction:** Desktop file operations (`merge_pdfs`, `split_pdf`, `transform_pages`, `get_metadata`, `strip_metadata`) run in Rust via `lopdf` with atomic file writes, while [`src/lib/pdf/bridge.ts`](src/lib/pdf/bridge.ts) preserves a clean `pdf-lib` fallback (`webOps.ts`) for in-memory edits and optional future web/PWA publishing.
- **Ultra-Low-RAM 1-Pixel Virtualization & Sleeping Tabs:** Only pages and sidebar thumbnails with **at least 1 pixel visible** inside the viewport are rendered (`rootMargin: '0px'`, `threshold: 0`). Off-screen canvases and text layers are immediately evicted (`36 MB` main / `6 MB` thumbnail LRU budgets), inactive background tabs destroy their PDF.js proxies until refocused, and heavy modules (`pdf-lib`, `node-forge`, `tesseract.js`, and inactive locale packs) load lazily on demand.
- **Selectable PDF Text & Black-Canvas Prevention:** Visible pages mount a synchronized PDF.js `TextLayer` (active in cursor mode) for smooth copy/paste, while GPU-safe canvas backing-store caps (`3072 px` / `8M px`, DPR cap `1.5`) and `alpha: true` contexts prevent black pages at high zoom (`250%–300%`).
- **Single-Language Setup Across OS Installers:** Windows NSIS installers present a native **English / Türkçe** language selector and pass the chosen language to PDFCake on first launch (`hooks.nsh` → `install-lang.txt`). On macOS (`.dmg`) and Linux (`.AppImage`/`.deb`/`.rpm`) where packages have no native interactive wizard, a clean first-run language picker loads **only** the selected language pack into memory.
- **Permissive Open-Source Stack:** MIT-licensed with **zero AGPL/GPL core dependencies**.
- **Bilingual Interface & On-Demand GitHub Language Packs:** Installers let you pick your language (`English` / `Türkçe`) during setup (`-setup.exe` NSIS) or first run. Inside **Settings**, you can download additional language packs directly from GitHub (`locales/{lang}.json`) so only your active language stays in memory.

---

## Why Rust + Tauri v2? (Language Comparison Matrix)

PDFCake runs native PDF operations (**merge, split, transform, compress, metadata strip, AES-256 V5/R6 encrypt/decrypt, watermark, header/footer, text extraction, and LCS PDF diff**) in **Rust** (`lopdf 0.42`), while keeping the UI crisp in **Svelte 5** and preserving a browser-ready [`web-edition/`](web-edition/README.md) fallback.

| Stack | Typical Installer Size | Idle RAM Footprint | Cold Startup | Memory Safety | Cross-Platform (Win/Mac/Linux) | Native "Open With" |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| **Rust + Tauri v2 (PDFCake)** | **~8–14 MB** | **~60–110 MB** | **Fast (<1s)** | **Compile-time guaranteed** | **Yes (single repo)** | **Yes** |
| Electron (Node + Chromium) | ~120–180 MB | ~250–450 MB | Moderate (1.5–3s) | GC (JS) | Yes | Yes |
| Python + PyQt / PySide | ~65–130 MB | ~140–240 MB | Slow (2–4s) | GC (Python) | Yes | Manual |
| C# / WPF (.NET) | ~50–95 MB | ~110–190 MB | Moderate | GC (.NET) | Windows-only (WPF) | Yes |
| C++ / Qt | ~25–50 MB | ~40–80 MB | Fast | Manual (risk of UAF/overflow) | Yes | Yes |
| Java / JavaFX | ~80–150 MB | ~180–320 MB | Slow (2–4s) | GC (JVM) | Yes | Manual |

*Typical ranges shown for desktop apps bundling a PDF viewer; see the full illustrated report with SVG bar charts in [WHY_RUST.pdf (EN)](docs/en/WHY_RUST.pdf) and [NEDEN_RUST.pdf (TR)](docs/tr/NEDEN_RUST.pdf).*

---

## First-Run Walkthrough & Workspace Guide

On first launch (after selecting your language), PDFCake opens a built-in **6-step interactive spotlight tour** pointing directly to every part of the workspace. You can replay it anytime from **Menu → Guided tour** or the **Command Palette (`Ctrl+K`)**.

<p align="center">
  <img src="docs/assets/walkthrough.png" alt="PDFCake v0.4.0 first-run interactive walkthrough" width="760" />
</p>

| Step | Area | What You Can Do |
| :---: | :--- | :--- |
| **1** | **Titlebar & Integrated Tabs** | Switch between open PDFs inside the custom window bar, open the Menu, or return Home to recent files. |
| **2** | **Action Ribbon** | Launch Edit Studio, Convert, Compare, Batch, X.509 Cert Sign, E-Sign, Protect, and Forms. |
| **3** | **Sidebar (Thumbnails & Outline)** | Jump, rotate, extract, delete, or drag-reorder pages; only visible thumbnails occupy RAM. |
| **4** | **Left Quick-Annotation Rail** | Switch between selectable text cursor, highlight, note, draw, text box, signature, and permanent redaction. |
| **5** | **Right Utility Rail** | Toggle sidebar, switch to two-page book spread, jump to any page, rotate, fit width, or zoom (`Ctrl + Wheel`). |
| **6** | **Command Palette (`Ctrl+K`)** | Run any action by keyboard or type `:page` (e.g. `:3`) to jump directly to a page. |

---

## Logo Concept Picker

PDFCake includes three SVG brand concepts under [`public/brand/concepts/`](public/brand/concepts) so contributors and users can compare directions alongside the active brand assets ([`logo-horizontal.svg`](public/brand/logo-horizontal.svg), [`logo-horizontal-dark.svg`](public/brand/logo-horizontal-dark.svg), [`logo-mark.svg`](public/brand/logo-mark.svg), [`favicon.svg`](public/brand/favicon.svg)):

| Concept | Preview | Direction | SVG File |
| :--- | :---: | :--- | :--- |
| **Concept 1 — Layered Slice** *(finalized active brand mark)* | <img src="public/brand/concepts/concept-1-layered-slice.svg" alt="Concept 1: Layered Cake Page Slice" width="56" /> | Stacked paper & sponge layers with terracotta and golden-apricot warmth | [concept-1-layered-slice.svg](public/brand/concepts/concept-1-layered-slice.svg) |
| **Concept 2 — Folded Ribbon** | <img src="public/brand/concepts/concept-2-folded-ribbon.svg" alt="Concept 2: Origami Folded P-Ribbon" width="56" /> | Origami "P" ribbon with a charcoal spine and folded dog-ear corner | [concept-2-folded-ribbon.svg](public/brand/concepts/concept-2-folded-ribbon.svg) |
| **Concept 3 — Minimal Monogram** | <img src="public/brand/concepts/concept-3-minimal-monogram.svg" alt="Concept 3: Minimal Stacked Sheet Monogram" width="56" /> | Three cascading document sheets with a clean dog-ear fold | [concept-3-minimal-monogram.svg](public/brand/concepts/concept-3-minimal-monogram.svg) |

---

## Desktop Screenshots

| Warm Paper (Light) Reader | Charcoal (Dark) + Soft Invert |
| :---: | :---: |
| ![PDFCake Warm Paper Light theme reader](docs/assets/light-reader.png) | ![PDFCake Charcoal Dark theme with Soft invert reading filter](docs/assets/dark-soft-invert.png) |
| **Warm Sepia + Inline Search (`Ctrl+F`)** | **Command Palette (`Ctrl+K`)** |
| ![PDFCake Warm sepia reading filter with inline search bar showing 1/9 matches](docs/assets/warm-sepia-search.png) | ![PDFCake Command Palette overlay in dark theme](docs/assets/command-palette.png) |
| **Protect, Redact & Offline OCR Modal** | **Two-Page Book Spread** |
| ![PDFCake Protect Redact and OCR modal](docs/assets/tools-protect.png) | ![PDFCake Two-page book spread](docs/assets/book-spread.png) |
| **Edit Studio (Watermark / Header / Image)** | **X.509 PKCS#7 Cert Sign (`.p12`)** |
| ![PDFCake Edit Studio modal](docs/assets/studio-edit.png) | ![PDFCake X.509 digital signature modal](docs/assets/tools-cert-sign.png) |

*Captured at `1280×820` running the built `v0.3.0` Acrobat-style interface.*

---

## Key Features at a Glance

- **Multi-Tab Reader & Sample Guide:** Open multiple local PDFs via native file dialogs or drag-and-drop, or launch the built-in sample guide (`pdfcake-sample-guide.pdf`).
- **Reading Comfort:** Light (`Warm Paper`) and Dark (`Charcoal`) themes, plus three non-destructive reading filters (`Original`, `Warm sepia`, `Soft invert`).
- **Navigation & Full-Text Search:** Collapsible sidebar with page thumbnails and PDF outline bookmarks, plus cross-page text search with snippets.
- **Command Palette (`Ctrl/Cmd + K`):** Filter actions or type `:<page>` (for example `:12`) to jump directly to any page.
- **Annotations:** Highlight, Sticky Note, Freehand Draw, and Text Label overlays with per-action undo, per-page clear, and PDF embedding on Save.
- **Page & Document Studio:** Merge multiple PDFs, split/extract ranges (`1-3, 5, 7-9`), rotate pages in 90° increments, delete pages, drag-and-drop reorder thumbnails, and export individual pages as `PNG` or `JPEG` (`1x`, `1.5x`, `2x`, `3x`).
- **Metadata Inspection & Stripping:** View PDF Info fields (`Title`, `Author`, `Subject`, `Keywords`, `Creator`, `Producer`, page count) and strip both trailer `Info` and XMP `Metadata` streams into a clean copy.

- **Acrobat-Style Frameless UI:** Custom 2-row titlebar with integrated PDF tabs, Menu dropdown, Home / Recent Files dashboard, custom Minimize/Maximize/Close window controls, floating left quick-tools rail, right utility rail, and smooth **`Ctrl + Mouse Wheel`** zoom.
- **Compression, Forms & E-Sign:** Optimize PDFs (`Web` / `Balanced` / `Print` profiles), inspect/fill/flatten AcroForm fields, and stamp reusable Draw/Type/PNG signatures.
- **Edit Studio, PDF Diff & Book View:** Add angled watermarks, dynamic `{page}/{total}` headers/footers, PNG/JPEG images, and styled text boxes; compare any two PDFs with per-page LCS line diff; toggle side-by-side **two-page book spread** with cancelable PDF.js rendering.
- **Batch Studio & Conversion Hub:** Run Compress / Metadata Strip / Watermark / AES-256 Encrypt across multiple PDFs in one pass; convert Images → PDF, Markdown → PDF, and PDF → TXT / Markdown.
- **X.509 PKCS#7 Digital Signatures (`.p12`) & Update Checker:** Generate self-signed RSA-2048 `.p12` certificates, apply real detached SHA-256 PKCS#7 PDF signatures with `/ByteRange`, detect tampered bytes, and check GitHub Releases for updates via Rust `reqwest`.

See [FEATURES.pdf (EN)](docs/en/FEATURES.pdf), [OZELLIKLER.pdf (TR)](docs/tr/OZELLIKLER.pdf), or [ACROBAT_KARSILASTIRMA.pdf (TR)](docs/tr/ACROBAT_KARSILASTIRMA.pdf) for the complete reference.

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl+O` / `Cmd+O` | Open PDF file(s) |
| `Ctrl+S` / `Cmd+S` | Save active PDF |
| `Ctrl+Shift+S` / `Cmd+Shift+S` | Save active PDF as... |
| `Ctrl+K` / `Cmd+K` | Toggle Command Palette (supports `:page`) |
| `Ctrl+B` / `Cmd+B` | Toggle Sidebar (Thumbnails / Outline) |
| `Ctrl+F` / `Cmd+F` | Find in active document |
| `Shift+I` | Cycle reading filter (`Original` → `Warm sepia` → `Soft invert`) |
| `Esc` | Close open palette, modal, or search bar |

---

## Rust + Tauri v2 Setup & Build Instructions

### Prerequisites by Platform

PDFCake requires **Node.js (LTS)**, **Rust (`rustup` + `cargo`)**, and platform native dependencies for **Tauri v2**.

#### Windows (10 / 11)

1. Install **Rust** using `winget`:
   ```powershell
   winget install Rustlang.Rustup
   ```
   Restart your terminal after installation and verify `rustc --version` and `cargo --version`.
2. Install **Microsoft C++ Build Tools** (Visual Studio Installer → select the **"Desktop development with C++"** workload).
3. Ensure **Microsoft Edge WebView2** is installed (included by default on Windows 10/11).
4. Install **Node.js (LTS)** (e.g. `winget install OpenJS.NodeJS.LTS`).

#### macOS

1. Install **Xcode Command Line Tools**:
   ```bash
   xcode-select --install
   ```
2. Install **Rust**:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```
3. Install **Node.js (LTS)** (via [nodejs.org](https://nodejs.org/) or `brew install node`).

#### Linux (Debian / Ubuntu example)

1. Install **Tauri v2 system libraries** (WebKitGTK & build essentials):
   ```bash
   sudo apt update
   sudo apt install -y libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
   ```
   *(For Fedora, Arch, and other distributions, refer to the official [Tauri v2 Prerequisites](https://v2.tauri.app/start/prerequisites/).)*
2. Install **Rust**:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```
3. Install **Node.js (LTS)**.

### Clone, Run & Build

```bash
git clone https://github.com/CenkerSipahi/PDFCake.git
cd PDFCake
npm install
```

Run the desktop app in development mode:
```bash
npm run tauri dev
```

Build native desktop installers for the current OS:
```bash
npm run tauri build
```

Optional frontend-only dev/preview (runs in the browser via the `bridge.ts` + `pdf-lib` fallback):
```bash
npm run dev
```

### Verification & Tests

```bash
npm run check                  # Svelte & TypeScript static check (svelte-check)
npm test                       # Frontend unit & pipeline tests (vitest run)
cargo test --manifest-path src-tauri/Cargo.toml   # Rust pdf_ops unit tests
```

---

## Version & Release Preservation Policy

PDFCake follows a strict **Version & Release Preservation Policy** so users and maintainers can always retrieve, verify, or roll back to any historical release:

1. **Milestone Git Tags (`v*`):** Every released milestone is tagged in Git using Semantic Versioning prefixed with `v` (for example, `v0.1.0`).
2. **Permanent GitHub Releases:** Every `v*` tag is permanently preserved on [GitHub Releases](https://github.com/CenkerSipahi/PDFCake/releases) with release notes matching [`CHANGELOG.md`](CHANGELOG.md). Old releases are never deleted.
3. **Cross-Platform Installers:** Each milestone release publishes native desktop installers built via Tauri v2 (`bundle.targets: "all"`):
   - **Windows:** `.msi` / `.exe`
   - **macOS:** `.dmg`
   - **Linux:** `.AppImage` / `.deb` / `.rpm`

---

## License

PDFCake is licensed under the **MIT License** — see [`LICENSE`](LICENSE).  
For complete dependency license details, see [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md).
