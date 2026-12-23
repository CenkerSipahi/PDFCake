import { derived, writable } from 'svelte/store';
import type { Language } from './types';

export const en = {
  appName: 'PDFCake',
  // Top bar
  toggleSidebar: 'Toggle sidebar',
  openPdf: 'Open',
  openSample: 'Open sample PDF',
  newTabTooltip: 'Open a PDF document',
  closeTab: 'Close tab',
  pageOf: 'of',
  pageInputLabel: 'Jump to page',
  zoomOut: 'Zoom out',
  zoomIn: 'Zoom in',
  fitWidth: 'Fit width',
  readingFilter: 'Reading filter',
  filterOriginal: 'Original',
  filterSepia: 'Warm sepia',
  filterSoftInvert: 'Soft invert',
  toggleTheme: 'Toggle theme',
  themeLight: 'Light mode',
  themeDark: 'Dark mode',
  toggleLang: 'Switch language',
  commandPalette: 'Command palette',
  save: 'Save',
  saveAs: 'Save as',
  saved: 'Saved',
  unsavedChanges: 'Unsaved changes',
  tools: 'Tools',
  metadata: 'Metadata',
  // Sidebar
  thumbnails: 'Thumbnails',
  outline: 'Outline',
  noOutline: 'No bookmarks found in this document.',
  pageLabel: 'Page',
  rotatePage: 'Rotate 90° clockwise',
  deletePage: 'Delete page',
  extractPage: 'Extract page',
  reorderHint: 'Drag thumbnails to reorder pages.',
  cannotDeleteLastPage: 'A document must keep at least one page.',
  // Viewport & empty state
  welcomeTitle: 'Quiet clarity for PDF documents',
  welcomeSubtitle: 'Open, read, annotate, and organize PDFs locally. No cloud uploads or account prompts.',
  dropHere: 'Drop a PDF file here to open',
  shortcutOpen: 'Open file',
  shortcutPalette: 'Command palette',
  shortcutSidebar: 'Toggle sidebar',
  shortcutSearch: 'Find in document',
  shortcutFilter: 'Cycle reading filter',
  localOnlyNote: 'Files stay on your device.',
  // Search bar
  searchPlaceholder: 'Find in document...',
  searchPrev: 'Previous match',
  searchNext: 'Next match',
  searchClose: 'Close search',
  searchNoMatches: 'No matches',
  searchSearching: 'Searching...',
  // Annotation toolbar
  toolCursor: 'Select / Scroll',
  toolHighlight: 'Highlight',
  toolNote: 'Note',
  toolDraw: 'Draw',
  toolText: 'Text',
  undoAnnotation: 'Undo annotation',
  clearAnnotations: 'Clear page annotations',
  notePrompt: 'Add note text:',
  textPrompt: 'Add text label:',
  annotationHintHighlight: 'Drag across the page to highlight a region.',
  annotationHintNote: 'Click anywhere on the page to place a note.',
  annotationHintDraw: 'Drag on the page to draw freehand.',
  annotationHintText: 'Click anywhere on the page to place text.',
  // Command palette
  palettePlaceholder: 'Type a command or :page number...',
  paletteNoResults: 'No matching commands.',
  paletteJumpToPage: 'Jump to page',
  cmdOpen: 'Open PDF file',
  cmdOpenSample: 'Open sample PDF',
  cmdMerge: 'Merge PDFs',
  cmdSplit: 'Split / Extract pages',
  cmdExportImage: 'Export page as image',
  cmdMetadata: 'View metadata',
  cmdStripMetadata: 'Strip metadata & save',
  cmdRotateCurrent: 'Rotate current page 90°',
  cmdCycleFilter: 'Cycle reading filter',
  cmdToggleTheme: 'Toggle light / dark theme',
  cmdToggleLang: 'Switch language (EN / TR)',
  cmdSave: 'Save PDF',
  cmdSaveAs: 'Save PDF as...',
  cmdCloseTab: 'Close current tab',
  // Page tools modal
  toolsTitle: 'Page tools',
  tabMerge: 'Merge PDFs',
  tabSplit: 'Split / Extract',
  tabExport: 'Export image',
  mergeDescription: 'Combine two or more PDF files in the order listed below.',
  addFiles: 'Add PDF files',
  moveUp: 'Move up',
  moveDown: 'Move down',
  removeFile: 'Remove file',
  mergeEmpty: 'Add at least two PDF files to merge.',
  mergeButton: 'Merge & save',
  includeCurrentDoc: 'Include current document',
  splitDescription: 'Extract specific pages into a new PDF file.',
  splitRangeLabel: 'Page range',
  splitRangePlaceholder: 'e.g. 1-3, 5, 7-9',
  splitRangeHelp: 'Enter 1-based page numbers separated by commas.',
  splitOpenNewTab: 'Open result in a new tab',
  splitButton: 'Extract & save',
  exportDescription: 'Render a page from the active document as a raster image.',
  exportPageLabel: 'Page number',
  exportFormatLabel: 'Format',
  exportScaleLabel: 'Resolution scale',
  exportButton: 'Export image',
  // Metadata modal
  metadataTitle: 'Document metadata',
  metaTitle: 'Title',
  metaAuthor: 'Author',
  metaSubject: 'Subject',
  metaKeywords: 'Keywords',
  metaCreator: 'Creator',
  metaProducer: 'Producer',
  metaPages: 'Pages',
  metaEmpty: 'Not set',
  stripMetadataButton: 'Strip metadata & save',
  stripMetadataHelp: 'Removes identifying document properties (title, author, subject, keywords, creator, producer) before saving a clean copy.',
  close: 'Close',
  cancel: 'Cancel',
  // Status & errors
  loading: 'Loading...',
  errorOpen: 'Could not open PDF file.',
  errorSave: 'Could not save PDF file.',
  errorMerge: 'Could not merge PDF files.',
  errorSplit: 'Could not extract pages.',
  errorExport: 'Could not export image.',
  errorMetadata: 'Could not update metadata.',
  errorInvalidRange: 'Enter a valid page range within document bounds.',
  errorInvalidPage: 'Page number is out of range.',
  statusSaved: 'Document saved.',
  statusMerged: 'PDF files merged.',
  statusExtracted: 'Pages extracted.',
  statusExported: 'Page image exported.',
  statusStripped: 'Metadata stripped and saved.',
  statusRotated: 'Page rotated.',
  statusDeleted: 'Page deleted.',
  statusReordered: 'Pages reordered.',
} as const;

export type TranslationKey = keyof typeof en;

export const tr: Record<TranslationKey, string> = {
  appName: 'PDFCake',
  // Top bar
  toggleSidebar: 'Kenar çubuğunu aç/kapat',
  openPdf: 'Aç',
  openSample: 'Örnek PDF aç',
  newTabTooltip: 'PDF belgesi aç',
  closeTab: 'Sekmeyi kapat',
  pageOf: '/',
  pageInputLabel: 'Sayfaya git',
  zoomOut: 'Uzaklaştır',
  zoomIn: 'Yakınlaştır',
  fitWidth: 'Genişliğe sığdır',
  readingFilter: 'Okuma filtresi',
  filterOriginal: 'Orijinal',
  filterSepia: 'Sıcak sepya',
  filterSoftInvert: 'Yumuşak ters çevirme',
  toggleTheme: 'Temayı değiştir',
  themeLight: 'Açık tema',
  themeDark: 'Koyu tema',
  toggleLang: 'Dili değiştir',
  commandPalette: 'Komut paleti',
  save: 'Kaydet',
  saveAs: 'Farklı kaydet',
  saved: 'Kaydedildi',
  unsavedChanges: 'Kaydedilmemiş değişiklikler',
  tools: 'Araçlar',
  metadata: 'Meta veri',
  // Sidebar
  thumbnails: 'Küçük resimler',
  outline: 'İçindekiler',
  noOutline: 'Bu belgede yer imi bulunamadı.',
  pageLabel: 'Sayfa',
  rotatePage: 'Saat yönünde 90° döndür',
  deletePage: 'Sayfayı sil',
  extractPage: 'Sayfayı çıkar',
  reorderHint: 'Sayfaları sıralamak için küçük resimleri sürükleyin.',
  cannotDeleteLastPage: 'Bir belgede en az bir sayfa kalmalıdır.',
  // Viewport & empty state
  welcomeTitle: 'PDF belgeleri için sade netlik',
  welcomeSubtitle: 'PDF dosyalarını yerel olarak açın, okuyun, not ekleyin ve düzenleyin. Bulut yüklemesi veya hesap istemi yok.',
  dropHere: 'Açmak için bir PDF dosyasını buraya bırakın',
  shortcutOpen: 'Dosya aç',
  shortcutPalette: 'Komut paleti',
  shortcutSidebar: 'Kenar çubuğu',
  shortcutSearch: 'Belgede ara',
  shortcutFilter: 'Okuma filtresi',
  localOnlyNote: 'Dosyalar cihazınızda kalır.',
  // Search bar
  searchPlaceholder: 'Belgede ara...',
  searchPrev: 'Önceki eşleşme',
  searchNext: 'Sonraki eşleşme',
  searchClose: 'Aramayı kapat',
  searchNoMatches: 'Eşleşme yok',
  searchSearching: 'Aranıyor...',
  // Annotation toolbar
  toolCursor: 'Seç / Kaydır',
  toolHighlight: 'Vurgula',
  toolNote: 'Not',
  toolDraw: 'Çiz',
  toolText: 'Metin',
  undoAnnotation: 'Açıklamayı geri al',
  clearAnnotations: 'Sayfa açıklamalarını temizle',
  notePrompt: 'Not metni girin:',
  textPrompt: 'Metin etiketi girin:',
  annotationHintHighlight: 'Bir alanı vurgulamak için sayfada sürükleyin.',
  annotationHintNote: 'Not eklemek için sayfada bir yere tıklayın.',
  annotationHintDraw: 'Serbest çizim için sayfada sürükleyin.',
  annotationHintText: 'Metin yerleştirmek için sayfada bir yere tıklayın.',
  // Command palette
  palettePlaceholder: 'Bir komut veya :sayfa numarası yazın...',
  paletteNoResults: 'Eşleşen komut bulunamadı.',
  paletteJumpToPage: 'Sayfaya git',
  cmdOpen: 'PDF dosyası aç',
  cmdOpenSample: 'Örnek PDF aç',
  cmdMerge: 'PDF birleştir',
  cmdSplit: 'Sayfa böl / çıkar',
  cmdExportImage: 'Sayfayı görsel olarak dışa aktar',
  cmdMetadata: 'Meta verileri görüntüle',
  cmdStripMetadata: 'Meta verileri temizle ve kaydet',
  cmdRotateCurrent: 'Geçerli sayfayı 90° döndür',
  cmdCycleFilter: 'Okuma filtresini değiştir',
  cmdToggleTheme: 'Açık / koyu temayı değiştir',
  cmdToggleLang: 'Dili değiştir (EN / TR)',
  cmdSave: 'PDF kaydet',
  cmdSaveAs: 'PDF farklı kaydet...',
  cmdCloseTab: 'Geçerli sekmeyi kapat',
  // Page tools modal
  toolsTitle: 'Sayfa araçları',
  tabMerge: 'PDF Birleştir',
  tabSplit: 'Böl / Çıkar',
  tabExport: 'Görsel aktar',
  mergeDescription: 'İki veya daha fazla PDF dosyasını aşağıdaki sırayla birleştirin.',
  addFiles: 'PDF dosyası ekle',
  moveUp: 'Yukarı taşı',
  moveDown: 'Aşağı taşı',
  removeFile: 'Dosyayı kaldır',
  mergeEmpty: 'Birleştirmek için en az iki PDF dosyası ekleyin.',
  mergeButton: 'Birleştir ve kaydet',
  includeCurrentDoc: 'Açık belgeyi ekle',
  splitDescription: 'Belirli sayfaları yeni bir PDF dosyasına çıkarın.',
  splitRangeLabel: 'Sayfa aralığı',
  splitRangePlaceholder: 'örn. 1-3, 5, 7-9',
  splitRangeHelp: '1 tabanlı sayfa numaralarını virgülle ayırarak girin.',
  splitOpenNewTab: 'Sonucu yeni sekmede aç',
  splitButton: 'Çıkar ve kaydet',
  exportDescription: 'Etkin belgedeki bir sayfayı görsel dosyası olarak dışa aktarın.',
  exportPageLabel: 'Sayfa numarası',
  exportFormatLabel: 'Biçim',
  exportScaleLabel: 'Çözünürlük ölçeği',
  exportButton: 'Görseli dışa aktar',
  // Metadata modal
  metadataTitle: 'Belge meta verileri',
  metaTitle: 'Başlık',
  metaAuthor: 'Yazar',
  metaSubject: 'Konu',
  metaKeywords: 'Anahtar kelimeler',
  metaCreator: 'Oluşturucu',
  metaProducer: 'Üretici',
  metaPages: 'Sayfa sayısı',
  metaEmpty: 'Tanımlanmamış',
  stripMetadataButton: 'Meta verileri temizle ve kaydet',
  stripMetadataHelp: 'Temiz bir kopya kaydetmeden önce tanımlayıcı belge özelliklerini (başlık, yazar, konu, anahtar kelimeler, oluşturucu, üretici) kaldırır.',
  close: 'Kapat',
  cancel: 'İptal',
  // Status & errors
  loading: 'Yükleniyor...',
  errorOpen: 'PDF dosyası açılamadı.',
  errorSave: 'PDF dosyası kaydedilemedi.',
  errorMerge: 'PDF dosyaları birleştirilemedi.',
  errorSplit: 'Sayfalar çıkarılamadı.',
  errorExport: 'Görsel dışa aktarılamadı.',
  errorMetadata: 'Meta veriler güncellenemedi.',
  errorInvalidRange: 'Belge sınırları içinde geçerli bir sayfa aralığı girin.',
  errorInvalidPage: 'Sayfa numarası sınır dışında.',
  statusSaved: 'Belge kaydedildi.',
  statusMerged: 'PDF dosyaları birleştirildi.',
  statusExtracted: 'Sayfalar çıkarıldı.',
  statusExported: 'Sayfa görseli dışa aktarıldı.',
  statusStripped: 'Meta veriler temizlendi ve kaydedildi.',
  statusRotated: 'Sayfa döndürüldü.',
  statusDeleted: 'Sayfa silindi.',
  statusReordered: 'Sayfalar yeniden sıralandı.',
};

const STORAGE_KEY = 'pdfcake_lang';

function readInitialLanguage(): Language {
  try {
    if (typeof window !== 'undefined' && window.localStorage) {
      const saved = window.localStorage.getItem(STORAGE_KEY);
      if (saved === 'tr' || saved === 'en') {
        return saved;
      }
    }
  } catch {
    // Ignore storage access errors
  }
  return 'en';
}

export const dictionaries: Record<Language, Record<TranslationKey, string>> = {
  en,
  tr,
};

export const lang = writable<Language>(readInitialLanguage());

lang.subscribe((value) => {
  try {
    if (typeof window !== 'undefined' && window.localStorage) {
      window.localStorage.setItem(STORAGE_KEY, value);
    }
    if (typeof document !== 'undefined') {
      document.documentElement.lang = value;
    }
  } catch {
    // Ignore storage access errors
  }
});

export function setLanguage(next: Language): void {
  lang.set(next);
}

export function toggleLanguage(): void {
  lang.update((current) => (current === 'en' ? 'tr' : 'en'));
}

export const t = derived(lang, ($lang) => dictionaries[$lang]);
