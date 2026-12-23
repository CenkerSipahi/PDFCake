export type ReadingFilter = 'original' | 'sepia' | 'soft-invert';

export type AnnotationTool = 'cursor' | 'highlight' | 'note' | 'draw' | 'text';

export type ThemeMode = 'light' | 'dark';

export type Language = 'en' | 'tr';

export interface NormalizedPoint {
  x: number; // 0..1 relative to page width
  y: number; // 0..1 relative to page height
}

export interface AnnotationItem {
  id: string;
  page: number; // 1-based page number
  type: 'highlight' | 'note' | 'draw' | 'text';
  color: string; // Hex color string e.g. '#F5C451'
  x: number; // normalized 0..1
  y: number; // normalized 0..1
  width?: number; // normalized 0..1 (for highlight / text box)
  height?: number; // normalized 0..1 (for highlight)
  text?: string; // for note / text
  points?: NormalizedPoint[]; // for freehand draw
  createdAt: number;
}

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
}
