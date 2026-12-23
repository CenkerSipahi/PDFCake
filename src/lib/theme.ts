import type { ThemeMode } from './types';

export type PaletteId = 'crimson-mint' | 'nordic-dusk' | 'sky-porcelain' | 'berry-lavender';

export interface PaletteDef {
  id: PaletteId;
  name: string;
  swatches: [string, string, string];
  light: Record<string, string>;
  dark: Record<string, string>;
}

export const PALETTES: PaletteDef[] = [
  {
    id: 'crimson-mint',
    name: 'Crimson Mint',
    swatches: ['#BA1200', '#E9FFF9', '#439775'],
    light: {
      '--color-canvas': '244 252 249',       // derived from #E9FFF9
      '--color-surface': '255 255 255',
      '--color-subtle': '225 244 238',
      '--color-ink': '27 38 34',
      '--color-ink-muted': '73 97 89',
      '--color-line': '187 220 210',
      '--color-accent': '186 18 0',          // #BA1200
      '--color-accent-solid': '186 18 0',
      '--color-accent-hover': '155 15 0',
      '--color-accent-soft': '233 255 249',  // #E9FFF9
      '--color-accent-ink': '255 255 255',
    },
    dark: {
      // Discord-inspired dark surfaces + Crimson Mint accent
      '--color-canvas': '50 51 57',          // #323339
      '--color-surface': '54 55 62',         // #36373e
      '--color-subtle': '65 66 72',          // #414248
      '--color-ink': '242 243 245',
      '--color-ink-muted': '181 186 193',
      '--color-line': '76 78 87',
      '--color-accent': '67 151 117',        // #439775
      '--color-accent-solid': '67 151 117',
      '--color-accent-hover': '83 172 136',
      '--color-accent-soft': '44 74 62',
      '--color-accent-ink': '255 255 255',
    },
  },
  {
    id: 'nordic-dusk',
    name: 'Nordic Dusk',
    swatches: ['#586BA4', '#324376', '#F5DD90'],
    light: {
      '--color-canvas': '246 247 251',
      '--color-surface': '255 255 255',
      '--color-subtle': '233 236 245',
      '--color-ink': '29 37 60',
      '--color-ink-muted': '82 93 123',
      '--color-line': '198 206 226',
      '--color-accent': '50 67 118',         // #324376
      '--color-accent-solid': '50 67 118',
      '--color-accent-hover': '88 107 164',  // #586BA4
      '--color-accent-soft': '245 221 144',  // #F5DD90
      '--color-accent-ink': '255 255 255',
    },
    dark: {
      '--color-canvas': '50 51 57',          // #323339
      '--color-surface': '54 55 62',         // #36373e
      '--color-subtle': '65 66 72',          // #414248
      '--color-ink': '242 243 245',
      '--color-ink-muted': '181 186 193',
      '--color-line': '76 78 87',
      '--color-accent': '245 221 144',       // #F5DD90
      '--color-accent-solid': '88 107 164',  // #586BA4
      '--color-accent-hover': '106 126 184',
      '--color-accent-soft': '50 67 118',    // #324376
      '--color-accent-ink': '255 255 255',
    },
  },
  {
    id: 'sky-porcelain',
    name: 'Sky Porcelain',
    swatches: ['#4392F1', '#ECE8EF', '#E3EBFF'],
    light: {
      '--color-canvas': '245 246 250',
      '--color-surface': '255 255 255',
      '--color-subtle': '236 232 239',       // #ECE8EF
      '--color-ink': '30 38 56',
      '--color-ink-muted': '84 96 120',
      '--color-line': '197 206 232',
      '--color-accent': '67 146 241',        // #4392F1
      '--color-accent-solid': '47 125 220',
      '--color-accent-hover': '36 108 198',
      '--color-accent-soft': '227 235 255',  // #E3EBFF
      '--color-accent-ink': '255 255 255',
    },
    dark: {
      '--color-canvas': '50 51 57',          // #323339
      '--color-surface': '54 55 62',         // #36373e
      '--color-subtle': '65 66 72',          // #414248
      '--color-ink': '242 243 245',
      '--color-ink-muted': '181 186 193',
      '--color-line': '76 78 87',
      '--color-accent': '67 146 241',        // #4392F1
      '--color-accent-solid': '67 146 241',
      '--color-accent-hover': '98 166 245',
      '--color-accent-soft': '45 62 92',
      '--color-accent-ink': '255 255 255',
    },
  },
  {
    id: 'berry-lavender',
    name: 'Berry Lavender',
    swatches: ['#A30B37', '#BD6B73', '#BBB6DF'],
    light: {
      '--color-canvas': '247 245 251',
      '--color-surface': '255 255 255',
      '--color-subtle': '238 234 247',
      '--color-ink': '40 27 41',
      '--color-ink-muted': '99 80 102',
      '--color-line': '207 201 225',
      '--color-accent': '163 11 55',         // #A30B37
      '--color-accent-solid': '163 11 55',
      '--color-accent-hover': '135 9 45',
      '--color-accent-soft': '187 182 223',  // #BBB6DF
      '--color-accent-ink': '255 255 255',
    },
    dark: {
      '--color-canvas': '50 51 57',          // #323339
      '--color-surface': '54 55 62',         // #36373e
      '--color-subtle': '65 66 72',          // #414248
      '--color-ink': '242 243 245',
      '--color-ink-muted': '181 186 193',
      '--color-line': '76 78 87',
      '--color-accent': '189 107 115',       // #BD6B73
      '--color-accent-solid': '163 11 55',   // #A30B37
      '--color-accent-hover': '189 107 115',
      '--color-accent-soft': '78 44 58',
      '--color-accent-ink': '255 255 255',
    },
  },
];

const PALETTE_KEY = 'pdfcake_palette';

export function loadPalette(): PaletteId {
  try {
    const saved = localStorage.getItem(PALETTE_KEY) as PaletteId | null;
    if (saved && PALETTES.some((p) => p.id === saved)) return saved;
  } catch {
    // ignore
  }
  return 'crimson-mint';
}

export function applyPalette(paletteId: PaletteId, mode: ThemeMode): void {
  const def = PALETTES.find((p) => p.id === paletteId) ?? PALETTES[0];
  const vars = mode === 'dark' ? def.dark : def.light;
  const root = document.documentElement;
  root.classList.toggle('dark', mode === 'dark');
  for (const [k, v] of Object.entries(vars)) {
    root.style.setProperty(k, v);
  }
  try {
    localStorage.setItem(PALETTE_KEY, paletteId);
    localStorage.setItem('pdfcake_theme', mode);
  } catch {
    // ignore
  }
}
