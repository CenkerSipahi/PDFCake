import enData from '../../locales/changelog.en.json';
import trData from '../../locales/changelog.tr.json';
import type { Language } from './types';

export interface ChangelogEntry {
  version: string;
  date: string;
  sections: {
    added: string[];
    changed: string[];
    fixed: string[];
  };
}

const LOCAL_MAP: Record<Language, ChangelogEntry[]> = {
  en: enData as ChangelogEntry[],
  tr: trData as ChangelogEntry[],
};

export function parseReleaseNotes(raw: string): string[] {
  if (!raw) return [];
  return raw
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter((line) => line.length > 0 && !line.startsWith('<!--') && !line.endsWith('-->'))
    .map((line) =>
      line
        .replace(/^#{1,6}\s+/, '')
        .replace(/^[-*]\s+/, '')
        .replace(/\*\*([^*]+)\*\*/g, '$1')
        .replace(/`([^`]+)`/g, '$1')
        .trim(),
    )
    .filter((line) => line.length > 0);
}

export function getLocalChangelog(language: Language): ChangelogEntry[] {
  return LOCAL_MAP[language] ?? LOCAL_MAP.en;
}

export async function fetchLocalizedChangelog(language: Language): Promise<ChangelogEntry[]> {
  try {
    const url = `https://raw.githubusercontent.com/CenkerSipahi/PDFCake/main/locales/changelog.${language}.json`;
    const res = await fetch(url, { cache: 'no-store' });
    if (res.ok) {
      const parsed = (await res.json()) as ChangelogEntry[];
      if (Array.isArray(parsed) && parsed.length > 0 && typeof parsed[0].version === 'string') {
        return parsed;
      }
    }
  } catch {
    // Fallback cleanly to bundled localized changelog
  }
  return getLocalChangelog(language);
}
