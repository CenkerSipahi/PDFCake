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
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPLv3-blue.svg" alt="GPLv3 License" /></a>
  <img src="https://img.shields.io/badge/Version-0.6.0%20Stable-1F242D.svg" alt="Version 0.6.0 Stable" />
  <img src="https://img.shields.io/badge/Tauri-v2-24C8D8.svg" alt="Tauri v2" />
  <img src="https://img.shields.io/badge/Core-MIT%20%2F%20Apache--2.0-2E7D32.svg" alt="Zero AGPL/GPL core dependencies" />
</p>

---

<p align="center">
  <img src="docs/assets/pdfcake-demo.gif" alt="PDFCake v0.6.0 product showcase" width="840" />
</p>

---

## Install & OS Security Warnings (Windows / macOS / Linux)

> **Why do Windows SmartScreen or macOS Gatekeeper show a warning?**
> PDFCake is a **free, independent, early-stage open-source project**. It is not yet signed with paid Windows Authenticode or Apple Developer ID (`$99/yr`) certificates. I applied to the **[SignPath Foundation](https://signpath.org/)** free open-source code signing program, but the application was **not accepted yet because the project is still new and hasn't reached their required level of public adoption/notoriety**. I plan to reapply once the community grows — starring the repo or sharing it genuinely helps!

**Why you can trust and verify PDFCake:**
- **100% Open Source (GNU GPLv3):** Every line of Rust and frontend code is public in this repository.
- **Transparent GitHub Actions Builds:** Every installer on [GitHub Releases](https://github.com/CenkerSipahi/PDFCake/releases) is built directly from tagged source code by the public [`.github/workflows/release.yml`](.github/workflows/release.yml) workflow — not from a private machine. You can verify downloaded binaries against **`SHA256SUMS.txt`** (see [Security Policy](SECURITY.md)) or build from source (see [setup instructions](#rust--tauri-v2-setup--build-instructions)).
- **100% Local & Zero Telemetry:** Your PDFs never leave your device. No accounts, no cloud uploads, no ads, no analytics.

### Which Installer Should I Download?

| OS / Architecture | File Extension | Notes |
| :--- | :--- | :--- |
| **Windows (64-bit)** | `*_x64-setup.exe` | **Recommended** NSIS installer with language selector (EN/TR) & "Open With" support |
| **Windows (64-bit)** | `*_x64_en-US.msi` | Enterprise / MSI package |
| **macOS (Apple Silicon M1–M4)** | `*_aarch64.dmg` | Drag `PDFCake.app` into **Applications**, then run `xattr -cr` below |
| **Ubuntu / Debian / Linux Mint** | `*_amd64.deb` | Native Debian package (`sudo apt install ./PDFCake_*.deb`) |
| **Linux (Portable / Any Distro)** | `*_amd64.AppImage` | Single-file portable app (`chmod +x` + `libfuse2t64` / `libfuse2`) |
| **Fedora / RHEL / openSUSE** | `*.x86_64.rpm` | RPM package (`sudo dnf install ./PDFCake-*.rpm`) |

> *Note:* `*_aarch64.app.tar.gz` is an internal macOS app bundle archive — macOS users should download the **`.dmg`** file instead.

### How to Open on Each Platform

| OS | What You May See | How to Open Safely |
| :--- | :--- | :--- |
| **Windows** | SmartScreen: *"Windows protected your PC"* (*"Windows kişisel bilgisayarınızı korudu"*) | Click **More info** → **Run anyway** (**Ek bilgi** → **Yine de çalıştır**). |
| **macOS** | Gatekeeper: *"`PDFCake` is damaged and can't be opened. You should move it to the Trash."* (*"`PDFCake` hasar görmüş olduğu için açılamıyor."*) | The app is **not actually damaged** — macOS quarantines unsigned browser downloads. Drag `PDFCake.app` into **Applications**, then run `xattr -cr /Applications/PDFCake.app` once in **Terminal**. |
| **Linux (Ubuntu / Debian)** | `.deb` missing legacy libs on Ubuntu 24.04 or AppImage missing `libfuse.so.2` | Use `sudo apt install ./PDFCake_*_amd64.deb` (or `dpkg -i` + `sudo apt-get install -f` for `v0.6.0` on Ubuntu 24.04), or install `libfuse2t64` / `libfuse2` for AppImage. |

```bash
# macOS (run once after moving PDFCake.app to Applications)
xattr -cr /Applications/PDFCake.app

# Ubuntu 24.04 / 22.04 — .deb install (recommended)
sudo apt install ./PDFCake_*_amd64.deb
# If v0.6.0 reports libgtk-3-0 / libappindicator3-1 on Ubuntu 24.04:
sudo dpkg -i ./PDFCake_*_amd64.deb
sudo apt-get install -f

# Ubuntu — portable .AppImage
sudo apt install libfuse2t64   # use libfuse2 on Ubuntu 22.04
chmod +x PDFCake_*_amd64.AppImage
./PDFCake_*_amd64.AppImage

# If the window renders blank on Wayland / NVIDIA drivers:
WEBKIT_DISABLE_DMABUF_RENDERER=1 pdfcake
```

---

## Documentation Hub / Dokümantasyon (PDF)

| Language | How It Works | Features | Acrobat Comparison |
| :--- | :--- | :--- | :--- |
| **English** | [HOW_IT_WORKS.pdf](docs/en/HOW_IT_WORKS.pdf) | [FEATURES.pdf](docs/en/FEATURES.pdf) | [ACROBAT_COMPARISON.pdf](docs/en/ACROBAT_COMPARISON.pdf) |
| **Türkçe** | [NASIL_CALISIR.pdf](docs/tr/NASIL_CALISIR.pdf) | [OZELLIKLER.pdf](docs/tr/OZELLIKLER.pdf) | [ACROBAT_KARSILASTIRMA.pdf](docs/tr/ACROBAT_KARSILASTIRMA.pdf) |

- [Changelog & Release History](CHANGELOG.md)
- [Third-Party Notices & License Audit](THIRD_PARTY_NOTICES.md)
- Repository: [github.com/CenkerSipahi/PDFCake](https://github.com/CenkerSipahi/PDFCake)

---

## Why PDFCake?

<table>
  <tr>
    <td width="150" align="center">
      <img src="docs/assets/erm-actually-cat.jpg" alt="Erm Ackshuallay cat" width="132" />
    </td>
    <td>
      <strong>"UHHH WHY THE NAME IS PDFCAKE? IT DOESN'T MAKE SENSE UHHH"</strong><br /><br />
      Picture the <strong>whole cake</strong> as your personal info and computer's RAM. Bloated PDF apps try to swallow the entire thing — <strong>PDFCake</strong> only takes a tiny slice, <em>hence the logo is a piece of cake :)</em>
    </td>
  </tr>
</table>

### Real Idle RAM Comparison (Windows Task Manager)

<p align="center">
  <img src="docs/assets/ram-idle-comparison.svg" alt="Idle RAM Comparison: PDFCake 148.8 MB vs Adobe Acrobat 639.1 MB" width="760" />
</p>

| PDFCake Idle (`148.8 MB` · 7 processes) | Adobe Acrobat Idle (`639.1 MB` · 15 processes) |
| :---: | :---: |
| ![PDFCake idle RAM usage 148.8 MB in Windows Task Manager](docs/assets/ram-pdfcake-idle.png) | ![Adobe Acrobat idle RAM usage 639.1 MB in Windows Task Manager](docs/assets/ram-acrobat-idle.png) |

PDFCake is a **desktop-first** PDF reader, annotator, and page studio designed around calm typography, low-noise tools, and strict local privacy:

- **100% Local Processing:** Documents stay on your device. No cloud uploads, no telemetry, no account prompts.
- **Native Rust Backend + In-Memory PDF Engine:** Desktop file operations (`merge_pdfs`, `split_pdf`, `transform_pages`, `get_metadata`, `strip_metadata`, `compress_pdf`, `encrypt_pdf`, `decrypt_pdf`, `add_watermark_pdf`, `add_header_footer_pdf`) run natively in Rust via `lopdf` with atomic file writes, while [`src/lib/pdf/bridge.ts`](src/lib/pdf/bridge.ts) coordinates a local `pdf-lib` in-memory engine for annotations, forms, redaction, and layout tools.
- **Eye-Comfort Reading Filter (`Shift+I` — 3 Modes):** PDFCake's signature feature for comfortable long-session reading — press **`Shift+I`** (or click the eye icon) to cycle smoothly between **Original**, **Warm Sepia**, and **Soft Invert** without altering the underlying PDF. Reduces glare and eye strain during day or night reading!
- **Slate Dark Mode & 7 Color Palettes:** First-run palette picker with a Settings gear spotlight lets you choose Light/Dark and any of seven palettes (*Crimson Mint*, *Nordic Dusk*, *Sky Porcelain*, *Berry Lavender*, *Azure Breeze*, *Crimson Harbor*, *Mint Midnight*); change anytime in **Settings → Customization**.
- **Scrollable Auto-Shrinking Tab Bar:** Opening many PDFs smoothly shrinks tab width down to 65% (`210 px` → `136 px`), reveals left/right scroll arrows on overflow, and supports mouse wheel / touchpad horizontal scrolling.
- **3×2 Recent Files + Show More (Max 3×4):** Clean Home screen recent files grid with a centered **Show More** toggle revealing up to 12 files.
- **Single-Element Eraser & Locked Text Highlights:** Text-selected highlights stay anchored in place so you never accidentally drag them. Use the new **Eraser** tool on the left rail to delete only the exact highlight, note, drawing, text, or signature you left-click (undoable with `Ctrl+Z`).
- **Fullscreen Presentation Mode (`F12` / `⌘L`):** Launch right below the Reading Mode toggle in the right utility rail — smooth vertical scrolling, automatic portrait & landscape fit-to-page (re-fits on sidebar toggle or resize), a floating left sidebar toggle with annotation tools rail right beneath a divider (cursor, 3-mode highlighter, note, pen, text, signature, single-element eraser, undo), centered bottom controls (page arrows, zoom, fit page, 3-mode `Shift+I` reading filter, exit), and a bottom-right 5-second shrinking exit breadcrumb (3× faster on hover, instant dismiss on click).
- **Upgraded 8+8 Guided Tours:** Replayable 8-step App Tour and 8-step Tools Tour with keyboard shortcut badges and automatic temporary sidebar opening from **Settings → General** or **Command Palette (`Ctrl+K`)**.
- **In-App 1-Click Update Installer & Smart Notifications:** Checks **once per app launch** (no background polling), highlights the titlebar notification bell, and opens a 3-option startup popup (*Install update*, *Remind in 2 days*, *Don't remind me*) with a clean localized changelog (`locales/changelog.{en,tr}.json`) and **4-part version comparison** (`x.y.z.n`) so hotfix releases are detected automatically. All external GitHub links open reliably in your system browser via a safe HTTPS-only native opener.
- **Embedded PDF Text Editing & Organize Pages Mode:** Click **Edit PDF text** in the Edit sub-ribbon to replace embedded lines in place, or switch to **Organize** mode to reorder pages via instant zero-lag pointer drag-and-drop or up/down buttons (strictly active in Organize mode; auto-exits on **Save**). The left preview sidebar automatically scrolls to follow the active page, and the replayable **Tools Tour** lives in **Settings → General**.
- **Practical PDF Tools:** Merge, split, compress, export images, **Page Numbers**, **Crop margins**, **Grayscale**, and **2-Up sheet layout** — all 100% local.
- **Turkish-Safe `Ctrl+F` Search Highlighting:** Case-insensitive and Turkish `İ`/`I`/`ı`/`i` tolerant matching with direct yellow/orange highlights on the PDF text layer.
- **Landscape Auto-Fit, Tab Reordering & Scroll Memory:** Wide landscape PDFs auto-fit both width and height (minimum zoom down to `15%`), open tabs can be dragged to reorder live in the titlebar, switching tabs or returning from Home preserves exact scroll positions, and Fit-to-Width / zoom stay anchored on your current page.
- **Single-Instance "Open With" IPC, Binary Loading & Drag-and-Drop:** Opening a PDF via Windows **"Open With"**, setting PDFCake as your default app, or dropping a `.pdf` anywhere onto the window opens it immediately in a **new tab** inside your existing running instance (`tauri-plugin-single-instance` with normalized `string[]` payloads and sequential multi-file open). Handles spaces, quotes, `file://` URIs, Turkish UTF-8 characters, relative paths, and **OneDrive Files On-Demand** cloud placeholders (while preserving real symlink rejection), and streams bytes over **Tauri binary IPC** for faster, lower-memory loading.
- **Crisp 2× Rendering & Zero-Flicker Scroll Buffer:** Double-buffered offscreen rendering with a minimum `2.0×` supersampling floor (`MAX_VIEWPORT_DPR = 2.5`, `MAX_CANVAS_PIXELS = 16M`), `±1` adjacent page pre-rendering, a `96 MB` LRU canvas cache, and `600ms` off-screen eviction debounce keep pages razor-sharp and flicker-free during rapid scrolling or annotation dragging.
- **Docked Non-Overlapping Workspace:** Left quick-tools rail and right utility rail sit in docked flex columns that never cover PDF pages, with an always-visible vertical `50%–200%` zoom slider and a **Gapless (Comic)** reading mode toggle.
- **Edit Sub-Ribbon & 3-Mode Highlighting:** Includes `Ctrl+Z` / `Ctrl+Y` Undo/Redo, font size/bold/color controls, draggable/resizable text & image watermarks, a 3-mode Highlight popup (*Text select*, *Free crop*, *Highlight pen*), and movable annotations in cursor mode.
- **Selectable PDF Text & Wide Split Settings:** Visible pages mount a synchronized PDF.js `TextLayer` for smooth copy/paste. The 5-section **Settings** modal manages *General*, *Customization*, *GitHub Language Packs* (`English` / `Türkçe`), *Shortcuts*, and *Updates & Changelog*.
- **Open-Source Copyleft (GPLv3):** Licensed under **GNU GPLv3** while keeping all upstream core dependencies permissive (`MIT` / `Apache-2.0` / `ISC`).

---

## Why Rust + Tauri v2? (Language Comparison Matrix)

PDFCake runs native PDF operations (**merge, split, transform, compress, metadata strip, AES-256 V5/R6 encrypt/decrypt, watermark, header/footer, text extraction, and LCS PDF diff**) in **Rust** (`lopdf 0.42`), while keeping the desktop UI crisp in **Svelte 5**.

| Stack | Typical Installer Size | Idle RAM Footprint | Cold Startup | Memory Safety | Cross-Platform (Win/Mac/Linux) | Native "Open With" |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| **Rust + Tauri v2 (PDFCake)** | **~8–14 MB** | **~149 MB measured** | **Fast (<1s)** | **Compile-time guaranteed** | **Yes (single repo)** | **Yes** |
| Electron (Node + Chromium) | ~120–180 MB | ~250–450 MB | Moderate (1.5–3s) | GC (JS) | Yes | Yes |
| Python + PyQt / PySide | ~65–130 MB | ~140–240 MB | Slow (2–4s) | GC (Python) | Yes | Manual |
| C# / WPF (.NET) | ~50–95 MB | ~110–190 MB | Moderate | GC (.NET) | Windows-only (WPF) | Yes |
| C++ / Qt | ~25–50 MB | ~40–80 MB | Fast | Manual (risk of UAF/overflow) | Yes | Yes |
| Java / JavaFX | ~80–150 MB | ~180–320 MB | Slow (2–4s) | GC (JVM) | Yes | Manual |

*Typical ranges shown for desktop apps bundling a PDF viewer.*

---

## First-Run Walkthrough & Workspace Guide

PDFCake launches cleanly on the **Home Screen** (recent PDF cards with first-page thumbnails and file paths). The first time you open any PDF, PDFCake launches a built-in **8-step interactive spotlight tour** with a single crisp accent border pointing to every workspace area, plus a dedicated **8-step Tools Tour** with keyboard shortcut badges. You can replay either tour anytime from **Menu → Guided tour**, **Settings → General**, or the **Command Palette (`Ctrl+T` / `Ctrl+K`)**.

<p align="center">
  <img src="docs/assets/walkthrough.png" alt="PDFCake first-PDF interactive walkthrough" width="760" />
</p>

| Step | Area | What You Can Do |
| :---: | :--- | :--- |
| **1** | **Titlebar & Integrated Tabs** | Switch between open PDFs right inside the custom frameless window bar, open the Menu, or return Home. |
| **2** | **Action Ribbon** | Launch Edit (sub-ribbon), Convert, Compare, Batch, X.509 Cert Sign, E-Sign, Protect, and Forms (hidden on Home). |
| **3** | **Sidebar (Preview & Outline)** | Jump, rotate, extract, delete, or reorder pages; toggle anytime with **`Ctrl+B`**. |
| **4** | **Left Quick-Annotation Rail** | Switch between cursor (drag annotations), 3-mode Highlight popup, note, pen popup, text, signature, and redaction. |
| **5** | **Right Utility Rail** | Switch to two-page spread or Gapless (Comic) mode, jump pages, rotate, fit width, or drag the always-visible `50%–200%` zoom slider. |
| **6** | **Find Tools (`Ctrl+T` / `Ctrl+K`)** | Run any command from keyboard or type `:page` (e.g. `:3`) to jump straight to a page. |

---

## Desktop Screenshots

| Home Screen (Slate Dark + Crimson Mint) | Crimson Mint (Light) Reader & Zoom Slider |
| :---: | :---: |
| ![PDFCake Home Screen in Slate Dark theme](docs/assets/home-dark.png) | ![PDFCake Crimson Mint Light reader with vertical zoom slider](docs/assets/light-reader.png) |
| **Edit Sub-Ribbon & 3-Mode Highlight Popup** | **Wide Split Settings & Color Palettes** |
| ![PDFCake Edit Sub-Ribbon and Highlight popup](docs/assets/edit-highlight.png) | ![PDFCake Settings Customization with color palettes](docs/assets/settings-palettes.png) |
| **Warm Sepia + Inline Search (`Ctrl+F`) Match List** | **Slate Dark + Soft Invert Filter** |
| ![PDFCake Warm Sepia reading filter with clickable search match list](docs/assets/warm-sepia-search.png) | ![PDFCake Slate Dark theme with Soft Invert filter](docs/assets/dark-soft-invert.png) |
| **Two-Page Book Spread** | **Command Palette (`Ctrl+T` / `Ctrl+K`)** |
| ![PDFCake Two-page book spread](docs/assets/book-spread.png) | ![PDFCake Command Palette overlay](docs/assets/command-palette.png) |

*Captured at `1280×820` on desktop.*

---

## Key Features at a Glance

- **Multi-Tab Reader & Home Dashboard:** Launches on a clean Home Screen with first-page thumbnail recent file cards and full paths; open PDFs via file dialogs, Windows **"Open With"** (single-instance new tab), or dragging `.pdf` files anywhere onto the window.
- **Reading Comfort & 7 Color Palettes:** Light and Slate Dark themes with seven customizable palettes (*Crimson Mint*, *Nordic Dusk*, *Sky Porcelain*, *Berry Lavender*, *Azure Breeze*, *Crimson Harbor*, *Mint Midnight*), three non-destructive reading filters (`Original`, `Warm sepia`, `Soft invert`), two-page book spread, and **Gapless (Comic)** mode.
- **Navigation & Clickable Search (`Ctrl+F`):** Collapsible `Preview` & Outline sidebar (`Ctrl+B`), `←` / `→` single-page navigation, always-visible vertical `50%–200%` zoom slider, and inline text search with a clickable match list and page highlight ring.
- **Command Palette / Find Tools (`Ctrl+T` / `Ctrl+K`):** Filter actions by keyboard or type `:<page>` (for example `:12`) to jump directly to any page.
- **Rich Annotations & Edit Sub-Ribbon:** 3-mode Highlight popup (*Text select*, *Free crop*, *Highlight pen*), customizable Freehand Pen popup, Sticky Notes, styled Text Boxes, draggable/movable annotations, `Ctrl+Z` / `Ctrl+Y` Undo/Redo, and interactive draggable/resizable text or image **Watermarks**.
- **Page & Document Studio:** Merge multiple PDFs, split/extract ranges (`1-3, 5, 7-9`), rotate pages in 90° increments, delete pages, reorder pages, and export individual pages as `PNG` or `JPEG` (`1x`, `1.5x`, `2x`, `3x`).
- **Metadata, Compression, Forms & E-Sign:** Inspect/strip Info & XMP metadata, optimize PDFs (`Web` / `Balanced` / `Print`), fill/flatten AcroForm fields, and stamp reusable Draw/Type/PNG signatures.
- **Docked Frameless Desktop UI:** Custom 2-row titlebar with integrated PDF tabs, Menu dropdown, custom Minimize/Maximize/Close window controls, docked non-overlapping left & right rails, and smooth **`Ctrl + Mouse Wheel`** zoom.
- **Edit Studio, PDF Diff, Batch & Conversion Hub:** Add headers/footers, images, and styled text; compare PDFs with per-page LCS line diff; batch Compress/Strip/Watermark/Encrypt; convert Images/Markdown → PDF and PDF → TXT/Markdown.
- **X.509 PKCS#7 Signatures (`.p12`), Language Packs & Updater:** Generate RSA-2048 `.p12` certificates, apply/verify detached SHA-256 PKCS#7 signatures, download `English` / `Türkçe` language packs from GitHub inside **Settings**, and check GitHub Releases for updates via Rust `reqwest`.

See [FEATURES.pdf (EN)](docs/en/FEATURES.pdf), [OZELLIKLER.pdf (TR)](docs/tr/OZELLIKLER.pdf), or [ACROBAT_KARSILASTIRMA.pdf (TR)](docs/tr/ACROBAT_KARSILASTIRMA.pdf) for the complete reference.

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl+O` / `Cmd+O` | Open PDF file(s) |
| `Ctrl+S` / `Cmd+S` | Save active PDF |
| `Ctrl+Shift+S` / `Cmd+Shift+S` | Save active PDF as... |
| `Ctrl+K` / `Cmd+K` | Toggle Command Palette (supports `:page`) |
| `Ctrl+T` / `Cmd+T` | Find Tools (quick tool palette) |
| `Ctrl+B` / `Cmd+B` | Toggle Sidebar (Preview / Outline) |
| `Ctrl+F` / `Cmd+F` | Find text in active document (with match list) |
| `Ctrl+Z` / `Ctrl+Y` | Undo / Redo annotation |
| `↑` / `↓` | Scroll active PDF vertically |
| `PageUp` / `PageDown` | Previous / Next page |
| `←` / `→` | Previous / Next page (single-page view) |
| `F12` / `⌘L` | Toggle fullscreen Presentation Mode (`ESC` to exit) |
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
   - **Windows:** `.msi` / `.exe` *(unsigned open-source builds may trigger a Windows SmartScreen prompt until code signing is active — see [Install & OS Security Warnings](#install--os-security-warnings-windows--macos--linux); `.github/workflows/release.yml` already supports `CODESIGN_PFX_BASE64` and SignPath)*
   - **macOS:** `.dmg` *(unsigned builds show a Gatekeeper quarantine notice until notarized — run `xattr -cr /Applications/PDFCake.app` once after installing)*
   - **Linux:** `.AppImage` / `.deb` / `.rpm`

---

## Code Signing Policy & Privacy

- **Current Code Signing Status:** PDFCake is currently distributed **unsigned**. An application to the **[SignPath Foundation](https://signpath.org/)** free open-source code signing program was submitted, and was **declined for now due to the project being early-stage with limited public adoption/reputation**. The project plans to reapply as adoption grows. *(`.github/workflows/release.yml` already retains the SignPath and Authenticode hooks so signed releases can be enabled cleanly once approved.)*

- **Maintainer / Committers & Reviewers:** [Cenker Sipahi](https://github.com/CenkerSipahi) (sole project owner and release approver).
- **Development Transparency:** PDFCake is built with AI-assisted development tooling; every change, release artifact, and dependency is reviewed, tested, and approved by the maintainer before publication.
- **Privacy Policy:** PDFCake processes all PDF documents **100% locally on your device**. It collects no telemetry, no analytics, and no personal data, and never uploads documents to external servers. Network requests to GitHub occur only for the single startup update check, manual *Check for updates*, or *Download language pack*.

---

## License

PDFCake is licensed under the **GNU General Public License v3.0 (GPLv3)** — see [`LICENSE`](LICENSE).  
For complete dependency license details, see [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md).
