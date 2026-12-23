use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct I18n {
    pub lang: String,
    strings: HashMap<String, String>,
}

impl I18n {
    pub fn load_initial(preferred: Option<&str>) -> Self {
        let lang = preferred
            .and_then(parse_lang_code)
            .or_else(read_installer_lang)
            .unwrap_or_else(|| "en".to_string());
        Self::for_lang(&lang)
    }

    pub fn for_lang(lang: &str) -> Self {
        let code = parse_lang_code(lang).unwrap_or_else(|| "en".to_string());
        let mut strings = if code == "tr" {
            bundled_tr()
        } else {
            bundled_en()
        };

        // Overlay downloaded disk pack if present
        if let Some(dir) = locales_dir() {
            let p = dir.join(format!("{code}.json"));
            if let Ok(raw) = fs::read_to_string(p) {
                if let Ok(map) = serde_json::from_str::<HashMap<String, String>>(&raw) {
                    for (k, v) in map {
                        strings.insert(k, v);
                    }
                }
            }
        }

        Self {
            lang: code,
            strings,
        }
    }

    pub fn apply_pack(&mut self, code: &str, map: HashMap<String, String>) {
        self.lang = parse_lang_code(code).unwrap_or_else(|| "en".to_string());
        self.strings = if self.lang == "tr" {
            bundled_tr()
        } else {
            bundled_en()
        };
        for (k, v) in map {
            self.strings.insert(k, v);
        }
    }

    pub fn tr<'a>(&'a self, key: &'a str) -> &'a str {
        self.strings.get(key).map(String::as_str).unwrap_or(key)
    }

    pub fn is_tr(&self) -> bool {
        self.lang == "tr"
    }
}

pub fn parse_lang_code(raw: &str) -> Option<String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "tr" | "tr-tr" | "turkish" => Some("tr".to_string()),
        "en" | "en-us" | "en-gb" | "english" => Some("en".to_string()),
        _ => None,
    }
}

pub fn app_config_dir() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("com.cenkersipahi.pdfcake"))
}

pub fn locales_dir() -> Option<PathBuf> {
    app_config_dir().map(|d| d.join("locales"))
}

pub fn read_installer_lang() -> Option<String> {
    let path = app_config_dir()?.join("install-lang.txt");
    let raw = fs::read_to_string(path).ok()?;
    parse_lang_code(&raw)
}

fn bundled_en() -> HashMap<String, String> {
    let pairs = [
        ("preview", "Preview"),
        ("outline", "Outline"),
        ("menu", "Menu"),
        ("home", "Home"),
        ("open", "Open"),
        ("save", "Save"),
        ("save_as", "Save As"),
        ("close", "Close"),
        ("cancel", "Cancel"),
        ("confirm", "Confirm"),
        ("settings", "Settings"),
        ("edit", "Edit"),
        ("tools", "Tools"),
        ("merge", "Merge"),
        ("split", "Split"),
        ("compress", "Compress"),
        ("metadata", "Metadata"),
        ("strip_meta", "Strip Metadata"),
        ("encrypt", "AES-256 Lock"),
        ("decrypt", "Unlock PDF"),
        ("compare", "Compare"),
        ("watermark", "Watermark"),
        ("header_footer", "Header & Footer"),
        ("ocr", "Offline OCR"),
        ("print", "Print"),
        ("export_text", "Export TXT/MD"),
        ("find_text", "Find text (Ctrl+F)"),
        ("find_tools", "Find tools (Ctrl+T)"),
        ("recent_files", "Recent files"),
        ("no_recents", "No recent files yet. Open a PDF or drag & drop any PDF file here."),
        ("restore_session", "Restore last session"),
        ("clear_history", "Clear history"),
        ("welcome_sub", "Ultra-lightweight native Rust PDF studio. Zero WebView overhead, local-first privacy."),
        ("drop_hint", "Drop PDF anywhere to open in a new tab"),
        ("hl_text", "Text Select"),
        ("hl_crop", "Free Crop"),
        ("hl_pen", "Highlight Pen"),
        ("single_page", "Single Page"),
        ("book_spread", "Book Spread"),
        ("gapless", "Gapless (Comic)"),
        ("fit_width", "Fit Width"),
        ("rotate", "Rotate 90°"),
        ("undo", "Undo (Ctrl+Z)"),
        ("redo", "Redo (Ctrl+Y)"),
        ("color", "Color"),
        ("thickness", "Thickness"),
        ("general", "General"),
        ("customization", "Customization"),
        ("language_packs", "Language Packs"),
        ("shortcuts", "Shortcuts"),
        ("updates", "Updates & Changelog"),
        ("light_mode", "Light Mode"),
        ("dark_mode", "Dark Mode"),
        ("download_github", "Download from GitHub"),
        ("check_updates", "Check for updates"),
        ("guided_tour", "Guided Tour"),
        ("tour_skip", "Skip"),
        ("tour_back", "Back"),
        ("tour_next", "Next"),
        ("tour_finish", "Finish"),
    ];
    pairs.into_iter().map(|(k, v)| (k.into(), v.into())).collect()
}

fn bundled_tr() -> HashMap<String, String> {
    let pairs = [
        ("preview", "Önizleme"),
        ("outline", "İçindekiler"),
        ("menu", "Menü"),
        ("home", "Ana Sayfa"),
        ("open", "Aç"),
        ("save", "Kaydet"),
        ("save_as", "Farklı Kaydet"),
        ("close", "Kapat"),
        ("cancel", "İptal"),
        ("confirm", "Onayla"),
        ("settings", "Ayarlar"),
        ("edit", "Düzenle"),
        ("tools", "Araçlar"),
        ("merge", "Birleştir"),
        ("split", "Böl / Çıkar"),
        ("compress", "Sıkıştır"),
        ("metadata", "Meta Veri"),
        ("strip_meta", "Meta Veri Temizle"),
        ("encrypt", "AES-256 Kilitle"),
        ("decrypt", "Şifre Kaldır"),
        ("compare", "Karşılaştır"),
        ("watermark", "Filigran"),
        ("header_footer", "Üst / Alt Bilgi"),
        ("ocr", "Çevrimdışı OCR"),
        ("print", "Yazdır"),
        ("export_text", "TXT/MD Dışa Aktar"),
        ("find_text", "Metin bul (Ctrl+F)"),
        ("find_tools", "Araç bul (Ctrl+T)"),
        ("recent_files", "Son açılan dosyalar"),
        ("no_recents", "Henüz son dosya yok. Bir PDF açın veya pencerenin herhangi bir yerine sürükleyip bırakın."),
        ("restore_session", "Son oturumu geri yükle"),
        ("clear_history", "Geçmişi temizle"),
        ("welcome_sub", "Ultra hafif saf Rust PDF stüdyosu. WebView yükü yok, %100 yerel gizlilik."),
        ("drop_hint", "Yeni sekmede açmak için herhangi bir PDF'i pencereye bırakın"),
        ("hl_text", "Metin Seçerek"),
        ("hl_crop", "Serbest Kırpma"),
        ("hl_pen", "Fosforlu Kalem"),
        ("single_page", "Tek Sayfa"),
        ("book_spread", "Kitap Modu"),
        ("gapless", "Boşluksuz (Çizgi Roman)"),
        ("fit_width", "Genişliğe Sığdır"),
        ("rotate", "90° Döndür"),
        ("undo", "Geri Al (Ctrl+Z)"),
        ("redo", "Yinele (Ctrl+Y)"),
        ("color", "Renk"),
        ("thickness", "Kalınlık"),
        ("general", "Genel"),
        ("customization", "Özelleştirme"),
        ("language_packs", "Dil Paketleri"),
        ("shortcuts", "Kısayollar"),
        ("updates", "Güncellemeler & Değişiklikler"),
        ("light_mode", "Aydınlık Mod"),
        ("dark_mode", "Karanlık Mod"),
        ("download_github", "GitHub'dan İndir"),
        ("check_updates", "Güncellemeleri kontrol et"),
        ("guided_tour", "Uygulama Turu"),
        ("tour_skip", "Atla"),
        ("tour_back", "Geri"),
        ("tour_next", "İleri"),
        ("tour_finish", "Bitir"),
    ];
    pairs.into_iter().map(|(k, v)| (k.into(), v.into())).collect()
}
