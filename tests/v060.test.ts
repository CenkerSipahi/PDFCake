import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it } from 'vitest';
import { parseReleaseNotes, getLocalChangelog } from '../src/lib/changelogData';
import { PALETTES } from '../src/lib/theme';
import { en } from '../src/lib/locales/en';
import { tr } from '../src/lib/locales/tr';

const ROOT = resolve(__dirname, '..');

describe('v0.6.0 parseReleaseNotes', () => {
  it('strips markdown syntax, ignores HTML comments and blank lines', () => {
    const raw = [
      '<!-- auto-generated comment -->',
      '',
      '### Added',
      '- **Scrollable tabs:** Auto-shrink down to `65%` width.',
      '* **New palettes** — Azure Breeze, Crimson Harbor, Mint Midnight',
      '   ',
      '<!-- trailing -->',
    ].join('\n');

    expect(parseReleaseNotes(raw)).toEqual([
      'Added',
      'Scrollable tabs: Auto-shrink down to 65% width.',
      'New palettes — Azure Breeze, Crimson Harbor, Mint Midnight',
    ]);
  });

  it('returns an empty list for empty input', () => {
    expect(parseReleaseNotes('')).toEqual([]);
    expect(parseReleaseNotes('   \n<!-- only comment -->\n')).toEqual([]);
  });
});

describe('v0.6.0 color palettes', () => {
  const REQUIRED_VARS = [
    '--color-canvas',
    '--color-surface',
    '--color-subtle',
    '--color-ink',
    '--color-ink-muted',
    '--color-line',
    '--color-accent',
    '--color-accent-solid',
    '--color-accent-hover',
    '--color-accent-soft',
    '--color-accent-ink',
  ];

  const isRgbTriplet = (val: string) => {
    const parts = val.trim().split(/\s+/);
    if (parts.length !== 3) return false;
    return parts.every((p) => {
      if (!/^\d{1,3}$/.test(p)) return false;
      const n = Number(p);
      return n >= 0 && n <= 255;
    });
  };

  it('defines all 7 palettes including the 3 new v0.6.0 palettes with exact swatches', () => {
    expect(PALETTES).toHaveLength(7);

    const byId = new Map(PALETTES.map((p) => [p.id, p]));
    expect(byId.get('azure-breeze')?.name).toBe('Azure Breeze');
    expect(byId.get('azure-breeze')?.swatches).toEqual(['#5AA9E6', '#7FC8F8', '#F9F9F9']);

    expect(byId.get('crimson-harbor')?.name).toBe('Crimson Harbor');
    expect(byId.get('crimson-harbor')?.swatches).toEqual(['#C33C54', '#254E70', '#37718E']);

    expect(byId.get('mint-midnight')?.name).toBe('Mint Midnight');
    expect(byId.get('mint-midnight')?.swatches).toEqual(['#F7FFF7', '#343434', '#2F3061']);
  });

  it('provides valid RGB triplets for every light and dark CSS token across all palettes', () => {
    for (const palette of PALETTES) {
      for (const mode of ['light', 'dark'] as const) {
        const vars = palette[mode];
        for (const key of REQUIRED_VARS) {
          expect(vars[key], `${palette.id}.${mode}.${key}`).toBeDefined();
          expect(isRgbTriplet(vars[key]), `${palette.id}.${mode}.${key} = "${vars[key]}"`).toBe(true);
        }
      }
    }
  });
});

describe('v0.6.0 locale keys, changelog, and version alignment', () => {
  const V060_KEYS = [
    'showMoreRecents',
    'showLessRecents',
    'tourFilterTitle',
    'tourFilterBody',
    'tourSearchFindTitle',
    'tourSearchFindBody',
    'tourSettingsUpdatesTitle',
    'tourSettingsUpdatesBody',
    'toolsTourHighlightTitle',
    'toolsTourHighlightBody',
    'toolsTourPresentationTitle',
    'toolsTourPresentationBody',
    'toolsTourProtectTitle',
    'toolsTourProtectBody',
    'toolsTourCertTitle',
    'toolsTourCertBody',
    'toolsTourCompareBatchTitle',
    'toolsTourCompareBatchBody',
  ] as const;

  it('contains all new v0.6.0 translation keys in both EN/TR TS and downloadable JSON packs', () => {
    const enJson = JSON.parse(readFileSync(resolve(ROOT, 'locales/en.json'), 'utf8')) as Record<string, string>;
    const trJson = JSON.parse(readFileSync(resolve(ROOT, 'locales/tr.json'), 'utf8')) as Record<string, string>;

    for (const key of V060_KEYS) {
      expect(en[key]?.trim().length, `en.${key}`).toBeGreaterThan(0);
      expect(tr[key]?.trim().length, `tr.${key}`).toBeGreaterThan(0);
      expect(enJson[key]?.trim().length, `locales/en.json.${key}`).toBeGreaterThan(0);
      expect(trJson[key]?.trim().length, `locales/tr.json.${key}`).toBeGreaterThan(0);
    }
  });

  it('keeps APP_VERSION and Rust APP_DISPLAY_VERSION in sync with 0.6.0', () => {
    const bridge = readFileSync(resolve(ROOT, 'src/lib/pdf/bridge.ts'), 'utf8');
    const rustOps = readFileSync(resolve(ROOT, 'src-tauri/src/pdf_ops.rs'), 'utf8');
    expect(bridge).toContain("export const APP_VERSION = '0.6.0';");
    expect(rustOps).toContain('const APP_DISPLAY_VERSION: &str = env!("CARGO_PKG_VERSION");');
  });

  it('aligns version 0.6.0 across package.json, tauri.conf.json, Cargo.toml, and local changelogs', () => {
    const pkg = JSON.parse(readFileSync(resolve(ROOT, 'package.json'), 'utf8')) as { version: string };
    const tauri = JSON.parse(readFileSync(resolve(ROOT, 'src-tauri/tauri.conf.json'), 'utf8')) as { version: string };
    const cargo = readFileSync(resolve(ROOT, 'src-tauri/Cargo.toml'), 'utf8');
    const cargoMatch = cargo.match(/^version\s*=\s*"([^"]+)"/m);

    expect(pkg.version).toBe('0.6.0');
    expect(tauri.version).toBe('0.6.0');
    expect(cargoMatch?.[1]).toBe('0.6.0');

    expect(getLocalChangelog('en')[0]?.version).toBe('0.6.0');
    expect(getLocalChangelog('tr')[0]?.version).toBe('0.6.0');
  });
});
