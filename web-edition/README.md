# PDFCake Web / PWA Edition

Bu klasör, **PDFCake**'in tarayıcıda (sunucusuz, %100 istemci tarafında) çalışmaya hazır **Web / PWA sürümünü** belgelendirir ve gelecekteki bağımsız web yayını için referans olarak saklar.

## Nasıl Çalışır?

PDFCake, masaüstü (Tauri v2 + Rust `lopdf`) ve web (tarayıcı + `pdf-lib`) katmanlarını tek bir köprü arkasında ayırır:

- **[`../src/lib/pdf/bridge.ts`](../src/lib/pdf/bridge.ts):** `isTauri()` kontrolü ile masaüstünde yerel Rust komutlarını (`merge_pdfs`, `split_pdf`, `transform_pages`, `get_metadata`, `strip_metadata`, `compress_pdf`, `encrypt_pdf`, `decrypt_pdf`, `add_watermark_pdf`, `add_header_footer_pdf`, `extract_pdf_text_rust`, `compare_pdfs_rust`, `download_language_pack`), web ortamında ise otomatik olarak `webOps.ts` karşılıklarını çalıştırır.
- **[`../src/lib/pdf/webOps.ts`](../src/lib/pdf/webOps.ts):** Saf TypeScript + `pdf-lib` ile %100 tarayıcı içi PDF düzenleme, birleştirme, bölme, filigran, üst/alt bilgi, form doldurma, OCR katmanı ve dönüştürme motoru.
- **[`../src/lib/pdf/viewerEngine.ts`](../src/lib/pdf/viewerEngine.ts):** `pdfjs-dist` tabanlı sanallaştırılmış sayfa çizimi ve seçilebilir `TextLayer`.

## Özellik Uyumluluğu (Web vs Masaüstü)

| Özellik | Web Edition (Tarayıcı) | Desktop Edition (Tauri + Rust) |
| :--- | :---: | :---: |
| Görüntüleme, Zoom, Kitap Modu, Arama, Metin Seçimi | ✅ Tam | ✅ Tam |
| Vurgulama, Not, Çizim, İmza, Kalıcı Sansürleme | ✅ Tam | ✅ Tam |
| Birleştirme, Bölme, Döndürme, Yeniden Sıralama | ✅ `pdf-lib` | ✅ Rust `lopdf` |
| Filigran, Üst/Alt Bilgi, Görsel & Metin Ekleme | ✅ `pdf-lib` | ✅ Rust `lopdf` / `pdf-lib` |
| PDF Karşılaştırma (Diff) & PDF → TXT/MD | ✅ PDF.js | ✅ Rust `lopdf` (tek PDF.js) |
| AcroForm Doldurma & Düzleştirme | ✅ `pdf-lib` | ✅ `pdf-lib` |
| X.509 `.p12` PKCS#7 İmzalama / Doğrulama | ✅ `node-forge` | ✅ `node-forge` |
| Çevrimdışı OCR (TR/EN) | ✅ `tesseract.js` | ✅ Tesseract CLI → `tesseract.js` |
| AES-256 Şifreleme / Şifre Çözme (V5/R6) | ❌ Masaüstü gerekli | ✅ Rust `lopdf` |
| Disk "Birlikte Aç" & Çoklu Dosya Yolları | ❌ Tarayıcı sınırı | ✅ Yerel OS entegrasyonu |

## Web Sürümünü Yerelde Çalıştırma / Yayınlama

```bash
# Proje kök dizininde (Projeler/PDFCake)
npm install
npm run dev        # Geliştirme sunucusu (http://localhost:5173)
npm run build      # Statik web dağıtım paketi -> dist/
npm run preview    # dist/ çıktısını yerelde test et
```

`dist/` klasörü herhangi bir statik barındırma servisine (GitHub Pages, Cloudflare Pages, Netlify, Vercel) doğrudan yüklenebilir; hiçbir backend sunucusu gerekmez.
