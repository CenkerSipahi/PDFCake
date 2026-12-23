# Özellikler Başvuru Kılavuzu

> **Dil / Language:** [English (Features)](../en/FEATURES.md) | Türkçe  
> **Gezinme:** [README](../../README.md) · [Nasıl Çalışır?](NASIL_CALISIR.md) · [Pazarlama](PAZARLAMA.md) · [Değişiklik Geçmişi](../../CHANGELOG.md)

Bu belge **PDFCake `v0.1.1`** sürümünde sunulan tüm özellikleri açıklar.

| Warm Paper (Açık Tema) | Charcoal (Koyu Tema) + Yumuşak Ters Çevirme |
| :---: | :---: |
| ![Warm Paper Açık Tema](../assets/light-reader.png) | ![Charcoal Koyu Tema ve Yumuşak Ters Çevirme](../assets/dark-soft-invert.png) |
| **Sıcak Sepya + Arama (`Ctrl+F`)** | **Komut Paleti (`Ctrl+K`)** |
| ![Sıcak Sepya ve Arama Çubuğu](../assets/warm-sepia-search.png) | ![Komut Paleti](../assets/command-palette.png) |

---

## 1. Belge Açma ve Çok Sekmeli Çalışma Alanı

- **Çoklu Sekme:** Birden fazla PDF dosyasını aynı anda açın, üst çubuktan sekmeler arasında geçin ve kaydedilmemiş değişiklikleri (`Kaydedilmemiş değişiklikler` göstergesi) sekme bazında takip edin.
- **Yerel Dosya İletişim Kutuları ve Sürükle-Bırak:** PDF'leri `Ctrl/Cmd + O` kısayoluyla, **Aç** düğmesiyle veya `.pdf` dosyalarını doğrudan görüntüleme alanına sürükleyerek açın.
- **Yerleşik Örnek Belge:** Harici bir dosya gerektirmeden okuma, açıklama ekleme, sayfa araçları ve meta veri temizliğini denemek için boş durum ekranından veya Komut Paleti'nden `pdfcake-sample-guide.pdf` belgesini başlatın.
- **Tam Yerel Gizlilik:** Tüm ayrıştırma, görüntüleme, açıklama gömme ve kaydetme işlemleri yalnızca cihazınızda gerçekleşir.

---

## 2. Okuma Konforu ve Gezinme

- **Yakınlaştırma ve Genişliğe Sığdırma:** `%40` (`0.4x`) ile `%300` (`3.0x`) arasında yakınlaştırın veya **Genişliğe sığdır** düğmesiyle aktif sayfayı mevcut pencere genişliğine oturtun.
- **Üç Tahribatsız Okuma Filtresi (`Shift + I`):**
  - **Orijinal:** Belgenin özgün renkleri.
  - **Sıcak sepya:** Uzun okuma oturumlarında parlak beyaz arka planı yumuşatır.
  - **Yumuşak ters çevirme:** Karanlık ortamlarda göz yormayan okuma sağlar.
- **Açık ve Koyu Temalar:** **Warm Paper** (açık) ve **Charcoal** (koyu) arayüz temaları arasında geçiş yapın; tema tercihi `localStorage` üzerinde saklanır.
- **Daraltılabilir Kenar Çubuğu (`Ctrl/Cmd + B`):**
  - **Küçük resimler sekmesi:** Düşük bellek bütçeli canlı sayfa önizlemeleri, hızlı sayfa atlama ve satır içi sayfa işlemleri.
  - **İçindekiler sekmesi:** PDF dosyasına gömülü yer imlerini/içindekiler ağacını gösterir.
- **Tam Metin Arama (`Ctrl/Cmd + F`):** Belgenin tüm sayfalarından çıkarılan metinde arama yapar (200 eşleşmeye kadar), bağlam parçacıkları ve önceki/sonraki eşleşme gezinmesi sunar.
- **Komut Paleti (`Ctrl/Cmd + K`):** Eylemleri filtreleyin veya `:<sayfa>` yazarak (örneğin `:15`) doğrudan ilgili sayfaya atlayın.

---

## 3. Açıklamalar ve İşaretleme (Annotations)

Görüntüleme alanı üzerindeki yüzen araç çubuğundan erişilir:

| Araç | Davranış |
| :--- | :--- |
| **Seç / Kaydır** | Varsayılan okuma ve kaydırma modu |
| **Vurgula** | Sayfa üzerinde herhangi bir alanı sürükleyerek yarı saydam vurgu katmanı ekler |
| **Not** | Sayfanın herhangi bir yerine tıklayarak özel metinli yapışkan not ekler |
| **Çiz** | Doğrudan sayfa üzerinde serbest el çizimi yapar |
| **Metin** | Sayfanın herhangi bir yerine metin etiketi yerleştirir |

- **Düzenleme Kontrolleri:** **Açıklamayı geri al** ve aktif sayfa için **Sayfa açıklamalarını temizle** düğmelerini içerir.
- **Kaydederken Kalıcı Gömme:** Belgeyi kaydettiğinizde (`Ctrl/Cmd + S` veya `Ctrl/Cmd + Shift + S`), açıklamalar `pdf-lib` aracılığıyla doğrudan çıktı PDF'ine gömülür ve tüm standart PDF görüntüleyicilerde görünür hale gelir.
- **Türkçe Karakter Desteği:** `webOps.ts`, WinAnsi standart yazı tipi açıklamaları yazılırken Türkçe karakterleri (`ğ`, `Ğ`, `ş`, `Ş`, `ı`, `İ`) güvenli biçimde dönüştürerek hata oluşmasını engeller.

---

## 4. Sayfa ve Belge Stüdyosu

### Kenar Çubuğu Sayfa İşlemleri

- **Saat Yönünde 90° Döndür:** Küçük resim kontrollerinden veya Komut Paleti'nden (`Geçerli sayfayı 90° döndür`) tek sayfaları döndürün.
- **Sayfaları Yeniden Sırala:** Kenar çubuğundaki küçük resimleri sürükleyip bırakarak sayfaların sırasını değiştirin (kaydedilmemiş açıklamalar yeni sayfa konumlarına otomatik eşlenir).
- **Sayfayı Sil:** İstenmeyen sayfaları kaldırın (belgede en az bir sayfa kalacak şekilde korunur).
- **Tek Sayfa Çıkar:** Seçilen sayfayı anında yeni bir sekmede açın.

### Sayfa Araçları Penceresi (Page Tools)

- **PDF Birleştir:** İki veya daha fazla PDF dosyasını (isteğe bağlı olarak aktif belgeyi dahil ederek) birleştirin, sıralamayı değiştirin (`Yukarı taşı` / `Aşağı taşı` / `Dosyayı kaldır`) ve kaydedin.
- **Böl / Sayfa Çıkar:** `1-3, 5, 7-9` gibi 1 tabanlı sayfa aralıklarını yeni bir PDF olarak çıkarın ve isteğe bağlı olarak sonucu yeni bir sekmede açın.
- **Sayfayı Görsel Olarak Dışa Aktar:** Aktif belgenin herhangi bir sayfasını **PNG** veya **JPEG** formatında `1x`, `1.5x`, `2x` veya `3x` çözünürlük ölçeğinde dışa aktarın.

---

## 5. Meta Veri İnceleme ve Gizlilik Temizliği

- **Meta Veri Görüntüleyici:** `Başlık`, `Yazar`, `Konu`, `Anahtar Kelimeler`, `Oluşturan`, `Üretici` ve `Sayfa` sayısını gösterir.
- **Tek Tıkla Meta Veri Temizliği:** Masaüstünde Rust `lopdf`, web yedek modunda `pdf-lib` kullanarak hem trailer `Info` alanlarını hem de katalog/sayfa düzeyindeki XMP `Metadata` akışlarını temizleyip yeni bir kopya (`*-clean.pdf`) kaydeder.

---

## 6. Çift Dilli Arayüz (`EN` / `TR`)

- Üst çubuktan veya Komut Paleti'nden (`Dili değiştir (EN / TR)`) istediğiniz anda **English** ve **Türkçe** arasında geçiş yapın.
- `en` ve `tr` sözlükleri arasındaki tüm anahtarların birebir eşitliği `tests/pdfcake.test.ts` tarafından otomatik olarak doğrulanır.

---

## 7. `v0.1.1` Kapsam Sınırları

- **Şifreli / Parola Korumalı PDF'ler:** Rust `lopdf` motoru şifreli PDF dosyalarını çözmeye çalışmak yerine açıkça reddeder (`"Encrypted PDFs are not supported"`).
- **Kriptografik İmzalar ve Etkileşimli AcroFormlar:** Dijital imza ve form doldurma işlemleri `v0.1.1` kapsamına dahil değildir.
- **Platform Paketleri:** Derleme betikleri Tauri v2 (`npm run tauri build`) üzerinden Windows, macOS ve Linux hedeflerini destekler.
