import { describe, expect, it } from 'vitest';
import { normalizeExternalPdfPayload } from '../src/lib/pdf/externalOpen';

describe('normalizeExternalPdfPayload', () => {
  it('wraps a single string path instead of iterating characters', () => {
    expect(normalizeExternalPdfPayload('C:\\Users\\Test\\report.pdf')).toEqual([
      'C:\\Users\\Test\\report.pdf',
    ]);
  });

  it('strips surrounding whitespace and matching quotes from a single string', () => {
    expect(normalizeExternalPdfPayload('  "C:\\Docs\\Bitirme Raporu.pdf"  ')).toEqual([
      'C:\\Docs\\Bitirme Raporu.pdf',
    ]);
  });

  it('filters empty or non-string entries from an array payload', () => {
    expect(
      normalizeExternalPdfPayload([
        'C:\\a.pdf',
        '   ',
        '"C:\\b.pdf"',
        42,
        null,
        undefined,
      ]),
    ).toEqual(['C:\\a.pdf', 'C:\\b.pdf']);
  });

  it('returns an empty array for null, undefined, or empty string', () => {
    expect(normalizeExternalPdfPayload(null)).toEqual([]);
    expect(normalizeExternalPdfPayload(undefined)).toEqual([]);
    expect(normalizeExternalPdfPayload('')).toEqual([]);
    expect(normalizeExternalPdfPayload('   ')).toEqual([]);
  });

  it('deduplicates identical paths while preserving order', () => {
    expect(
      normalizeExternalPdfPayload(['C:\\a.pdf', 'C:\\b.pdf', 'C:\\a.pdf']),
    ).toEqual(['C:\\a.pdf', 'C:\\b.pdf']);
  });
});
