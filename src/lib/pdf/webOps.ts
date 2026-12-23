import {
  PDFCheckBox,
  PDFDocument,
  PDFDropdown,
  PDFName,
  PDFRadioGroup,
  PDFTextField,
  StandardFonts,
  degrees,
  rgb,
} from 'pdf-lib';
import type {
  AnnotationItem,
  CompressProfile,
  CompressResult,
  FormFieldInfo,
  PagePlanItem,
  PdfMetadata,
} from '../types';

function hexToRgbTuple(hex: string): [number, number, number] {
  const normalized = hex.replace('#', '').trim();
  if (normalized.length === 3) {
    const r = parseInt(normalized[0] + normalized[0], 16) / 255;
    const g = parseInt(normalized[1] + normalized[1], 16) / 255;
    const b = parseInt(normalized[2] + normalized[2], 16) / 255;
    if ([r, g, b].every((n) => Number.isFinite(n))) return [r, g, b];
  }
  if (normalized.length === 6) {
    const r = parseInt(normalized.slice(0, 2), 16) / 255;
    const g = parseInt(normalized.slice(2, 4), 16) / 255;
    const b = parseInt(normalized.slice(4, 6), 16) / 255;
    if ([r, g, b].every((n) => Number.isFinite(n))) return [r, g, b];
  }
  return [0.85, 0.36, 0.22];
}

const TURKISH_FALLBACK: Record<string, string> = {
  ğ: 'g',
  Ğ: 'G',
  ş: 's',
  Ş: 'S',
  ı: 'i',
  İ: 'I',
};

function sanitizeForWinAnsi(input: string): string {
  return input
    .replace(/[ğĞşŞıİ]/g, (ch) => TURKISH_FALLBACK[ch] ?? ch)
    .replace(/[^\x20-\x7E\xA0-\xFF\n]/g, '');
}

function normalizeRotation(deg: number): number {
  const mod = ((deg % 360) + 360) % 360;
  return mod === 90 || mod === 180 || mod === 270 ? mod : 0;
}

/**
 * Parse a 1-based page range string such as "1-3, 5, 7-9".
 * Preserves order while deduplicating repeated pages. Throws on invalid input or out-of-bounds pages.
 */
export function parsePageRange(spec: string, maxPages: number): number[] {
  if (!Number.isInteger(maxPages) || maxPages < 1) {
    throw new Error('Document has no pages.');
  }
  const trimmed = spec.trim();
  if (!trimmed) {
    throw new Error('Page range cannot be empty.');
  }

  const seen = new Set<number>();
  const result: number[] = [];
  const parts = trimmed.split(',');

  for (const rawPart of parts) {
    const part = rawPart.trim();
    if (!part) {
      throw new Error(`Invalid page range syntax near "${spec}".`);
    }

    if (part.includes('-')) {
      const bounds = part.split('-').map((s) => s.trim());
      if (bounds.length !== 2 || !/^\d+$/.test(bounds[0]) || !/^\d+$/.test(bounds[1])) {
        throw new Error(`Invalid range segment "${part}".`);
      }
      const start = Number(bounds[0]);
      const end = Number(bounds[1]);
      if (start < 1 || end < 1 || start > maxPages || end > maxPages || start > end) {
        throw new Error(`Range "${part}" is out of bounds (1-${maxPages}).`);
      }
      for (let p = start; p <= end; p++) {
        if (!seen.has(p)) {
          seen.add(p);
          result.push(p);
        }
      }
    } else {
      if (!/^\d+$/.test(part)) {
        throw new Error(`Invalid page number "${part}".`);
      }
      const page = Number(part);
      if (page < 1 || page > maxPages) {
        throw new Error(`Page ${page} is out of bounds (1-${maxPages}).`);
      }
      if (!seen.has(page)) {
        seen.add(page);
        result.push(page);
      }
    }
  }

  if (result.length === 0) {
    throw new Error('No pages selected.');
  }
  return result;
}

export async function mergePdfBytes(files: Uint8Array[]): Promise<Uint8Array> {
  if (files.length === 0) {
    throw new Error('Provide at least one PDF file to merge.');
  }
  const merged = await PDFDocument.create();
  for (const bytes of files) {
    const source = await PDFDocument.load(bytes);
    const indices = source.getPageIndices();
    const copied = await merged.copyPages(source, indices);
    for (const page of copied) {
      merged.addPage(page);
    }
  }
  return merged.save();
}

export async function extractPdfPages(
  bytes: Uint8Array,
  pages1Based: number[],
): Promise<Uint8Array> {
  if (pages1Based.length === 0) {
    throw new Error('Select at least one page to extract.');
  }
  const source = await PDFDocument.load(bytes);
  const maxPages = source.getPageCount();
  const indices: number[] = [];
  for (const p of pages1Based) {
    if (!Number.isInteger(p) || p < 1 || p > maxPages) {
      throw new Error(`Page ${p} is out of bounds (1-${maxPages}).`);
    }
    indices.push(p - 1);
  }
  const out = await PDFDocument.create();
  const copied = await out.copyPages(source, indices);
  for (const page of copied) {
    out.addPage(page);
  }
  return out.save();
}

/**
 * Reorder, rotate (clockwise 90/180/270), and delete omitted pages according to plan.
 */
export async function transformPdfPages(
  bytes: Uint8Array,
  plan: PagePlanItem[],
): Promise<Uint8Array> {
  if (plan.length === 0) {
    throw new Error('Resulting document must contain at least one page.');
  }
  const source = await PDFDocument.load(bytes);
  const maxPages = source.getPageCount();
  const out = await PDFDocument.create();

  for (const item of plan) {
    if (!Number.isInteger(item.sourcePage) || item.sourcePage < 1 || item.sourcePage > maxPages) {
      throw new Error(`Source page ${item.sourcePage} is out of bounds (1-${maxPages}).`);
    }
    const [copied] = await out.copyPages(source, [item.sourcePage - 1]);
    const currentRotation = copied.getRotation().angle;
    const extra = normalizeRotation(item.rotation);
    copied.setRotation(degrees(normalizeRotation(currentRotation + extra)));
    out.addPage(copied);
  }

  return out.save();
}

export async function savePdfWithAnnotations(
  bytes: Uint8Array,
  annotations: AnnotationItem[],
): Promise<Uint8Array> {
  const doc = await PDFDocument.load(bytes);
  if (annotations.length === 0) {
    return doc.save();
  }

  const font = await doc.embedFont(StandardFonts.Helvetica);
  const boldFont = await doc.embedFont(StandardFonts.HelveticaBold);
  const pages = doc.getPages();

  for (const item of annotations) {
    const pageIndex = item.page - 1;
    if (pageIndex < 0 || pageIndex >= pages.length) continue;

    const page = pages[pageIndex];
    const { width, height } = page.getSize();
    const [r, g, b] = hexToRgbTuple(item.color || '#D95D39');
    const color = rgb(r, g, b);

    if (item.type === 'highlight') {
      const rectW = Math.max(8, (item.width ?? 0.2) * width);
      const rectH = Math.max(8, (item.height ?? 0.03) * height);
      const rectX = item.x * width;
      const rectY = height - item.y * height - rectH;
      page.drawRectangle({
        x: rectX,
        y: rectY,
        width: rectW,
        height: rectH,
        color,
        opacity: 0.32,
        borderWidth: 0,
      });
    } else if (item.type === 'note') {
      const nx = item.x * width;
      const ny = height - item.y * height;
      page.drawRectangle({
        x: nx - 8,
        y: ny - 8,
        width: 16,
        height: 16,
        color: rgb(0.98, 0.89, 0.56),
        borderColor: rgb(0.76, 0.55, 0.12),
        borderWidth: 1,
      });
      page.drawText('N', {
        x: nx - 3.2,
        y: ny - 3.5,
        size: 9,
        font: boldFont,
        color: rgb(0.24, 0.18, 0.04),
      });
      const safeNote = sanitizeForWinAnsi(item.text ?? '').trim();
      if (safeNote) {
        const labelX = Math.min(nx + 12, Math.max(12, width - 160));
        const labelY = Math.max(14, ny - 4);
        const textWidth = Math.min(180, font.widthOfTextAtSize(safeNote, 9) + 12);
        page.drawRectangle({
          x: labelX - 4,
          y: labelY - 4,
          width: textWidth,
          height: 16,
          color: rgb(1, 0.98, 0.91),
          borderColor: rgb(0.84, 0.72, 0.38),
          borderWidth: 0.75,
        });
        page.drawText(safeNote.slice(0, 48), {
          x: labelX + 2,
          y: labelY,
          size: 9,
          font,
          color: rgb(0.16, 0.18, 0.22),
          maxWidth: 168,
        });
      }
    } else if (item.type === 'draw' && item.points && item.points.length >= 2) {
      for (let i = 1; i < item.points.length; i++) {
        const prev = item.points[i - 1];
        const curr = item.points[i];
        page.drawLine({
          start: { x: prev.x * width, y: height - prev.y * height },
          end: { x: curr.x * width, y: height - curr.y * height },
          thickness: 2,
          color,
          opacity: 0.9,
        });
      }
    } else if (item.type === 'text') {
      const safeText = sanitizeForWinAnsi(item.text ?? '').trim();
      if (safeText) {
        const tx = item.x * width;
        const ty = height - item.y * height - 11;
        const boxWidth = Math.min(width - tx - 12, Math.max(48, font.widthOfTextAtSize(safeText, 11) + 10));
        page.drawRectangle({
          x: tx - 3,
          y: ty - 3,
          width: Math.max(24, boxWidth),
          height: 17,
          color: rgb(1, 1, 1),
          opacity: 0.85,
          borderColor: color,
          borderWidth: 0.75,
        });
        page.drawText(safeText, {
          x: tx + 2,
          y: ty + 1,
          size: 11,
          font,
          color: rgb(0.12, 0.14, 0.18),
        });
      }
    } else if (item.type === 'signature' && item.imageDataUrl) {
      try {
        const base64 = item.imageDataUrl.includes(',')
          ? item.imageDataUrl.split(',')[1]
          : item.imageDataUrl;
        const bin = atob(base64);
        const pngBytes = new Uint8Array(bin.length);
        for (let i = 0; i < bin.length; i++) pngBytes[i] = bin.charCodeAt(i);
        const pngImg = await doc.embedPng(pngBytes);
        const sigW = Math.max(24, (item.width ?? 0.22) * width);
        const sigH = Math.max(16, (item.height ?? 0.08) * height);
        const sigX = item.x * width;
        const sigY = height - item.y * height - sigH;
        page.drawImage(pngImg, { x: sigX, y: sigY, width: sigW, height: sigH });
      } catch {
        // skip invalid signature image data
      }
    } else if (item.type === 'redact') {
      const rectW = Math.max(8, (item.width ?? 0.2) * width);
      const rectH = Math.max(8, (item.height ?? 0.03) * height);
      const rectX = item.x * width;
      const rectY = height - item.y * height - rectH;
      page.drawRectangle({
        x: rectX,
        y: rectY,
        width: rectW,
        height: rectH,
        color: rgb(0, 0, 0),
        opacity: 1,
        borderWidth: 0,
      });
    }
  }

  return doc.save();
}

export async function compressPdfBytes(
  bytes: Uint8Array,
  profile: CompressProfile,
): Promise<{ bytes: Uint8Array; result: CompressResult }> {
  const originalBytes = bytes.byteLength;
  const doc = await PDFDocument.load(bytes, { updateMetadata: false });
  if (profile === 'web') {
    doc.setTitle('');
    doc.setAuthor('');
    doc.setSubject('');
    doc.setKeywords([]);
    doc.setCreator('');
    doc.setProducer('');
    doc.catalog.delete(PDFName.of('Metadata'));
    for (const page of doc.getPages()) {
      page.node.delete(PDFName.of('Metadata'));
    }
    doc.context.trailerInfo.Info = undefined;
  }
  const out = await doc.save({ useObjectStreams: profile !== 'print' });
  const compressedBytes = out.byteLength;
  const savedPercent =
    originalBytes > 0 && compressedBytes < originalBytes
      ? Math.round(((originalBytes - compressedBytes) / originalBytes) * 1000) / 10
      : 0;
  return {
    bytes: out,
    result: { originalBytes, compressedBytes, savedPercent },
  };
}

export async function inspectFormFields(bytes: Uint8Array): Promise<FormFieldInfo[]> {
  const doc = await PDFDocument.load(bytes, { updateMetadata: false });
  let fields;
  try {
    fields = doc.getForm().getFields();
  } catch {
    return [];
  }
  const results: FormFieldInfo[] = [];
  for (const field of fields) {
    const name = field.getName();
    const readOnly = field.isReadOnly();
    if (field instanceof PDFTextField) {
      results.push({ name, type: 'text', value: field.getText() ?? '', readOnly });
    } else if (field instanceof PDFCheckBox) {
      results.push({ name, type: 'checkbox', value: field.isChecked(), readOnly });
    } else if (field instanceof PDFDropdown) {
      results.push({
        name,
        type: 'dropdown',
        value: field.getSelected()[0] ?? '',
        options: field.getOptions(),
        readOnly,
      });
    } else if (field instanceof PDFRadioGroup) {
      results.push({
        name,
        type: 'radio',
        value: field.getSelected() ?? '',
        options: field.getOptions(),
        readOnly,
      });
    }
  }
  return results;
}

export async function fillFormFields(
  bytes: Uint8Array,
  values: Record<string, string | boolean>,
  flatten = false,
): Promise<Uint8Array> {
  const doc = await PDFDocument.load(bytes, { updateMetadata: false });
  const form = doc.getForm();
  for (const [name, value] of Object.entries(values)) {
    try {
      const field = form.getField(name);
      if (field.isReadOnly()) continue;
      if (field instanceof PDFTextField && typeof value === 'string') {
        field.setText(sanitizeForWinAnsi(value));
      } else if (field instanceof PDFCheckBox && typeof value === 'boolean') {
        if (value) field.check();
        else field.uncheck();
      } else if (field instanceof PDFDropdown && typeof value === 'string' && value) {
        field.select(value);
      } else if (field instanceof PDFRadioGroup && typeof value === 'string' && value) {
        field.select(value);
      }
    } catch {
      // skip missing/unsupported fields
    }
  }
  if (flatten) {
    form.flatten();
  }
  return doc.save();
}

export async function embedOcrTextLayer(
  bytes: Uint8Array,
  pageNum: number,
  recognizedText: string,
): Promise<Uint8Array> {
  const doc = await PDFDocument.load(bytes, { updateMetadata: false });
  const idx = pageNum - 1;
  const pages = doc.getPages();
  if (idx < 0 || idx >= pages.length) {
    throw new Error(`Page ${pageNum} is out of bounds.`);
  }
  const page = pages[idx];
  const { width, height } = page.getSize();
  const font = await doc.embedFont(StandardFonts.Helvetica);
  const lines = sanitizeForWinAnsi(recognizedText)
    .split(/\r?\n/)
    .map((l) => l.trim())
    .filter(Boolean);
  const maxLines = Math.min(lines.length, 120);
  let y = height - 24;
  for (let i = 0; i < maxLines && y > 16; i++) {
    page.drawText(lines[i].slice(0, 120), {
      x: 18,
      y,
      size: 9,
      font,
      color: rgb(0, 0, 0),
      opacity: 0,
      maxWidth: Math.max(40, width - 36),
    });
    y -= 11;
  }
  return doc.save();
}

/**
 * Replaces ONLY pages containing 'redact' annotations with high-DPI flattened PNGs
 * where black boxes are irreversibly rasterized over the pixels. Unredacted pages remain lossless.
 */
export async function applyPermanentRedaction(
  sourceBytes: Uint8Array,
  redactions: AnnotationItem[],
  renderPageWithRedactions: (pageNum: number, pageRects: AnnotationItem[]) => Promise<Uint8Array>,
): Promise<Uint8Array> {
  const byPage = new Map<number, AnnotationItem[]>();
  for (const item of redactions) {
    if (item.type !== 'redact') continue;
    const list = byPage.get(item.page) ?? [];
    list.push(item);
    byPage.set(item.page, list);
  }
  if (byPage.size === 0) return sourceBytes;

  const srcDoc = await PDFDocument.load(sourceBytes, { updateMetadata: false });
  const outDoc = await PDFDocument.create();
  const indices = srcDoc.getPageIndices();

  for (const idx of indices) {
    const pageNum = idx + 1;
    const rects = byPage.get(pageNum);
    if (!rects || rects.length === 0) {
      const [copied] = await outDoc.copyPages(srcDoc, [idx]);
      outDoc.addPage(copied);
    } else {
      const srcPage = srcDoc.getPage(idx);
      const { width, height } = srcPage.getSize();
      const pngBytes = await renderPageWithRedactions(pageNum, rects);
      const img = await outDoc.embedPng(pngBytes);
      const page = outDoc.addPage([width, height]);
      page.drawImage(img, { x: 0, y: 0, width, height });
    }
  }
  return outDoc.save();
}

export async function readPdfMetadata(bytes: Uint8Array): Promise<PdfMetadata> {
  const doc = await PDFDocument.load(bytes, { updateMetadata: false });
  const kw = doc.getKeywords();
  return {
    title: doc.getTitle() ?? '',
    author: doc.getAuthor() ?? '',
    subject: doc.getSubject() ?? '',
    keywords: Array.isArray(kw) ? kw.join(', ') : (kw ?? ''),
    creator: doc.getCreator() ?? '',
    producer: doc.getProducer() ?? '',
    pageCount: doc.getPageCount(),
  };
}

export async function stripPdfMetadata(bytes: Uint8Array): Promise<Uint8Array> {
  const doc = await PDFDocument.load(bytes, { updateMetadata: false });
  doc.setTitle('');
  doc.setAuthor('');
  doc.setSubject('');
  doc.setKeywords([]);
  doc.setCreator('');
  doc.setProducer('');
  doc.catalog.delete(PDFName.of('Metadata'));
  for (const page of doc.getPages()) {
    page.node.delete(PDFName.of('Metadata'));
  }
  doc.context.trailerInfo.Info = undefined;
  return doc.save();
}

/**
 * Generates a clean 4-page multi-section demo PDF for instant exploration, testing, and screenshots.
 */
export async function createSamplePdf(): Promise<Uint8Array> {
  const doc = await PDFDocument.create();
  doc.setTitle('PDFCake Field Guide');
  doc.setAuthor('PDFCake Contributors');
  doc.setSubject('Sample multi-page document for reading, annotation, and page tools');
  doc.setKeywords(['pdfcake', 'sample', 'desktop', 'offline']);
  doc.setCreator('PDFCake v0.2.0');
  doc.setProducer('pdf-lib (MIT)');

  const regular = await doc.embedFont(StandardFonts.Helvetica);
  const bold = await doc.embedFont(StandardFonts.HelveticaBold);

  const ink = rgb(0.12, 0.14, 0.18);
  const muted = rgb(0.37, 0.39, 0.44);
  const paper = rgb(0.98, 0.97, 0.95);
  const line = rgb(0.91, 0.88, 0.84);
  const accent = rgb(0.85, 0.36, 0.22);

  const sections: Array<{
    number: string;
    heading: string;
    summary: string;
    bullets: string[];
    calloutTitle: string;
    calloutBody: string;
  }> = [
    {
      number: '01',
      heading: 'Quiet clarity for desktop PDFs',
      summary:
        'PDFCake is a local-first studio built to keep documents front and center. There are no account banners, cloud uploads, or cluttered tool ribbons competing for your attention.',
      bullets: [
        'Warm Paper Light and Charcoal Dark themes designed for long reading sessions.',
        'Virtualized page rendering keeps memory strictly bounded on large documents.',
        'Single 44px top bar keeps navigation, zoom, filters, and save actions reachable.',
        'Toggle the sidebar with Ctrl+B to focus entirely on the page canvas.',
      ],
      calloutTitle: 'Try searching this document',
      calloutBody:
        'Press Ctrl+F and search for "metadata", "sepia", or "reorder" to jump between matching pages across this 4-page guide.',
    },
    {
      number: '02',
      heading: 'Organize, merge, and extract pages',
      summary:
        'Everyday page chores should take seconds without leaving your reading view. Use the thumbnail strip or the Page Tools dialog to restructure documents safely.',
      bullets: [
        'Drag page thumbnails in the left sidebar to reorder pages immediately.',
        'Rotate any page 90 degrees clockwise or remove unwanted blank sheets.',
        'Merge two or more PDF files in a custom order into a single clean output.',
        'Extract specific ranges such as "1-3, 5, 7-9" into a standalone file or tab.',
      ],
      calloutTitle: 'Raster image export',
      calloutBody:
        'Need a slide preview or handout? Export any individual page as a crisp PNG or JPEG at 1x, 1.5x, 2x, or 3x scale.',
    },
    {
      number: '03',
      heading: 'Reading comfort and annotations',
      summary:
        'Reduce glare during late-night reading using optical filters that preserve crisp vector typography, and mark up pages with lightweight annotations saved back into the PDF.',
      bullets: [
        'Press Shift+I to cycle between Original, Warm Sepia, and Soft Invert filters.',
        'Highlight passages by dragging a soft translucent band across any region.',
        'Place sticky notes, freehand ink strokes, or clean text labels right on the page.',
        'Undo the latest annotation or clear a page before saving your finished copy.',
      ],
      calloutTitle: 'Keyboard-first navigation',
      calloutBody:
        'Open the command palette with Ctrl+K. Type ":3" and press Enter to jump straight to page 3, or type "filter" to switch reading modes.',
    },
    {
      number: '04',
      heading: 'Privacy and document metadata',
      summary:
        'Every PDF carries hidden properties such as author name, creator software, subject, and keywords. Inspect and clear them before sharing files externally.',
      bullets: [
        'All file parsing, rendering, merging, and annotation writes happen locally.',
        'Inspect title, author, subject, keywords, creator, and producer in one dialog.',
        'Use "Strip metadata & save" to produce a clean copy without identifying fields.',
        'Zero telemetry, zero trackers, and zero remote font requests.',
      ],
      calloutTitle: 'Ready for your own documents',
      calloutBody:
        'Click Open in the top bar or drag and drop any PDF file directly onto the viewport to start working.',
    },
  ];

  const pageWidth = 595.28; // A4 width in pt
  const pageHeight = 841.89; // A4 height in pt
  const marginX = 56;

  sections.forEach((sec, idx) => {
    const page = doc.addPage([pageWidth, pageHeight]);

    // Subtle paper tint background
    page.drawRectangle({
      x: 0,
      y: 0,
      width: pageWidth,
      height: pageHeight,
      color: rgb(1, 1, 1),
    });

    // Top accent bar
    page.drawRectangle({
      x: 0,
      y: pageHeight - 6,
      width: pageWidth,
      height: 6,
      color: accent,
    });

    // Header meta
    page.drawText('PDFCAKE SAMPLE GUIDE', {
      x: marginX,
      y: pageHeight - 48,
      size: 9,
      font: bold,
      color: accent,
    });
    page.drawText(`SECTION ${sec.number}`, {
      x: pageWidth - marginX - 58,
      y: pageHeight - 48,
      size: 9,
      font: regular,
      color: muted,
    });

    // Hairline rule
    page.drawLine({
      start: { x: marginX, y: pageHeight - 60 },
      end: { x: pageWidth - marginX, y: pageHeight - 60 },
      thickness: 0.75,
      color: line,
    });

    // Heading
    page.drawText(sec.heading, {
      x: marginX,
      y: pageHeight - 122,
      size: 24,
      font: bold,
      color: ink,
    });

    // Summary paragraph
    page.drawText(sec.summary, {
      x: marginX,
      y: pageHeight - 166,
      size: 12,
      font: regular,
      color: muted,
      maxWidth: pageWidth - marginX * 2,
      lineHeight: 19,
    });

    // Section subheading
    page.drawText('Key capabilities', {
      x: marginX,
      y: pageHeight - 252,
      size: 12,
      font: bold,
      color: ink,
    });

    // Bullets
    let y = pageHeight - 282;
    for (const bullet of sec.bullets) {
      page.drawRectangle({
        x: marginX,
        y: y + 2,
        width: 5,
        height: 5,
        color: accent,
      });
      page.drawText(bullet, {
        x: marginX + 16,
        y,
        size: 11,
        font: regular,
        color: ink,
        maxWidth: pageWidth - marginX * 2 - 16,
        lineHeight: 17,
      });
      y -= 42;
    }

    // Callout box
    const boxTop = 278;
    const boxHeight = 112;
    page.drawRectangle({
      x: marginX,
      y: boxTop - boxHeight,
      width: pageWidth - marginX * 2,
      height: boxHeight,
      color: paper,
      borderColor: line,
      borderWidth: 1,
    });
    page.drawRectangle({
      x: marginX,
      y: boxTop - boxHeight,
      width: 4,
      height: boxHeight,
      color: accent,
    });
    page.drawText(sec.calloutTitle, {
      x: marginX + 22,
      y: boxTop - 32,
      size: 12,
      font: bold,
      color: ink,
    });
    page.drawText(sec.calloutBody, {
      x: marginX + 22,
      y: boxTop - 56,
      size: 11,
      font: regular,
      color: muted,
      maxWidth: pageWidth - marginX * 2 - 44,
      lineHeight: 17,
    });

    // Footer rule & page number
    page.drawLine({
      start: { x: marginX, y: 64 },
      end: { x: pageWidth - marginX, y: 64 },
      thickness: 0.75,
      color: line,
    });
    page.drawText('PDFCake v0.2.0  |  Local-first PDF studio', {
      x: marginX,
      y: 44,
      size: 9,
      font: regular,
      color: muted,
    });
    page.drawText(`Page ${idx + 1} of ${sections.length}`, {
      x: pageWidth - marginX - 54,
      y: 44,
      size: 9,
      font: regular,
      color: muted,
    });
  });

  return doc.save();
}
