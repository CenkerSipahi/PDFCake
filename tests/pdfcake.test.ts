import { describe, expect, it, vi } from 'vitest';
import { PDFDocument } from 'pdf-lib';
import { ByteBudgetLruCache } from '../src/lib/pdf/lruCache';
import {
  createSamplePdf,
  extractPdfPages,
  mergePdfBytes,
  parsePageRange,
  readPdfMetadata,
  savePdfWithAnnotations,
  stripPdfMetadata,
  transformPdfPages,
} from '../src/lib/pdf/webOps';
import { en, tr } from '../src/lib/i18n';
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
