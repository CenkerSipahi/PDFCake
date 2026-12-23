import { derived, get, writable } from 'svelte/store';
import type { TranslationKey } from './locales/en';
import { en as fallbackEn } from './locales/en';
import type { Language } from './types';

export type { TranslationKey };

const STORAGE_KEY = 'pdfcake_lang';

const loadedDicts: Partial<Record<Language, Record<TranslationKey, string>>> = {
  en: fallbackEn,
};

function readSavedLanguage(): Language | null {
  try {
    if (typeof window !== 'undefined' && window.localStorage) {
      const saved = window.localStorage.getItem(STORAGE_KEY);
      if (saved === 'tr' || saved === 'en') {
        return saved;
      }
    }
  } catch {
    // Ignore storage access errors
  }
  return null;
}

export function hasSavedLanguage(): boolean {
  return readSavedLanguage() !== null;
}

async function ensureDictionary(code: Language): Promise<Record<TranslationKey, string>> {
  const existing = loadedDicts[code];
  if (existing) return existing;

  // Prefer a downloaded disk pack in Tauri if available
  try {
    const { loadInstalledLanguagePack, isTauri } = await import('./pdf/bridge');
    if (isTauri()) {
      const diskPack = await loadInstalledLanguagePack(code);
      if (diskPack) {
        const merged = { ...fallbackEn, ...diskPack } as Record<TranslationKey, string>;
        loadedDicts[code] = merged;
        return merged;
      }
    }
  } catch {
    // Fall back to bundled lazy chunk
  }

  if (code === 'tr') {
    const mod = await import('./locales/tr');
    loadedDicts.tr = mod.tr;
    return mod.tr;
  }

  const mod = await import('./locales/en');
  loadedDicts.en = mod.en;
  return mod.en;
}

const initialCode = readSavedLanguage() ?? 'en';
export const lang = writable<Language>(initialCode);
const activeDict = writable<Record<TranslationKey, string>>(fallbackEn);

if (initialCode === 'tr') {
  void ensureDictionary('tr').then((dict) => {
    if (get(lang) === 'tr') {
      activeDict.set(dict);
    }
  });
}

function persistLanguage(code: Language): void {
  try {
    if (typeof window !== 'undefined' && window.localStorage) {
      window.localStorage.setItem(STORAGE_KEY, code);
    }
    if (typeof document !== 'undefined') {
      document.documentElement.lang = code;
    }
  } catch {
    // Ignore storage access errors
  }
}

export async function initLanguage(installerLang?: Language | null): Promise<boolean> {
  const saved = readSavedLanguage();
  const resolved = saved ?? installerLang ?? null;
  if (!resolved) {
    return false;
  }
  await setLanguage(resolved);
  return true;
}

export async function setLanguage(next: Language): Promise<void> {
  const dict = await ensureDictionary(next);
  lang.set(next);
  activeDict.set(dict);
  persistLanguage(next);
}

export function applyDownloadedPack(code: Language, pack: Record<string, string>): void {
  const merged = { ...fallbackEn, ...pack } as Record<TranslationKey, string>;
  loadedDicts[code] = merged;
  lang.set(code);
  activeDict.set(merged);
  persistLanguage(code);
}

export function toggleLanguage(): void {
  const next: Language = get(lang) === 'en' ? 'tr' : 'en';
  void setLanguage(next);
}

export const t = derived(activeDict, ($dict) => $dict);
