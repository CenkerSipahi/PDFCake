# How PDFCake Works

> **Language / Dil:** English | [Türkçe (Nasıl Çalışır?)](../tr/NASIL_CALISIR.md)  
> **Navigation:** [README](../../README.md) · [Features](FEATURES.md) · [Marketing](MARKETING.md) · [Changelog](../../CHANGELOG.md)

PDFCake is a **desktop-first** PDF studio built on **Tauri v2**, **Rust (`lopdf`)**, **Svelte 5**, **PDF.js**, and **`pdf-lib`**. Its architecture separates visual rendering from structural PDF manipulation while keeping every operation strictly local to the user's device.

---

## 1. High-Level Architecture

```
+-------------------------------------------------------------------+
|  Svelte 5 Desktop UI (src/App.svelte & src/lib/components/)       |
|  - TopBar, Sidebar (Thumbnails + Outline), PdfViewport            |
|  - CommandPalette, PageToolsModal, MetadataModal                  |
+--------------------------+----------------------------------------+
                           |
           +---------------+---------------+
           |                               |
           v                               v
+------------------------+    +-------------------------------------+
| Viewer Engine          |    | Platform Bridge (bridge.ts)         |
| (viewerEngine.ts)      |    | - Checks isTauri()                  |
| - pdfjs-dist + Worker  |    +------------------+------------------+
| - ByteBudgetLruCache   |                       |
|   (96 MB / 16 MB)      |         +-------------+-------------+
+------------------------+         |                           |
                                   v                           v
                      +-------------------------+  +--------------------+
                      | Tauri v2 + Rust Backend |  | Web / Memory Fallback
                      | (src-tauri/src/         |  | (webOps.ts)        |
                      |  pdf_ops.rs via lopdf)  |  | - pdf-lib          |
                      +-------------------------+  +--------------------+
```

---

## 2. Desktop-First Core & `bridge.ts` Web Abstraction

PDFCake targets native desktop platforms first (`Windows`, `macOS`, `Linux` via Tauri v2), while routing document operations through a clean abstraction layer in [`src/lib/pdf/bridge.ts`](../../src/lib/pdf/bridge.ts):

- **Environment Detection:** `isTauri()` checks whether `__TAURI_INTERNALS__` is present on `window`.
- **Desktop Path (Tauri v2 + Rust `lopdf`):** When running in the Tauri desktop window with filesystem paths (`filePath` and `outputPath`), `bridge.ts` invokes Rust commands (`merge_pdfs`, `split_pdf`, `transform_pages`, `get_metadata`, `strip_metadata`) via `@tauri-apps/api/core` and opens/saves files using `@tauri-apps/plugin-dialog` and `@tauri-apps/plugin-fs`.
- **Web / In-Memory Fallback (`webOps.ts` + `pdf-lib`):** When running outside Tauri (e.g., `npm run dev` in a browser or an optional future web/PWA build) or when performing in-memory tab transformations prior to saving to disk, `bridge.ts` falls back cleanly to [`src/lib/pdf/webOps.ts`](../../src/lib/pdf/webOps.ts) powered by `pdf-lib`.
- **Annotations:** Visual annotations (`highlight`, `note`, `draw`, `text`) are tracked with normalized `0..1` coordinates per page in app state and embedded into the PDF byte stream on save via `applyAnnotations` → `savePdfWithAnnotations` (`pdf-lib`).

---

## 3. Rust PDF Engine (`src-tauri/src/pdf_ops.rs`)

All native file-to-file structural PDF commands live in [`src-tauri/src/pdf_ops.rs`](../../src-tauri/src/pdf_ops.rs) and are registered in [`src-tauri/src/lib.rs`](../../src-tauri/src/lib.rs):

| Command | Input | Output / Behavior |
| :--- | :--- | :--- |
| `merge_pdfs` | `input_paths: Vec<String>`, `output_path: String` | Renumbers object IDs across inputs, flattens inherited page attributes, builds a new `Pages` tree and `Catalog`, prunes/compresses, and saves atomically |
| `split_pdf` | `input_path: String`, `pages: Vec<u32>`, `output_path: String` | Delegates to `transform_pages` with `rotation: 0` for each requested 1-based page |
| `transform_pages` | `input_path: String`, `page_plan: Vec<PageTransform>`, `output_path: String` | Reorders, duplicates, deletes, or rotates pages (`rotation % 90 == 0`), updating `Rotate` relative to existing page rotation |
| `get_metadata` | `input_path: String` | Reads trailer `Info` dictionary (`Title`, `Author`, `Subject`, `Keywords`, `Creator`, `Producer`) with UTF-16BE / UTF-8 decoding plus `page_count` |
| `strip_metadata` | `input_path: String`, `output_path: String` | Removes trailer `Info`, catalog `Metadata` XMP stream, and per-page `Metadata` entries, then prunes unreachable objects and compresses |

### Safety & Integrity Guarantees in `pdf_ops.rs`

1. **Path Validation:** `validate_input_path` and `validate_output_path` reject empty strings, reject any `..` (`Component::ParentDir`) traversal, verify that input files exist, and enforce a `.pdf` output extension.
2. **Encrypted PDF Protection:** `load_pdf` inspects `doc.trailer.get(b"Encrypt")` and returns an explicit error instead of silently producing corrupted output.
3. **Inherited Attribute Preservation:** Before moving or splitting pages, `collect_inherited_attrs` walks `Parent` references to preserve `MediaBox`, `CropBox`, `Resources`, and `Rotate`.
4. **Atomic Writes:** `save_atomically` writes serialized bytes to a process-scoped temporary file (`<filename>.pdfcake.tmp.<pid>`), calls `flush()` and `sync_all()`, and renames it onto the target output path. On error, the temporary file is removed.

---

## 4. Security & Least-Privilege Sandboxing

- **Window & Capabilities (`src-tauri/capabilities/default.json`):** The `main` window only grants `core:default`, `dialog:allow-open`, `dialog:allow-save`, `fs:allow-read-file`, and `fs:allow-write-file`. No arbitrary shell execution or network fetch permissions are granted.
- **Content Security Policy (`src-tauri/tauri.conf.json`):** Restricts sources to `'self'`, `blob:`, `data:`, and Tauri IPC (`ipc:`, `http://ipc.localhost`).

---

## 5. PDF Rendering, Virtualization & Bounded Memory

[`src/lib/pdf/viewerEngine.ts`](../../src/lib/pdf/viewerEngine.ts) and [`src/lib/pdf/lruCache.ts`](../../src/lib/pdf/lruCache.ts) keep canvas memory bounded during long reading sessions:

- **Worker-Isolated Parsing:** `loadPdfDocument` clones the `Uint8Array` (`bytes.slice()`) before passing it to `pdfjs-dist` (`pdf.worker.min.mjs`) so worker buffer transfers never detach the active tab's source bytes.
- **Visible-Page Virtualization:** [`src/lib/components/PdfViewport.svelte`](../../src/lib/components/PdfViewport.svelte) tracks visible pages and renders only the active viewport range with a `±1` page buffer.
- **Byte-Budgeted LRU Caches:**
  - Main viewport canvas cache: **`96 MB`** (`96 * 1024 * 1024` bytes) in `PdfViewport.svelte`.
  - Sidebar thumbnail canvas cache: **`16 MB`** (`16 * 1024 * 1024` bytes) in [`src/lib/components/Sidebar.svelte`](../../src/lib/components/Sidebar.svelte).
  - When the byte budget is exceeded, the least-recently-used canvas triggers `releaseCanvasMemory(canvas)` (`canvas.width = 0; canvas.height = 0`) to release backing bitmap memory immediately.
- **Controlled HiDPI Scaling:** `renderPageToCanvas` caps `window.devicePixelRatio` at `2` to prevent excessive backing-store allocations on ultra-dense displays.

---

## 6. Verification & Automated Tests

PDFCake includes unit and integration tests for both layers:

- **Frontend & `pdf-lib` Pipeline (`tests/pdfcake.test.ts`, run via `npm test`):**
  - `ByteBudgetLruCache` eviction, oversized-entry handling, and clear callbacks.
  - `parsePageRange` order preservation, deduplication, and invalid-range rejection.
  - Full `createSamplePdf` → `mergePdfBytes` → `extractPdfPages` → `transformPdfPages` → `savePdfWithAnnotations` (including Turkish character sanitization) → `stripPdfMetadata` round-trip.
  - `en` / `tr` translation key parity check.
- **Rust Backend (`src-tauri/src/pdf_ops.rs`, run via `cargo test`):**
  - `merges_multiple_pdfs`, `splits_selected_pages`, `transforms_pages_reorder_rotate_delete`, `reads_and_strips_metadata`, and `rejects_invalid_paths_and_rotations`.
