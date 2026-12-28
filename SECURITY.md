# Security Policy

PDFCake is an open-source, local-first desktop PDF application built with Tauri v2 and Rust. Security reports and responsible disclosures are welcome.

## Supported Versions

| Version | Supported |
| :--- | :---: |
| `0.6.x` (latest stable release) | Yes |
| `< 0.6.0` | No (please upgrade to the latest release) |

## Reporting a Vulnerability

Please **do not** open a public GitHub issue for unpatched security vulnerabilities.

Instead, report vulnerabilities privately through GitHub Security Advisories:
- [Report a vulnerability privately](https://github.com/CenkerSipahi/PDFCake/security/advisories/new)

Please include:
- A clear description of the issue and potential impact
- Steps to reproduce (and a minimal sample PDF if applicable)
- Operating system and PDFCake version

## Security Model & Guarantees

- **100% Local Document Processing:** PDF files are opened, edited, encrypted, redacted, and saved strictly on your device. Documents are never uploaded to any server.
- **Strict Content Security Policy (CSP):** `src-tauri/tauri.conf.json` enforces `default-src 'self'`, `object-src 'none'`, `base-uri 'self'`, `form-action 'none'`, and `frame-ancestors 'none'`.
- **Safe Native File Handling:** The Rust core (`src-tauri/src/pdf_ops.rs`) validates file extensions, rejects parent path traversal (`..`), verifies symlink targets safely, and uses atomic temporary-file writes (`sync_all` + `rename`) so source files are not corrupted on failure.
- **Minimal Network Surface:** Network requests occur only over HTTPS to GitHub for:
  1. Checking GitHub Releases for updates (once at startup or on manual request)
  2. Downloading optional language packs (`locales/*.json`) when explicitly requested in Settings

## Verifying Release Installers (`SHA256SUMS.txt`)

Every new GitHub Release built by [`.github/workflows/release.yml`](.github/workflows/release.yml) includes a `SHA256SUMS.txt` file generated directly inside GitHub Actions. Download `SHA256SUMS.txt` alongside your installer and verify its hash before installing:

**Windows (PowerShell):**
```powershell
Get-FileHash .\PDFCake_*_x64-setup.exe -Algorithm SHA256
```

**macOS (Terminal):**
```bash
shasum -a 256 PDFCake_*_aarch64.dmg
```

**Linux (Terminal):**
```bash
sha256sum -c SHA256SUMS.txt --ignore-missing
```
