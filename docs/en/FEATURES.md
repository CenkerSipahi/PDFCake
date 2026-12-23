# Features Reference

> **Language / Dil:** English | [Türkçe (Özellikler)](../tr/OZELLIKLER.md)  
> **Navigation:** [README](../../README.md) · [How It Works](HOW_IT_WORKS.md) · [Marketing](MARKETING.md) · [Changelog](../../CHANGELOG.md)

This document describes all features implemented in **PDFCake `v0.1.1`**.

| Warm Paper (Light) | Charcoal (Dark) + Soft Invert |
| :---: | :---: |
| ![Warm Paper Light reader](../assets/light-reader.png) | ![Charcoal Dark with Soft invert](../assets/dark-soft-invert.png) |
| **Warm Sepia + Search (`Ctrl+F`)** | **Command Palette (`Ctrl+K`)** |
| ![Warm sepia with search](../assets/warm-sepia-search.png) | ![Command Palette](../assets/command-palette.png) |

---

## 1. Document Opening & Tabbed Workspace

- **Multiple Tabs:** Open several PDFs side by side, switch tabs from the top bar, and track unsaved edits (`Unsaved changes` indicator) per tab.
- **Native Desktop Dialogs & Drag-and-Drop:** Open PDFs via `Ctrl/Cmd + O`, the **Open** button, or by dragging `.pdf` files directly onto the viewport.
- **Built-in Sample Guide:** Launch `pdfcake-sample-guide.pdf` directly from the empty-state screen or Command Palette to test reading, annotations, page tools, and metadata stripping without external files.
- **Strict Local Privacy:** All parsing, rendering, annotation embedding, and file saving occur locally on your device.

---

## 2. Reading Comfort & Navigation

- **Zoom & Fit-to-Width:** Zoom between `40%` (`0.4x`) and `300%` (`3.0x`), or click **Fit width** to size the current page to the available viewport width.
- **Three Non-Destructive Reading Filters (`Shift + I`):**
  - **Original:** Faithful document colors.
  - **Warm sepia:** Softens harsh white pages for long reading sessions.
  - **Soft invert:** Comfortable low-glare reading for dark environments.
- **Light & Dark Themes:** Switch between **Warm Paper** (light) and **Charcoal** (dark) UI themes; preferences persist in `localStorage`.
- **Collapsible Sidebar (`Ctrl/Cmd + B`):**
  - **Thumbnails pane:** Live low-memory page previews with quick page jumping and inline page actions.
  - **Outline pane:** Displays document bookmarks/table of contents when embedded in the PDF.
- **Full-Text Search (`Ctrl/Cmd + F`):** Searches extracted page text across the entire document (up to 200 matches), showing snippets and next/previous navigation.
- **Command Palette (`Ctrl/Cmd + K`):** Searchable action launcher with direct page jumping using `:<page>` syntax (e.g., typing `:15` jumps to page 15).

---

## 3. Annotations

Available from the floating viewport toolbar:

| Tool | Behavior |
| :--- | :--- |
| **Select / Scroll** | Default reading and scrolling mode |
| **Highlight** | Drag across any area of a page to place a translucent highlight overlay |
| **Note** | Click anywhere on a page to attach a sticky note with custom text |
| **Draw** | Freehand stroke drawing directly on the page |
| **Text** | Click anywhere on a page to insert a text label |

- **Editing Controls:** Includes **Undo annotation** and **Clear page annotations** for the active page.
- **Persistence on Save:** Saving (`Ctrl/Cmd + S` or `Ctrl/Cmd + Shift + S`) embeds annotations directly into the output PDF via `pdf-lib` so they remain visible in any standard PDF viewer.
- **Turkish Character Support in PDF Labels:** `webOps.ts` safely sanitizes Turkish characters (`ğ`, `Ğ`, `ş`, `Ş`, `ı`, `İ`) when writing WinAnsi standard font annotations.

---

## 4. Page & Document Studio

### Inline Sidebar Page Actions

- **Rotate 90° Clockwise:** Rotate individual pages directly from thumbnail controls or the Command Palette (`Rotate current page 90°`).
- **Reorder Pages:** Drag and drop thumbnails in the sidebar to reorder pages (automatically remapping existing unsaved annotations to the new page positions).
- **Delete Page:** Remove unwanted pages (guarded so a document always retains at least one page).
- **Extract Single Page:** Open a single page in a new tab immediately.

### Page Tools Modal

- **Merge PDFs:** Combine two or more PDF files (with optional inclusion of the active tab), reorder the file list (`Move up` / `Move down` / `Remove`), and save the merged PDF.
- **Split / Extract Pages:** Extract 1-based page selections such as `1-3, 5, 7-9`, optionally opening the extracted PDF in a new tab before or alongside saving.
- **Export Page as Image:** Render any page from the active document as **PNG** or **JPEG** at `1x`, `1.5x`, `2x`, or `3x` scale.

---

## 5. Metadata Inspection & Privacy Stripping

- **Metadata Viewer:** Inspects `Title`, `Author`, `Subject`, `Keywords`, `Creator`, `Producer`, and `Pages`.
- **One-Click Metadata Stripping:** Removes both trailer `Info` fields and XMP `Metadata` streams (catalog and page level) into a clean copy (`*-clean.pdf`) using Rust `lopdf` on desktop or `pdf-lib` in web fallback mode.

---

## 6. Bilingual Localization (`EN` / `TR`)

- Switch between **English** and **Türkçe** at any time from the top bar or Command Palette (`Switch language (EN / TR)`).
- Complete key parity between `en` and `tr` translation dictionaries is verified automatically by `tests/pdfcake.test.ts`.

---

## 7. Known Scope & Limitations in `v0.1.1`

- **Encrypted / Password-Protected PDFs:** The Rust `lopdf` backend explicitly rejects encrypted PDFs (`"Encrypted PDFs are not supported"`) rather than attempting decryption.
- **Digital Signatures & Interactive AcroForms:** Filling/signing cryptographic PDF forms is not part of `v0.1.1`.
- **Platform Binaries:** Build scripts target Windows, macOS, and Linux via Tauri v2 (`npm run tauri build`).
