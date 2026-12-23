# Pazarlama ve Lansman Kiti (TR)

> **Dil / Language:** [English (Marketing)](../en/MARKETING.md) | Türkçe  
> **Gezinme:** [README](../../README.md) · [Nasıl Çalışır?](NASIL_CALISIR.md) · [Özellikler](OZELLIKLER.md) · [Değişiklik Geçmişi](../../CHANGELOG.md)

---

## 1. Konumlandırma İfadesi

**Bulut yüklemeleri, abonelikler veya ağır kurumsal yazılımlar olmadan** PDF okuma, not alma, birleştirme, bölme ve meta veri temizleme ihtiyacı duyan araştırmacılar, geliştiriciler, öğrenciler ve gizliliğe önem veren profesyoneller için **PDFCake**; yerel Rust (`lopdf`) + Tauri v2 çekirdeğini sade bir Svelte 5 okuma deneyimiyle birleştiren, **AGPL/GPL çekirdek bağımlılığı içermeyen** hafif ve MIT lisanslı bir masaüstü PDF stüdyosudur.

**Ana Slogan:** *PDF belgeleri için sade netlik.*

---

## 2. Değer Önermeleri (Doğrulanmış Gerçekler)

1. **Mimariden Gelen Yerel Gizlilik:** Dosyalar kullanıcının cihazında kalır. Yerleşik meta veri temizleyici, belgeleri paylaşmadan önce `Info` ve XMP `Metadata` akışlarını kaldırır.
2. **Sakin ve Odaklı Arayüz:** Warm Paper açık tema ve Charcoal koyu tema, üç okuma filtresi (`Orijinal`, `Sıcak sepya`, `Yumuşak ters çevirme`) ve klavye odaklı Komut Paleti (`Ctrl/Cmd+K`).
3. **Masaüstü Öncelikli, Web Taşınabilir:** Ağır dosya işlemleri masaüstünde Rust (`lopdf`) ile atomik olarak çalışır; `bridge.ts` ise tarayıcı/PWA ortamları için temiz bir `pdf-lib` yedeğini korur.
4. **Esnek Açık Kaynak Yığını:** Sıfır AGPL/GPL çekirdek bağımlılığıyla tamamen MIT / Apache-2.0 / ISC uyumlu (`Tauri v2`, `Svelte 5`, `PDF.js`, `pdf-lib`, `lopdf`, `Tailwind CSS`, `lucide-svelte`).
5. **Sürüm ve Yayın Koruma Politikası:** Her kilometre taşı (`v*`) GitHub Releases üzerinde Windows, macOS ve Linux kurulum paketleriyle kalıcı olarak arşivlenir.

---

## 3. İletişim İlkeleri

- Doğrulanmamış RAM tüketimi, açılış süresi veya diğer PDF yazılımlarıyla sentetik hız kıyaslama rakamları **paylaşmayın**.
- Bunun yerine mimari gerçekleri vurgulayın: `96 MB` / `16 MB` bayt bütçeli LRU canvas önbellekleri, `±1` görünür sayfa sanallaştırması, Rust atomik dosya kaydı ve sıfır AGPL/GPL bağımlılığı.
- **Canlı Ekran Görüntüleri:** Derlenmiş uygulamadan alınan 4 adet `1280×820` ekran görüntüsü `docs/assets/` altında yer alır (`light-reader.png`, `dark-soft-invert.png`, `warm-sepia-search.png`, `command-palette.png`).

---

## 4. Kullanıma Hazır Lansman Metinleri

### GitHub Depo Açıklaması ve Etiketler

- **Açıklama:** `PDF belgeleri için sade netlik — Tauri v2, Rust, Svelte 5, PDF.js ve pdf-lib ile geliştirilmiş hafif, yerel öncelikli, MIT lisanslı çok platformlu masaüstü PDF stüdyosu.`
- **Konu Etiketleri:** `pdf`, `pdf-viewer`, `pdf-editor`, `tauri`, `rust`, `svelte`, `lopdf`, `pdfjs`, `pdf-lib`, `open-source`, `mit-license`, `desktop-app`, `local-first`

### Geliştirici Toplulukları / Blog Duyuru Taslağı

> **Başlık:** PDFCake v0.1.1: Tauri v2, Rust ve Svelte 5 ile Hafif ve Yerel Öncelikli Masaüstü PDF Stüdyosu (MIT)
>
> Günlük PDF işleri — temiz bir arayüzde belge okumak, önemli yerleri işaretlemek, iki PDF'i birleştirmek, belirli sayfaları ayıklamak veya paylaşım öncesi meta verileri silmek — çoğu zaman kullanıcıları reklam dolu bulut sitelerine ya da hantal yazılımlara mecbur bırakıyor.
>
> **PDFCake v0.1.1** (`https://github.com/CenkerSipahi/PDFCake`) bu soruna tamamen yerel ve MIT lisanslı bir masaüstü çözümü sunuyor:
> - **Tauri v2 + Rust (`lopdf`) çekirdeği:** `merge_pdfs`, `split_pdf`, `transform_pages`, `get_metadata` ve `strip_metadata` komutlarını yol doğrulama ve atomik geçici dosya yazımıyla yerel olarak çalıştırır.
> - **Sınırlı bellekli PDF.js görüntüleyici:** Görünür sayfa sanallaştırması (`±1` tampon) ve tahliye edilen canvas belleklerini anında sıfırlayan bayt bütçeli LRU önbellekleri (`96 MB` ana görünüm, `16 MB` küçük resimler).
> - **`bridge.ts` ile temiz `pdf-lib` yedeği:** Vurgulama, yapışkan not, serbest çizim ve metin açıklamalarını PDF'e gömer; ayrıca masaüstü kabuğu olmadan tarayıcıda çalışabilmeyi sağlar.
> - **Okuma konforu ve Türkçe/İngilizce destek:** Warm Paper / Charcoal temaları, `Orijinal` / `Sıcak sepya` / `Yumuşak ters çevirme` filtreleri, `Ctrl/Cmd+K` Komut Paleti (`:sayfa` atlama), tam metin arama ve canlı `EN / TR` dil değişimi.
> - **Sıfır AGPL/GPL çekirdek bağımlılığı:** Baştan sona MIT / Apache-2.0 / ISC uyumlu açık kaynak yığını.

### Kısa Sosyal Medya Paylaşımı (X / LinkedIn)

> **PDFCake v0.1.1** yayında — PDF belgeleri için sade netlik.
>
> - %100 yerel: bulut yüklemesi yok, hesap istemi yok
> - Okuma, arama, açıklama ekleme, birleştirme, bölme, döndürme, PNG/JPEG dışa aktarma ve meta veri temizliği
> - Tauri v2, Rust (`lopdf`), Svelte 5, PDF.js ve `pdf-lib`
> - MIT Lisansı · Sıfır AGPL/GPL çekirdek bağımlılığı · Türkçe & İngilizce
>
> GitHub: https://github.com/CenkerSipahi/PDFCake
