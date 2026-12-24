export type ReadingFilter = 'original' | 'sepia' | 'soft-invert';

export type AnnotationTool =
  | 'cursor'
  | 'highlight'
  | 'note'
  | 'draw'
  | 'text'
  | 'edit-text'
  | 'signature'
  | 'erase'
  | 'redact';

export type ThemeMode = 'light' | 'dark';

export type Language = 'en' | 'tr';

export type CompressProfile = 'web' | 'balanced' | 'print';

export interface CompressResult {
  originalBytes: number;
  compressedBytes: number;
  savedPercent: number;
}

export interface OcrResult {
  text: string;
  engine: 'tesseract-cli' | 'tesseract-js';
}

export interface NormalizedPoint {
  x: number; // 0..1 relative to page width
  y: number; // 0..1 relative to page height
}

export interface AnnotationItem {
  id: string;
  page: number; // 1-based page number
  type: 'highlight' | 'note' | 'draw' | 'text' | 'edit-text' | 'signature' | 'redact';
  color: string; // Hex color string e.g. '#F5C451'
  bgColor?: string; // Cover rectangle color for 'edit-text'
  strokeWidth?: number; // px for draw / highlight pen
  fontSize?: number; // px for text
  bold?: boolean;
  x: number; // normalized 0..1
  y: number; // normalized 0..1
  width?: number; // normalized 0..1 (for highlight / text box / signature / redact)
  height?: number; // normalized 0..1 (for highlight / signature / redact)
  text?: string; // for note / text
  points?: NormalizedPoint[]; // for freehand draw / highlight pen
  imageDataUrl?: string; // PNG data URL for signature annotations
  locked?: boolean; // true for text-selected highlights so they stay anchored in place
  createdAt: number;
}

export type HighlightMode = 'text' | 'crop' | 'pen';

export interface PagePlanItem {
  sourcePage: number; // 1-based index in source PDF
  rotation: number; // clockwise degrees: 0, 90, 180, 270
}

export interface PdfMetadata {
  title: string;
  author: string;
  subject: string;
  keywords: string;
  creator: string;
  producer: string;
  pageCount: number;
}

export interface OutlineItem {
  title: string;
  page: number | null; // 1-based target page if resolvable
  items: OutlineItem[];
}

export interface SearchMatch {
  page: number; // 1-based
  indexInPage: number;
  snippet: string;
}

export interface FormFieldInfo {
  name: string;
  type: 'text' | 'checkbox' | 'dropdown' | 'radio';
  value: string | boolean;
  options?: string[];
  readOnly: boolean;
}

export interface RecentFileEntry {
  name: string;
  filePath?: string;
  pageCount: number;
  thumbnailDataUrl?: string;
  lastOpenedAt: number;
}

export interface SavedSignature {
  id: string;
  label: string;
  dataUrl: string;
  createdAt: number;
}

export interface UpdateInfo {
  currentVersion: string;
  latestVersion: string;
  hasUpdate: boolean;
  releaseUrl: string;
  releaseNotes: string;
  downloadUrl?: string;
  assetName?: string;
}

export interface DiffLine {
  type: 'same' | 'add' | 'del';
  text: string;
}

export interface PageDiffResult {
  page: number;
  lines: DiffLine[];
  additions: number;
  deletions: number;
}

export interface PdfTab {
  id: string;
  title: string;
  filePath?: string; // present when opened via Tauri native dialog
  bytes: Uint8Array;
  pageCount: number;
  currentPage: number;
  zoom: number; // 1.0 = 100%
  dirty: boolean;
  annotations: AnnotationItem[];
  rotationByPage: Record<number, number>; // optional per-page clockwise rotation override (0/90/180/270)
  password?: string; // kept in memory only for reopening encrypted documents during the session
}
