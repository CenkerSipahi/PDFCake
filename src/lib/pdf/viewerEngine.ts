import * as pdfjsLib from 'pdfjs-dist';
import pdfWorkerUrl from 'pdfjs-dist/build/pdf.worker.min.mjs?url';
import type { PDFDocumentProxy, RenderTask } from 'pdfjs-dist';
import type { OutlineItem, SearchMatch } from '../types';

pdfjsLib.GlobalWorkerOptions.workerSrc = pdfWorkerUrl;

export type LoadedPdfDocument = PDFDocumentProxy;

/**
 * Loads a PDF document from raw bytes. Passes a cloned Uint8Array so pdf.js worker
 * transfers never detach the caller's original byte buffer.
 */
export async function loadPdfDocument(
  bytes: Uint8Array,
  password?: string,
): Promise<LoadedPdfDocument> {
  const loadingTask = pdfjsLib.getDocument({
    data: bytes.slice(),
    password,
    useSystemFonts: true,
    isEvalSupported: false,
  });
  return loadingTask.promise;
}

export interface RenderedPageResult {
  width: number;
  height: number;
  byteEstimate: number;
}

export const MAX_CANVAS_DIM = 4096;
export const MAX_CANVAS_PIXELS = 16_000_000;
export const MAX_VIEWPORT_DPR = 2.5;

/**
 * Computes a GPU-safe render scale so high zoom never exceeds WebView2/Chromium
 * max canvas texture dimensions while enforcing at least 2x supersampling for sharp text.
 */
export function computeSafeRenderScale(
  pageWidth: number,
  pageHeight: number,
  scale: number,
  dpr = 1,
  maxDim = MAX_CANVAS_DIM,
  maxPixels = MAX_CANVAS_PIXELS,
): number {
  const safeDpr = Math.min(Math.max(dpr, 2.0), MAX_VIEWPORT_DPR);
  let targetScale = Math.max(0.05, scale) * safeDpr;
  const w = Math.max(1, pageWidth);
  const h = Math.max(1, pageHeight);

  const longest = Math.max(w * targetScale, h * targetScale);
  if (longest > maxDim) {
    targetScale *= maxDim / longest;
  }

  const pixels = w * targetScale * (h * targetScale);
  if (pixels > maxPixels) {
    targetScale *= Math.sqrt(maxPixels / pixels);
  }

  return Math.max(0.05, targetScale);
}

export async function renderPageToCanvas(
  doc: LoadedPdfDocument,
  pageNum: number,
  canvas: HTMLCanvasElement,
  scale: number,
  extraRotation = 0,
  onTask?: (task: RenderTask) => void,
): Promise<RenderedPageResult> {
  const page = await doc.getPage(pageNum);
  const deviceRatio = typeof window !== 'undefined' ? Math.min(window.devicePixelRatio || 1, MAX_VIEWPORT_DPR) : 1;
  const baseRotation = (page.rotate + extraRotation) % 360;
  const baseViewport = page.getViewport({ scale: 1, rotation: baseRotation });
  const cssViewport = page.getViewport({ scale, rotation: baseRotation });
  const safeScale = computeSafeRenderScale(
    baseViewport.width,
    baseViewport.height,
    scale,
    deviceRatio,
  );
  const renderViewport = page.getViewport({ scale: safeScale, rotation: baseRotation });
  const targetW = Math.max(1, Math.min(MAX_CANVAS_DIM, Math.floor(renderViewport.width)));
  const targetH = Math.max(1, Math.min(MAX_CANVAS_DIM, Math.floor(renderViewport.height)));

  // Double-buffer: render onto an offscreen canvas first so visible canvas NEVER flickers white/black during scroll or zoom
  const offscreen = document.createElement('canvas');
  offscreen.width = targetW;
  offscreen.height = targetH;
  const offCtx = offscreen.getContext('2d', { alpha: true });
  if (!offCtx) {
    throw new Error('Could not acquire offscreen 2D canvas context.');
  }
  offCtx.setTransform(1, 0, 0, 1, 0, 0);
  offCtx.fillStyle = '#FFFFFF';
  offCtx.fillRect(0, 0, targetW, targetH);

  const task = page.render({
    canvasContext: offCtx,
    viewport: renderViewport,
  });
  if (onTask) onTask(task);
  await task.promise;

  // Atomic single-frame blit onto visible canvas
  canvas.width = targetW;
  canvas.height = targetH;
  const ctx = canvas.getContext('2d', { alpha: true });
  if (!ctx) {
    offscreen.width = 0;
    offscreen.height = 0;
    throw new Error('Could not acquire 2D canvas context.');
  }
  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.drawImage(offscreen, 0, 0);
  offscreen.width = 0;
  offscreen.height = 0;

  return {
    width: Math.floor(cssViewport.width),
    height: Math.floor(cssViewport.height),
    byteEstimate: targetW * targetH * 4,
  };
}

/**
 * Generates a lightweight JPEG data URL thumbnail of page 1 for Home screen Recent Files cards.
 */
export async function renderFirstPageThumbnailDataUrl(doc: LoadedPdfDocument): Promise<string | undefined> {
  try {
    const page = await doc.getPage(1);
    const vp = page.getViewport({ scale: 0.28 });
    const canvas = document.createElement('canvas');
    canvas.width = Math.max(1, Math.floor(vp.width));
    canvas.height = Math.max(1, Math.floor(vp.height));
    const ctx = canvas.getContext('2d', { alpha: false });
    if (!ctx) return undefined;
    ctx.fillStyle = '#FFFFFF';
    ctx.fillRect(0, 0, canvas.width, canvas.height);
    await page.render({ canvasContext: ctx, viewport: vp }).promise;
    const url = canvas.toDataURL('image/jpeg', 0.72);
    canvas.width = 0;
    canvas.height = 0;
    return url;
  } catch {
    return undefined;
  }
}

/**
 * Renders PDF.js selectable text layer spans aligned to exact page CSS viewport.
 */
export async function renderPageTextLayer(
  doc: LoadedPdfDocument,
  pageNum: number,
  container: HTMLDivElement,
  scale: number,
  extraRotation = 0,
): Promise<void> {
  const page = await doc.getPage(pageNum);
  const baseRotation = (page.rotate + extraRotation) % 360;
  const cssViewport = page.getViewport({ scale, rotation: baseRotation });
  const textContent = await page.getTextContent();

  container.innerHTML = '';
  container.style.setProperty('--scale-factor', String(scale));
  container.style.width = `${Math.floor(cssViewport.width)}px`;
  container.style.height = `${Math.floor(cssViewport.height)}px`;

  const layer = new pdfjsLib.TextLayer({
    textContentSource: textContent,
    container,
    viewport: cssViewport,
  });
  await layer.render();
}

export async function getPageDimensions(
  doc: LoadedPdfDocument,
  pageNum: number,
  extraRotation = 0,
): Promise<{ width: number; height: number }> {
  const page = await doc.getPage(pageNum);
  const viewport = page.getViewport({ scale: 1, rotation: (page.rotate + extraRotation) % 360 });
  return {
    width: viewport.width,
    height: viewport.height,
  };
}

async function resolveOutlineNode(
  doc: LoadedPdfDocument,
  rawNode: {
    title: string;
    dest: string | unknown[] | null;
    items?: Array<{ title: string; dest: string | unknown[] | null; items?: unknown[] }>;
  },
): Promise<OutlineItem> {
  let page: number | null = null;
  try {
    let dest = rawNode.dest;
    if (typeof dest === 'string') {
      dest = await doc.getDestination(dest);
    }
    if (Array.isArray(dest) && dest[0]) {
      const ref = dest[0] as Parameters<PDFDocumentProxy['getPageIndex']>[0];
      const idx = await doc.getPageIndex(ref);
      page = idx + 1;
    }
  } catch {
    page = null;
  }

  const children: OutlineItem[] = [];
  if (Array.isArray(rawNode.items)) {
    for (const child of rawNode.items) {
      children.push(
        await resolveOutlineNode(
          doc,
          child as {
            title: string;
            dest: string | unknown[] | null;
            items?: Array<{ title: string; dest: string | unknown[] | null; items?: unknown[] }>;
          },
        ),
      );
    }
  }

  return {
    title: rawNode.title || 'Untitled',
    page,
    items: children,
  };
}

export async function extractOutline(doc: LoadedPdfDocument): Promise<OutlineItem[]> {
  try {
    const rawOutline = await doc.getOutline();
    if (!rawOutline || rawOutline.length === 0) return [];
    const resolved: OutlineItem[] = [];
    for (const node of rawOutline) {
      resolved.push(await resolveOutlineNode(doc, node));
    }
    return resolved;
  } catch {
    return [];
  }
}

/**
 * Normalizes text for case-insensitive and Turkish-aware substring matching
 * (handles İ/I/ı/i and combining accents cleanly).
 */
export function normalizeSearchText(raw: string): string {
  return raw
    .toLocaleLowerCase('tr')
    .normalize('NFKD')
    .replace(/[\u0300-\u036f]/g, '')
    .replace(/ı/g, 'i');
}

export async function searchPdfText(
  doc: LoadedPdfDocument,
  query: string,
): Promise<SearchMatch[]> {
  const needle = normalizeSearchText(query.trim());
  if (!needle) return [];

  const matches: SearchMatch[] = [];
  for (let p = 1; p <= doc.numPages; p++) {
    const page = await doc.getPage(p);
    const content = await page.getTextContent();
    const text = content.items
      .map((item) => ('str' in item ? item.str : ''))
      .join(' ')
      .replace(/\s+/g, ' ');
    const lower = normalizeSearchText(text);

    let pos = 0;
    let indexInPage = 0;
    while ((pos = lower.indexOf(needle, pos)) !== -1) {
      const start = Math.max(0, pos - 24);
      const end = Math.min(text.length, pos + needle.length + 24);
      matches.push({
        page: p,
        indexInPage,
        snippet: text.slice(start, end).trim(),
      });
      pos += needle.length;
      indexInPage += 1;
      if (matches.length >= 200) return matches;
    }
  }
  return matches;
}

/**
 * Highlights all case-insensitive / Turkish-aware matches inside a rendered PDF.js text layer.
 * Marks the active match index with `pdfcake-search-mark-active` and scrolls it into view.
 */
export function highlightSearchInTextLayer(
  container: HTMLDivElement,
  query: string,
  activeIndexInPage = -1,
): void {
  // Unwrap previous marks first
  const existing = container.querySelectorAll('mark.pdfcake-search-mark');
  for (const mark of existing) {
    const parent = mark.parentNode;
    if (!parent) continue;
    parent.replaceChild(document.createTextNode(mark.textContent ?? ''), mark);
    parent.normalize();
  }

  const needle = normalizeSearchText(query.trim());
  if (!needle) return;

  let matchCounter = 0;
  let activeMark: HTMLElement | null = null;
  const spans = container.querySelectorAll('span');

  for (const span of spans) {
    const raw = span.textContent ?? '';
    if (!raw) continue;
    const norm = normalizeSearchText(raw);
    if (!norm.includes(needle)) continue;

    // Build mapping from normalized index back to original string index (1-to-1 for most chars)
    const frag = document.createDocumentFragment();
    let cursor = 0;
    while (cursor < raw.length) {
      const idx = norm.indexOf(needle, cursor);
      if (idx === -1) {
        frag.appendChild(document.createTextNode(raw.slice(cursor)));
        break;
      }
      if (idx > cursor) {
        frag.appendChild(document.createTextNode(raw.slice(cursor, idx)));
      }
      const end = Math.min(raw.length, idx + needle.length);
      const mark = document.createElement('mark');
      mark.className = 'pdfcake-search-mark';
      if (matchCounter === activeIndexInPage) {
        mark.classList.add('pdfcake-search-mark-active');
        activeMark = mark;
      }
      mark.textContent = raw.slice(idx, end);
      frag.appendChild(mark);
      matchCounter += 1;
      cursor = end;
    }
    span.textContent = '';
    span.appendChild(frag);
  }

  if (activeMark) {
    const scrollContainer = activeMark.closest('[data-pdf-scroll]') as HTMLElement | null;
    if (scrollContainer) {
      const cr = scrollContainer.getBoundingClientRect();
      const mr = activeMark.getBoundingClientRect();
      const targetTop = Math.max(
        0,
        scrollContainer.scrollTop + (mr.top - cr.top) - cr.height / 2 + mr.height / 2,
      );
      scrollContainer.scrollTo({ top: targetTop, behavior: 'smooth' });
    }
  }
}

const MAX_EXPORT_DIMENSION = 4096;

export async function exportPageToImageBlob(
  doc: LoadedPdfDocument,
  pageNum: number,
  format: 'png' | 'jpeg',
  scale = 2,
  extraRotation = 0,
): Promise<Blob> {
  const page = await doc.getPage(pageNum);
  const rotation = (page.rotate + extraRotation) % 360;
  let viewport = page.getViewport({ scale, rotation });

  const maxSide = Math.max(viewport.width, viewport.height);
  if (maxSide > MAX_EXPORT_DIMENSION) {
    const clampFactor = MAX_EXPORT_DIMENSION / maxSide;
    viewport = page.getViewport({ scale: scale * clampFactor, rotation });
  }

  const canvas = document.createElement('canvas');
  canvas.width = Math.min(MAX_EXPORT_DIMENSION, Math.max(1, Math.floor(viewport.width)));
  canvas.height = Math.min(MAX_EXPORT_DIMENSION, Math.max(1, Math.floor(viewport.height)));

  const ctx = canvas.getContext('2d', { alpha: false });
  if (!ctx) {
    throw new Error('Could not acquire 2D canvas context for export.');
  }

  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.fillStyle = '#FFFFFF';
  ctx.fillRect(0, 0, canvas.width, canvas.height);

  await page.render({ canvasContext: ctx, viewport }).promise;

  const mime = format === 'jpeg' ? 'image/jpeg' : 'image/png';
  const quality = format === 'jpeg' ? 0.92 : undefined;

  const blob = await new Promise<Blob>((resolve, reject) => {
    canvas.toBlob(
      (result) => {
        if (result) resolve(result);
        else reject(new Error('Canvas image export failed.'));
      },
      mime,
      quality,
    );
  });

  // Immediately release canvas buffer
  canvas.width = 0;
  canvas.height = 0;
  return blob;
}

export async function renderPageToPngBytes(
  doc: LoadedPdfDocument,
  pageNum: number,
  scale = 2,
  extraRotation = 0,
): Promise<Uint8Array> {
  const blob = await exportPageToImageBlob(doc, pageNum, 'png', scale, extraRotation);
  return new Uint8Array(await blob.arrayBuffer());
}

/**
 * Renders a PDF page onto a high-DPI offscreen canvas and irreversibly paints solid black
 * boxes over every redaction rectangle before returning raw PNG bytes.
 */
export async function renderPageWithRedactionsPngBytes(
  doc: LoadedPdfDocument,
  pageNum: number,
  redactions: Array<{ x: number; y: number; width?: number; height?: number }>,
  scale = 2,
  extraRotation = 0,
): Promise<Uint8Array> {
  const page = await doc.getPage(pageNum);
  const rotation = (page.rotate + extraRotation) % 360;
  let viewport = page.getViewport({ scale, rotation });
  const maxSide = Math.max(viewport.width, viewport.height);
  if (maxSide > MAX_EXPORT_DIMENSION) {
    viewport = page.getViewport({ scale: scale * (MAX_EXPORT_DIMENSION / maxSide), rotation });
  }

  const canvas = document.createElement('canvas');
  canvas.width = Math.min(MAX_EXPORT_DIMENSION, Math.max(1, Math.floor(viewport.width)));
  canvas.height = Math.min(MAX_EXPORT_DIMENSION, Math.max(1, Math.floor(viewport.height)));
  const ctx = canvas.getContext('2d', { alpha: false });
  if (!ctx) throw new Error('Could not acquire 2D canvas context for redaction.');

  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.fillStyle = '#FFFFFF';
  ctx.fillRect(0, 0, canvas.width, canvas.height);
  await page.render({ canvasContext: ctx, viewport }).promise;

  // Permanently paint opaque black rectangles directly onto the rasterized pixels
  ctx.fillStyle = '#000000';
  for (const r of redactions) {
    const rx = Math.floor(r.x * canvas.width);
    const ry = Math.floor(r.y * canvas.height);
    const rw = Math.max(6, Math.ceil((r.width ?? 0.2) * canvas.width));
    const rh = Math.max(6, Math.ceil((r.height ?? 0.03) * canvas.height));
    ctx.fillRect(rx, ry, rw, rh);
  }

  const blob = await new Promise<Blob>((resolve, reject) => {
    canvas.toBlob((b) => (b ? resolve(b) : reject(new Error('Redaction PNG export failed.'))), 'image/png');
  });
  canvas.width = 0;
  canvas.height = 0;
  return new Uint8Array(await blob.arrayBuffer());
}

/**
 * Extracts text content line-by-line for every page (used by PDF Compare and PDF -> TXT/MD export).
 */
export async function extractAllPagesText(doc: LoadedPdfDocument): Promise<string[]> {
  const pagesText: string[] = [];
  for (let p = 1; p <= doc.numPages; p++) {
    const page = await doc.getPage(p);
    const content = await page.getTextContent();
    const lines: string[] = [];
    let current = '';
    let lastY: number | null = null;
    for (const item of content.items) {
      if (!('str' in item)) continue;
      const y = Array.isArray(item.transform) ? Math.round(item.transform[5]) : null;
      if (lastY !== null && y !== null && Math.abs(y - lastY) > 4) {
        if (current.trim()) lines.push(current.trim());
        current = item.str;
      } else {
        current += (current && item.str ? ' ' : '') + item.str;
      }
      lastY = y;
    }
    if (current.trim()) lines.push(current.trim());
    pagesText.push(lines.join('\n'));
  }
  return pagesText;
}

/**
 * Renders every PDF page into a dedicated #pdfcake-print-root container outside #app,
 * invokes window.print(), and cleans up blob URLs afterwards so ONLY PDF pages print.
 */
export async function printPdfDocument(
  doc: LoadedPdfDocument,
  rotations: Record<number, number> = {},
): Promise<void> {
  const existing = document.getElementById('pdfcake-print-root');
  if (existing) existing.remove();

  const root = document.createElement('div');
  root.id = 'pdfcake-print-root';
  const urls: string[] = [];

  for (let p = 1; p <= doc.numPages; p++) {
    const blob = await exportPageToImageBlob(doc, p, 'png', 2, rotations[p] ?? 0);
    const url = URL.createObjectURL(blob);
    urls.push(url);

    const wrap = document.createElement('div');
    wrap.className = 'pdfcake-print-page';
    const img = document.createElement('img');
    img.src = url;
    img.alt = `Page ${p}`;
    wrap.appendChild(img);
    root.appendChild(wrap);
  }

  document.body.appendChild(root);

  const imgs = Array.from(root.querySelectorAll('img'));
  await Promise.all(
    imgs.map((img) =>
      img.complete
        ? Promise.resolve()
        : new Promise<void>((resolve) => {
            img.addEventListener('load', () => resolve(), { once: true });
            img.addEventListener('error', () => resolve(), { once: true });
          }),
    ),
  );

  const cleanup = () => {
    root.remove();
    for (const u of urls) URL.revokeObjectURL(u);
  };

  window.addEventListener('afterprint', cleanup, { once: true });
  setTimeout(cleanup, 120_000);
  window.print();
}
