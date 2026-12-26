# Third-Party Notices

**PDFCake** (`v0.6.0`) is licensed under the **GNU General Public License v3.0 (GPLv3)** (see [`LICENSE`](LICENSE)).

PDFCake is built exclusively on permissive open-source dependencies (**MIT**, **Apache-2.0**, and **ISC**).  
**Core Dependency License Policy:** PDFCake contains **zero AGPL or GPL core dependencies**.

---

## Core Runtime & Application Dependencies

| Component | Package / Crate | Version Spec | License | Role in PDFCake |
| :--- | :--- | :--- | :--- | :--- |
| **Tauri v2** | `tauri`, `tauri-build`, `tauri-plugin-dialog`, `tauri-plugin-fs`, `@tauri-apps/api`, `@tauri-apps/cli`, `@tauri-apps/plugin-dialog`, `@tauri-apps/plugin-fs` | `2` / `^2.1.x` / `^2.0.x` | **MIT OR Apache-2.0** | Native desktop window, IPC bridge, file dialogs, and filesystem access |
| **Svelte 5** | `svelte` | `^5.2.0` | **MIT** | Reactive desktop & web UI framework |
| **PDF.js** | `pdfjs-dist` | `^4.8.69` | **Apache-2.0** | PDF page rasterization, text extraction/search, and outline parsing |
| **pdf-lib** | `pdf-lib` | `^1.17.1` | **MIT** | Annotation embedding, sample PDF generation, and client-side/web fallback PDF operations |
| **lopdf** | `lopdf` | `0.42` | **MIT** | Native Rust PDF parsing, merging, splitting, compression, AES-256 encryption/decryption, and metadata stripping |
| **getrandom** | `getrandom` | `0.3` | **MIT OR Apache-2.0** | OS CSPRNG 32-byte key generation for AES-256 PDF encryption |
| **tesseract.js** | `tesseract.js` | `^7.0.0` | **Apache-2.0** | In-app offline OCR fallback (Turkish / English) when Tesseract CLI is not installed |
| **node-forge** | `node-forge` | `^1.4.5` | **BSD-3-Clause** | X.509 RSA-2048 `.p12` generation, detached PKCS#7 PDF signing, and digest verification |
| **reqwest** | `reqwest` | `0.13` | **MIT OR Apache-2.0** | Async HTTPS GitHub Release update checker in Rust core |
| **lucide-svelte** | `lucide-svelte` | `^0.460.0` | **ISC** | UI iconography |
| **Tailwind CSS** | `tailwindcss` | `^3.4.15` | **MIT** | Design token styling and responsive layout utilities |

---

## Supporting Serialization & Build Tooling

| Component | Package / Crate | Version Spec | License | Role in PDFCake |
| :--- | :--- | :--- | :--- | :--- |
| **Serde / Serde JSON** | `serde`, `serde_json` | `1` | **MIT OR Apache-2.0** | Rust ↔ Tauri IPC JSON serialization |
| **Vite** | `vite` | `^6.0.0` | **MIT** | Frontend bundler and dev server |
| **TypeScript** | `typescript` | `^5.6.3` | **Apache-2.0** | Static type checking |
| **Vitest** | `vitest` | `^2.1.5` | **MIT** | Unit and pipeline test runner |
| **svelte-check** | `svelte-check` | `^4.0.6` | **MIT** | Svelte template and TypeScript diagnostics |
| **PostCSS / Autoprefixer** | `postcss`, `autoprefixer` | `^8.4.49` / `^10.4.20` | **MIT** | CSS build pipeline |
| **jsdom** | `jsdom` | `^25.0.1` | **MIT** | DOM test environment for Vitest |
| **@sveltejs/vite-plugin-svelte** | `@sveltejs/vite-plugin-svelte` | `^5.0.0` | **MIT** | Svelte 5 Vite integration |

---

## License Summary

- **Apache-2.0** components (`pdfjs-dist`, `typescript`, dual-licensed Tauri/Serde crates): Users and redistributors must retain the Apache-2.0 copyright and license notices where applicable.
- **MIT / ISC** components (`svelte`, `pdf-lib`, `lopdf`, `tailwindcss`, `lucide-svelte`, etc.): Permissive licenses requiring preservation of copyright and permission notices.
- Transitive crates resolved by Cargo and transitive packages resolved by npm remain subject to their respective upstream permissive licenses; inspect `package-lock.json` or `cargo metadata` for full transitive dependency trees.
