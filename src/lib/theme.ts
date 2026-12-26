import type { ThemeMode } from './types';

export type PaletteId =
  | 'crimson-mint'
  | 'nordic-dusk'
  | 'sky-porcelain'
  | 'berry-lavender'
  | 'azure-breeze'
  | 'crimson-harbor'
  | 'mint-midnight';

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
      // Slate dark surfaces + Crimson Mint accent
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
  {
    id: 'azure-breeze',
    name: 'Azure Breeze',
    swatches: ['#5AA9E6', '#7FC8F8', '#F9F9F9'],
    light: {
      '--color-canvas': '249 249 249',       // #F9F9F9
      '--color-surface': '255 255 255',
      '--color-subtle': '232 244 253',
      '--color-ink': '20 38 56',
      '--color-ink-muted': '72 98 122',
      '--color-line': '193 221 244',
      '--color-accent': '26 98 156',         // WCAG AA derived from #5AA9E6
      '--color-accent-solid': '26 102 166',
      '--color-accent-hover': '20 84 138',
      '--color-accent-soft': '223 242 254',  // derived from #7FC8F8
      '--color-accent-ink': '255 255 255',
    },
    dark: {
      '--color-canvas': '50 51 57',
      '--color-surface': '54 55 62',
      '--color-subtle': '65 66 72',
      '--color-ink': '249 249 249',          // #F9F9F9
      '--color-ink-muted': '181 186 193',
      '--color-line': '76 78 87',
      '--color-accent': '127 200 248',       // #7FC8F8
      '--color-accent-solid': '90 169 230',  // #5AA9E6
      '--color-accent-hover': '127 200 248',
      '--color-accent-soft': '38 66 90',
      '--color-accent-ink': '14 23 34',
    },
  },
  {
    id: 'crimson-harbor',
    name: 'Crimson Harbor',
    swatches: ['#C33C54', '#254E70', '#37718E'],
    light: {
      '--color-canvas': '245 248 251',
      '--color-surface': '255 255 255',
      '--color-subtle': '230 239 245',
      '--color-ink': '37 78 112',            // #254E70
      '--color-ink-muted': '55 113 142',     // #37718E
      '--color-line': '195 213 226',
      '--color-accent': '195 60 84',         // #C33C54
      '--color-accent-solid': '195 60 84',
      '--color-accent-hover': '168 46 68',
      '--color-accent-soft': '248 231 235',
      '--color-accent-ink': '255 255 255',
    },
    dark: {
      '--color-canvas': '50 51 57',
      '--color-surface': '54 55 62',
      '--color-subtle': '65 66 72',
      '--color-ink': '242 243 245',
      '--color-ink-muted': '181 186 193',
      '--color-line': '76 78 87',
      '--color-accent': '240 132 152',
      '--color-accent-solid': '195 60 84',   // #C33C54
      '--color-accent-hover': '212 78 102',
      '--color-accent-soft': '37 78 112',    // #254E70
      '--color-accent-ink': '255 255 255',
    },
  },
  {
    id: 'mint-midnight',
    name: 'Mint Midnight',
    swatches: ['#F7FFF7', '#343434', '#2F3061'],
    light: {
      '--color-canvas': '247 255 247',       // #F7FFF7
      '--color-surface': '255 255 255',
      '--color-subtle': '234 242 236',
      '--color-ink': '52 52 52',             // #343434
      '--color-ink-muted': '86 90 108',
      '--color-line': '198 205 218',
      '--color-accent': '47 48 97',          // #2F3061
      '--color-accent-solid': '47 48 97',
      '--color-accent-hover': '64 66 126',
      '--color-accent-soft': '232 234 248',
      '--color-accent-ink': '247 255 247',   // #F7FFF7
    },
    dark: {
      '--color-canvas': '52 52 52',          // #343434
      '--color-surface': '58 58 64',
      '--color-subtle': '70 70 78',
      '--color-ink': '247 255 247',          // #F7FFF7
      '--color-ink-muted': '186 196 190',
      '--color-line': '84 86 102',
      '--color-accent': '158 162 236',
      '--color-accent-solid': '68 70 138',
      '--color-accent-hover': '86 88 164',
      '--color-accent-soft': '47 48 97',     // #2F3061
      '--color-accent-ink': '247 255 247',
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
