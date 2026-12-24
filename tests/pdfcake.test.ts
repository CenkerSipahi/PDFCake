import { describe, expect, it, vi } from 'vitest';
import { PDFDocument } from 'pdf-lib';
import { ByteBudgetLruCache } from '../src/lib/pdf/lruCache';
import {
  addHeaderFooterToPdf,
  addPageNumbersToPdf,
  addStyledTextToPdf,
  addWatermarkToPdf,
  compressPdfBytes,
  computeLineDiff,
  createSamplePdf,
  cropPdfPages,
  extractPdfPages,
  fillFormFields,
  imagesToPdf,
  insertImageIntoPdf,
  inspectFormFields,
  markdownToPdf,
  mergePdfBytes,
  nupPdfPages,
  parsePageRange,
  readPdfMetadata,
  savePdfWithAnnotations,
  stripPdfMetadata,
  transformPdfPages,
} from '../src/lib/pdf/webOps';
import {
  generateSelfSignedP12,
  signPdfWithP12,
  verifyPdfSignatures,
} from '../src/lib/pdf/pkcs7Sign';
import { en } from '../src/lib/locales/en';
import { tr } from '../src/lib/locales/tr';
import {
  computeSafeRenderScale,
  MAX_CANVAS_DIM,
  MAX_CANVAS_PIXELS,
  normalizeSearchText,
} from '../src/lib/pdf/viewerEngine';
import type { AnnotationItem } from '../src/lib/types';

describe('ByteBudgetLruCache', () => {
  it('evicts least-recently-used entries when byte budget is exceeded and invokes callback', () => {
    const evicted: Array<{ key: string; bytes: number }> = [];
    const cache = new ByteBudgetLruCache<string>(100, (key, _val, bytes) => {
      evicted.push({ key, bytes });
    });

    cache.set('a', 'page-a', 40);
    cache.set('b', 'page-b', 40);
    // Access 'a' so 'b' becomes least-recently-used
    expect(cache.get('a')).toBe('page-a');

    cache.set('c', 'page-c', 40);

    expect(cache.has('a')).toBe(true);
    expect(cache.has('b')).toBe(false);
    expect(cache.has('c')).toBe(true);
    expect(cache.usedBytes).toBe(80);
    expect(evicted).toEqual([{ key: 'b', bytes: 40 }]);
  });

  it('invokes eviction callback for all entries on clear and rejects oversized entries', () => {
    const onEvict = vi.fn();
    const cache = new ByteBudgetLruCache<string>(50, onEvict);

    cache.set('p1', 'small', 25);
    cache.set('huge', 'oversized', 80);

    expect(cache.has('huge')).toBe(false);
    expect(onEvict).toHaveBeenCalledWith('huge', 'oversized', 80);

    cache.clear();
    expect(cache.size).toBe(0);
    expect(cache.usedBytes).toBe(0);
    expect(onEvict).toHaveBeenCalledWith('p1', 'small', 25);
  });

  it('throws on non-positive budget', () => {
    expect(() => new ByteBudgetLruCache<number>(0)).toThrow();
    expect(() => new ByteBudgetLruCache<number>(-10)).toThrow();
  });
});

describe('parsePageRange', () => {
  it('parses single pages, ranges, whitespace, and deduplicates preserving order', () => {
    expect(parsePageRange('1-3, 5, 7-9', 10)).toEqual([1, 2, 3, 5, 7, 8, 9]);
    expect(parsePageRange(' 2 , 1-3, 2 ', 5)).toEqual([2, 1, 3]);
    expect(parsePageRange('4', 4)).toEqual([4]);
  });

  it('rejects empty, malformed, reversed, or out-of-bounds ranges', () => {
    expect(() => parsePageRange('', 5)).toThrow();
    expect(() => parsePageRange('0', 5)).toThrow();
    expect(() => parsePageRange('6', 5)).toThrow();
    expect(() => parsePageRange('4-2', 5)).toThrow();
    expect(() => parsePageRange('1-9', 5)).toThrow();
    expect(() => parsePageRange('1,,3', 5)).toThrow();
    expect(() => parsePageRange('abc', 5)).toThrow();
    expect(() => parsePageRange('1-2-3', 5)).toThrow();
    expect(() => parsePageRange('1', 0)).toThrow();
  });
});

describe('webOps PDF pipeline', () => {
  it('runs full create -> merge -> extract -> transform -> annotate -> metadata -> strip flow', async () => {
    // 1. Create sample PDF (4 pages with metadata)
    const sample = await createSamplePdf();
    const initialMeta = await readPdfMetadata(sample);
    expect(initialMeta.pageCount).toBe(4);
    expect(initialMeta.title).toBe('PDFCake Field Guide');
    expect(initialMeta.author).toBe('PDFCake Contributors');

    // 2. Merge two copies -> 8 pages
    const merged = await mergePdfBytes([sample, sample]);
    const mergedDoc = await PDFDocument.load(merged);
    expect(mergedDoc.getPageCount()).toBe(8);

    // 3. Extract pages 1, 3, 5 -> 3 pages
    const extracted = await extractPdfPages(merged, [1, 3, 5]);
    const extractedDoc = await PDFDocument.load(extracted);
    expect(extractedDoc.getPageCount()).toBe(3);

    // 4. Transform: reorder [3, 1] (deleting page 2), rotate first page 90° and second 180°
    const transformed = await transformPdfPages(extracted, [
      { sourcePage: 3, rotation: 90 },
      { sourcePage: 1, rotation: 180 },
    ]);
    const transformedDoc = await PDFDocument.load(transformed);
    expect(transformedDoc.getPageCount()).toBe(2);
    expect(transformedDoc.getPage(0).getRotation().angle).toBe(90);
    expect(transformedDoc.getPage(1).getRotation().angle).toBe(180);

    // 5. Annotate with all 4 types (highlight, note, draw, text including Turkish chars)
    const annotations: AnnotationItem[] = [
      {
        id: 'h1',
        page: 1,
        type: 'highlight',
        color: '#F5C451',
        x: 0.1,
        y: 0.1,
        width: 0.4,
        height: 0.04,
        createdAt: 1,
      },
      {
        id: 'n1',
        page: 1,
        type: 'note',
        color: '#D99B26',
        x: 0.5,
        y: 0.3,
        text: 'Örnek not: güzel çalışma',
        createdAt: 2,
      },
      {
        id: 'd1',
        page: 2,
        type: 'draw',
        color: '#D95D39',
        x: 0.1,
        y: 0.2,
        points: [
          { x: 0.1, y: 0.2 },
          { x: 0.2, y: 0.25 },
          { x: 0.35, y: 0.22 },
        ],
        createdAt: 3,
      },
      {
        id: 't1',
        page: 2,
        type: 'text',
        color: '#D95D39',
        x: 0.15,
        y: 0.5,
        text: 'Şubat raporu',
        createdAt: 4,
      },
    ];
    const annotated = await savePdfWithAnnotations(transformed, annotations);
    const annotatedDoc = await PDFDocument.load(annotated);
    expect(annotatedDoc.getPageCount()).toBe(2);
    expect(annotated.byteLength).toBeGreaterThan(transformed.byteLength);

    // 6. Strip metadata from original sample (which has populated fields)
    const stripped = await stripPdfMetadata(sample);
    const cleanMeta = await readPdfMetadata(stripped);
    expect(cleanMeta.pageCount).toBe(4);
    expect(cleanMeta.title).toBe('');
    expect(cleanMeta.author).toBe('');
    expect(cleanMeta.subject).toBe('');
    expect(cleanMeta.keywords).toBe('');
    expect(cleanMeta.creator).toBe('');
    expect(cleanMeta.producer).toBe('');
  });

  it('compresses PDFs across web, balanced, and print profiles', async () => {
    const sample = await createSamplePdf();
    const web = await compressPdfBytes(sample, 'web');
    expect(web.result.originalBytes).toBe(sample.byteLength);
    expect(web.result.compressedBytes).toBeGreaterThan(0);
    const webMeta = await readPdfMetadata(web.bytes);
    expect(webMeta.title).toBe('');

    const bal = await compressPdfBytes(sample, 'balanced');
    expect(bal.result.compressedBytes).toBeGreaterThan(0);
    const balMeta = await readPdfMetadata(bal.bytes);
    expect(balMeta.title).toBe('PDFCake Field Guide');

    const print = await compressPdfBytes(sample, 'print');
    expect(print.result.compressedBytes).toBeGreaterThan(0);
  });

  it('inspects and fills AcroForm fields (text, checkbox, dropdown) and supports flatten', async () => {
    const doc = await PDFDocument.create();
    const page = doc.addPage([400, 400]);
    const form = doc.getForm();
    const nameField = form.createTextField('fullName');
    nameField.addToPage(page, { x: 20, y: 320, width: 200, height: 24 });
    const agreeBox = form.createCheckBox('agree');
    agreeBox.addToPage(page, { x: 20, y: 270, width: 16, height: 16 });
    const planDrop = form.createDropdown('plan');
    planDrop.addOptions(['Free', 'Pro']);
    planDrop.addToPage(page, { x: 20, y: 220, width: 160, height: 24 });
    const raw = await doc.save();

    const inspected = await inspectFormFields(raw);
    expect(inspected).toHaveLength(3);
    expect(inspected.map((f) => f.name).sort()).toEqual(['agree', 'fullName', 'plan']);

    const filled = await fillFormFields(
      raw,
      { fullName: 'Cenker Şipahi', agree: true, plan: 'Pro' },
      false,
    );
    const after = await inspectFormFields(filled);
    expect(after.find((f) => f.name === 'fullName')?.value).toBe('Cenker Sipahi');
    expect(after.find((f) => f.name === 'agree')?.value).toBe(true);
    expect(after.find((f) => f.name === 'plan')?.value).toBe('Pro');

    const flattened = await fillFormFields(filled, {}, true);
    const afterFlatten = await inspectFormFields(flattened);
    expect(afterFlatten).toHaveLength(0);
  });

  it('embeds signature PNG annotations onto PDF pages', async () => {
    const sample = await createSamplePdf();
    // Valid 1x1 transparent PNG data URL
    const tinyPng =
      'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==';
    const out = await savePdfWithAnnotations(sample, [
      {
        id: 'sig-1',
        page: 1,
        type: 'signature',
        color: '#1f242d',
        x: 0.6,
        y: 0.75,
        width: 0.22,
        height: 0.08,
        imageDataUrl: tinyPng,
        createdAt: 1,
      },
    ]);
    expect(out.byteLength).toBeGreaterThan(sample.byteLength);
  });

  it('applies watermark, header/footer, image insertion, and styled text', async () => {
    const sample = await createSamplePdf();
    const wm = await addWatermarkToPdf(sample, {
      text: 'CONFIDENTIAL',
      opacity: 0.2,
      angle: 45,
      pageRange: '1-2',
    });
    expect(wm.byteLength).toBeGreaterThan(sample.byteLength);

    const hf = await addHeaderFooterToPdf(wm, {
      headerLeft: 'PDFCake',
      footerRight: '{page} / {total}',
    });
    expect(hf.byteLength).toBeGreaterThan(wm.byteLength);

    const tinyPng = Uint8Array.from(
      atob('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg=='),
      (c) => c.charCodeAt(0),
    );
    const withImg = await insertImageIntoPdf(hf, {
      imageBytes: tinyPng,
      mimeType: 'image/png',
      pageNum: 1,
      xRatio: 0.1,
      yRatio: 0.1,
      widthRatio: 0.2,
    });
    expect(withImg.byteLength).toBeGreaterThan(hf.byteLength);

    const withText = await addStyledTextToPdf(withImg, {
      pageNum: 1,
      text: 'Reviewed OK',
      xRatio: 0.15,
      yRatio: 0.25,
      fontFamily: 'times',
      fontSize: 14,
      color: '#D95D39',
      withBox: true,
    });
    expect(withText.byteLength).toBeGreaterThan(withImg.byteLength);
  });

  it('converts images and markdown into valid PDFs and computes line diffs', async () => {
    const tinyPng = Uint8Array.from(
      atob('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg=='),
      (c) => c.charCodeAt(0),
    );
    const fromImgs = await imagesToPdf(
      [
        { bytes: tinyPng, mimeType: 'image/png' },
        { bytes: tinyPng, mimeType: 'image/png' },
      ],
      'a4',
      24,
    );
    expect((await PDFDocument.load(fromImgs)).getPageCount()).toBe(2);

    const fromMd = await markdownToPdf(
      '# Title\n\n## Section\n\nParagraph text here.\n\n- Item one\n- Item two\n\n```\nconst x = 1;\n```',
      'Notes',
    );
    expect((await PDFDocument.load(fromMd)).getPageCount()).toBe(1);

    const diff = computeLineDiff('alpha\nbeta\ngamma', 'alpha\nBETA\ngamma\ndelta');
    expect(diff.additions).toBe(2);
    expect(diff.deletions).toBe(1);
    expect(diff.lines.some((l) => l.type === 'same' && l.text === 'alpha')).toBe(true);
  });

  it('generates X.509 .p12, signs PDF (PKCS#7 detached), verifies valid digest, and detects tampering', async () => {
    const sample = await createSamplePdf();
    const { p12Bytes } = generateSelfSignedP12({
      commonName: 'Cenker Test',
      organization: 'PDFCake Lab',
      password: 'secret-pass',
    });
    expect(p12Bytes.byteLength).toBeGreaterThan(500);

    const signed = signPdfWithP12(sample, p12Bytes, 'secret-pass', 'Unit Test');
    const verified = verifyPdfSignatures(signed);
    expect(verified).toHaveLength(1);
    expect(verified[0].signer).toBe('Cenker Test');
    expect(verified[0].organization).toBe('PDFCake Lab');
    expect(verified[0].digestValid).toBe(true);

    // Tamper 1 byte inside the covered PDF content range and ensure verification catches it
    const tampered = signed.slice();
    tampered[40] = tampered[40] ^ 0xff;
    const verifiedTampered = verifyPdfSignatures(tampered);
    expect(verifiedTampered).toHaveLength(1);
    expect(verifiedTampered[0].digestValid).toBe(false);
  });
});

describe('i18n EN/TR key parity', () => {
  it('defines the exact same set of non-empty keys in en and tr', () => {
    const enKeys = Object.keys(en).sort();
    const trKeys = Object.keys(tr).sort();
    expect(trKeys).toEqual(enKeys);

    for (const key of enKeys as Array<keyof typeof en>) {
      expect(en[key].trim().length).toBeGreaterThan(0);
      expect(tr[key].trim().length).toBeGreaterThan(0);
    }
  });
});

describe('computeSafeRenderScale', () => {
  it('caps DPR and backing-store dimensions at high zoom to prevent black WebView2 canvases', () => {
    const normalDpr1 = computeSafeRenderScale(595, 842, 1.0, 1);
    expect(normalDpr1).toBeCloseTo(2.0, 4);

    const normal = computeSafeRenderScale(595, 842, 1.0, 2);
    expect(normal).toBeCloseTo(2.0, 4);

    const highZoom = computeSafeRenderScale(595, 842, 3.0, 2);
    const w = 595 * highZoom;
    const h = 842 * highZoom;
    expect(Math.max(w, h)).toBeLessThanOrEqual(MAX_CANVAS_DIM + 0.5);
    expect(w * h).toBeLessThanOrEqual(MAX_CANVAS_PIXELS + 1000);

    const hugePage = computeSafeRenderScale(2400, 3200, 3.0, 2);
    expect(Math.max(2400 * hugePage, 3200 * hugePage)).toBeLessThanOrEqual(MAX_CANVAS_DIM + 0.5);
    expect(2400 * hugePage * (3200 * hugePage)).toBeLessThanOrEqual(MAX_CANVAS_PIXELS + 1000);
  });
});

describe('v0.5.5 search normalization and practical PDF tools', () => {
  it('matches case-insensitive and Turkish I/i/İ/ı variants reliably', () => {
    expect(normalizeSearchText('İSTANBUL IŞIK ışık istanbul')).toBe('istanbul isik isik istanbul');
    expect(normalizeSearchText('PDFCake')).toBe(normalizeSearchText('pdfcake'));
    expect(normalizeSearchText('Özellikler')).toBe(normalizeSearchText('OZELLIKLER'));
  });

  it('adds page numbers, crops margins, creates 2-Up sheets, and embeds edit-text replacements', async () => {
    const sample = await createSamplePdf();
    const numbered = await addPageNumbersToPdf(sample, {
      position: 'bottom-center',
      format: 'n-of-total',
      startAt: 1,
      fontSize: 10,
    });
    expect(numbered.byteLength).toBeGreaterThan(sample.byteLength);

    const cropped = await cropPdfPages(sample, { top: 20, right: 20, bottom: 20, left: 20 });
    const croppedDoc = await PDFDocument.load(cropped);
    expect(croppedDoc.getPageCount()).toBe(4);
    const origBox = (await PDFDocument.load(sample)).getPage(0).getMediaBox();
    expect(croppedDoc.getPage(0).getMediaBox().width).toBeCloseTo(origBox.width - 40, 1);

    const twoUp = await nupPdfPages(sample);
    expect((await PDFDocument.load(twoUp)).getPageCount()).toBe(2);

    const edited = await savePdfWithAnnotations(sample, [
      {
        id: 'et-1',
        page: 1,
        type: 'edit-text',
        color: '#1F242D',
        bgColor: '#FFFFFF',
        x: 0.1,
        y: 0.2,
        width: 0.3,
        height: 0.03,
        fontSize: 12,
        text: 'Updated heading',
        createdAt: 1,
      },
    ]);
    expect(edited.byteLength).toBeGreaterThan(sample.byteLength);
  });
});
