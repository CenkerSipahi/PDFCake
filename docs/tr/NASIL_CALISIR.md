# PDFCake Nasıl Çalışır?

> **Dil / Language:** [English (How It Works)](../en/HOW_IT_WORKS.md) | Türkçe  
> **Gezinme:** [README](../../README.md) · [Özellikler](OZELLIKLER.md) · [Pazarlama](PAZARLAMA.md) · [Değişiklik Geçmişi](../../CHANGELOG.md)

PDFCake; **Tauri v2**, **Rust (`lopdf`)**, **Svelte 5**, **PDF.js** ve **`pdf-lib`** üzerine kurulu **masaüstü öncelikli (desktop-first)** bir PDF stüdyosudur. Mimari, görsel sayfa işlemeyi yapısal PDF manipülasyonundan ayırırken tüm işlemleri kullanıcının cihazında tamamen yerel olarak yürütür.

---

## 1. Üst Düzey Mimari

```
+-------------------------------------------------------------------+
|  Svelte 5 Masaüstü Arayüzü (src/App.svelte & src/lib/components/) |
|  - TopBar, Sidebar (Küçük Resimler + İçindekiler), PdfViewport    |
|  - CommandPalette, PageToolsModal, MetadataModal                  |
+--------------------------+----------------------------------------+
                           |
           +---------------+---------------+
           |                               |
           v                               v
+------------------------+    +-------------------------------------+
| Görüntüleme Motoru     |    | Platform Köprüsü (bridge.ts)        |
| (viewerEngine.ts)      |    | - isTauri() kontrolü                |
| - pdfjs-dist + Worker  |    +------------------+------------------+
| - ByteBudgetLruCache   |                       |
|   (96 MB / 16 MB)      |         +-------------+-------------+
+------------------------+         |                           |
                                   v                           v
                      +-------------------------+  +--------------------+
                      | Tauri v2 + Rust Motoru  |  | Web / Bellek Yedeği|
                      | (src-tauri/src/         |  | (webOps.ts)        |
                      |  pdf_ops.rs / lopdf)    |  | - pdf-lib          |
                      +-------------------------+  +--------------------+
```

---

## 2. Masaüstü Öncelikli Çekirdek ve `bridge.ts` Web Soyutlaması

PDFCake öncelikli olarak yerel masaüstü platformlarını (`Windows`, `macOS`, `Linux` — Tauri v2) hedeflerken, belge işlemlerini [`src/lib/pdf/bridge.ts`](../../src/lib/pdf/bridge.ts) içindeki temiz bir soyutlama katmanı üzerinden yönlendirir:

- **Ortam Algılama:** `isTauri()`, `window` üzerinde `__TAURI_INTERNALS__` bulunup bulunmadığını kontrol eder.
- **Masaüstü Yolu (Tauri v2 + Rust `lopdf`):** Tauri masaüstü penceresinde dosya yolları (`filePath` ve `outputPath`) mevcut olduğunda `bridge.ts`, `@tauri-apps/api/core` üzerinden Rust komutlarını (`merge_pdfs`, `split_pdf`, `transform_pages`, `get_metadata`, `strip_metadata`) çağırır; dosya açma ve kaydetme işlemleri için `@tauri-apps/plugin-dialog` ve `@tauri-apps/plugin-fs` eklentilerini kullanır.
- **Web / Bellek İçi Yedek Yol (`webOps.ts` + `pdf-lib`):** Tauri dışında (örneğin tarayıcıda `npm run dev` ile geliştirme veya gelecekteki olası bir web/PWA yayını) ya da diske kaydetmeden önceki bellek içi sekme dönüşümlerinde `bridge.ts`, `pdf-lib` kullanan [`src/lib/pdf/webOps.ts`](../../src/lib/pdf/webOps.ts) modülüne sorunsuz biçimde düşer.
- **Not ve İşaretlemeler (Annotations):** Görsel açıklamalar (`highlight`, `note`, `draw`, `text`) her sayfa için `0..1` normalize koordinatlarla uygulama durumunda tutulur ve kaydetme sırasında `applyAnnotations` → `savePdfWithAnnotations` (`pdf-lib`) üzerinden PDF bayt akışına gömülür.

---

## 3. Rust PDF Motoru (`src-tauri/src/pdf_ops.rs`)

Dosyadan dosyaya tüm yerel yapısal PDF komutları [`src-tauri/src/pdf_ops.rs`](../../src-tauri/src/pdf_ops.rs) içinde yer alır ve [`src-tauri/src/lib.rs`](../../src-tauri/src/lib.rs) dosyasında kaydedilir:

| Komut | Girdi | Çıktı / Davranış |
| :--- | :--- | :--- |
| `merge_pdfs` | `input_paths: Vec<String>`, `output_path: String` | Girdi dosyalarındaki nesne kimliklerini yeniden numaralandırır, kalıtılan sayfa niteliklerini düzleştirir, yeni `Pages` ağacı ve `Catalog` oluşturur, kullanılmayan nesneleri temizleyip sıkıştırır ve atomik olarak kaydeder |
| `split_pdf` | `input_path: String`, `pages: Vec<u32>`, `output_path: String` | İstenen 1 tabanlı sayfalar için `rotation: 0` planıyla `transform_pages` komutuna devreder |
| `transform_pages` | `input_path: String`, `page_plan: Vec<PageTransform>`, `output_path: String` | Sayfaları yeniden sıralar, çoğaltır, siler veya 90°'nin katları halinde döndürür (`rotation % 90 == 0`) |
| `get_metadata` | `input_path: String` | Trailer `Info` sözlüğündeki alanları (`Title`, `Author`, `Subject`, `Keywords`, `Creator`, `Producer`) UTF-16BE / UTF-8 çözümüyle ve `page_count` bilgisiyle okur |
| `strip_metadata` | `input_path: String`, `output_path: String` | Trailer `Info` kaydını, katalog düzeyindeki `Metadata` XMP akışını ve sayfa düzeyindeki `Metadata` girdilerini kaldırır; ardından nesneleri budar ve sıkıştırır |

### `pdf_ops.rs` Güvenlik ve Bütünlük Garantileri

1. **Yol Doğrulama:** `validate_input_path` ve `validate_output_path` boş yolları ve `..` (`Component::ParentDir`) üst dizin geçişlerini reddeder, girdi dosyasının varlığını doğrular ve çıktı dosyasında `.pdf` uzantısını zorunlu kılar.
2. **Şifreli PDF Koruması:** `load_pdf`, `doc.trailer.get(b"Encrypt")` alanını denetler ve bozuk çıktı üretmek yerine açık bir hata döndürür.
3. **Kalıtılan Niteliklerin Korunması:** `collect_inherited_attrs`, sayfaları taşımadan veya bölmeden önce `Parent` referanslarını izleyerek `MediaBox`, `CropBox`, `Resources` ve `Rotate` niteliklerini korur.
4. **Atomik Yazma:** `save_atomically`, PDF verisini süreç kimliğiyle adlandırılmış geçici bir dosyaya (`<dosya>.pdfcake.tmp.<pid>`) yazar, `flush()` ve `sync_all()` çağırır, ardından hedef çıktı yoluna yeniden adlandırır. Hata durumunda geçici dosya silinir.

---

## 4. Güvenlik ve En Az Yetki İzolasyonu

- **Pencere ve Yetenek Sınırları (`src-tauri/capabilities/default.json`):** `main` penceresine yalnızca `core:default`, `dialog:allow-open`, `dialog:allow-save`, `fs:allow-read-file` ve `fs:allow-write-file` izinleri verilir. Rastgele kabuk komutu çalıştırma veya ağ erişimi yetkisi tanımlanmaz.
- **İçerik Güvenliği Politikası (CSP — `src-tauri/tauri.conf.json`):** Kaynakları `'self'`, `blob:`, `data:` ve Tauri IPC (`ipc:`, `http://ipc.localhost`) ile sınırlar.

---

## 5. PDF İşleme, Sanallaştırma ve Sınırlı Bellek Yönetimi

[`src/lib/pdf/viewerEngine.ts`](../../src/lib/pdf/viewerEngine.ts) ve [`src/lib/pdf/lruCache.ts`](../../src/lib/pdf/lruCache.ts), uzun okuma oturumlarında canvas bellek kullanımını sıkı biçimde sınırlar:

- **Worker İzolasyonlu Ayrıştırma:** `loadPdfDocument`, `pdfjs-dist` (`pdf.worker.min.mjs`) işçisine göndermeden önce `Uint8Array` tamponunu kopyalar (`bytes.slice()`); böylece worker transferi aktif sekmenin kaynak baytlarını geçersiz kılmaz.
- **Görünür Sayfa Sanallaştırması:** [`src/lib/components/PdfViewport.svelte`](../../src/lib/components/PdfViewport.svelte) yalnızca görünür sayfaları ve `±1` sayfalık tampon aralığını işler.
- **Bayt Bütçeli LRU Önbellekler:**
  - Ana görüntüleme alanı canvas önbelleği: **`96 MB`** (`96 * 1024 * 1024` bayt — `PdfViewport.svelte`).
  - Kenar çubuğu küçük resim önbelleği: **`16 MB`** (`16 * 1024 * 1024` bayt — [`src/lib/components/Sidebar.svelte`](../../src/lib/components/Sidebar.svelte)).
  - Bütçe aşıldığında en az kullanılan canvas çıkarılır ve `releaseCanvasMemory(canvas)` (`canvas.width = 0; canvas.height = 0`) çağrılarak bitmap belleği hemen serbest bırakılır.
- **Kontrollü HiDPI Ölçekleme:** `renderPageToCanvas`, çok yüksek yoğunluklu ekranlarda aşırı bellek ayrımını önlemek için `window.devicePixelRatio` değerini en fazla `2` ile sınırlar.

---

## 6. Doğrulama ve Otomatik Testler

PDFCake her iki katman için de otomatik testler içerir:

- **Önyüz ve `pdf-lib` Hattı (`tests/pdfcake.test.ts` — `npm test`):**
  - `ByteBudgetLruCache` çıkarma, bütçe aşımı ve temizleme geri çağrıları.
  - `parsePageRange` sıra koruma, tekrar temizleme ve geçersiz aralık reddi.
  - Uçtan uca `createSamplePdf` → `mergePdfBytes` → `extractPdfPages` → `transformPdfPages` → `savePdfWithAnnotations` (Türkçe karakter temizliği dahil) → `stripPdfMetadata` döngüsü.
  - `en` / `tr` çeviri anahtarı birebir eşitlik denetimi.
- **Rust Arka Ucu (`src-tauri/src/pdf_ops.rs` — `cargo test`):**
  - `merges_multiple_pdfs`, `splits_selected_pages`, `transforms_pages_reorder_rotate_delete`, `reads_and_strips_metadata` ve `rejects_invalid_paths_and_rotations`.
