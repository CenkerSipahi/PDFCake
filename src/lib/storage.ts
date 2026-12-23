import type { RecentFileEntry, SavedSignature } from './types';

const RECENT_KEY = 'pdfcake_recent_files';
const SIGNATURES_KEY = 'pdfcake_saved_signatures';
const SESSION_KEY = 'pdfcake_session_paths';
const MAX_RECENTS = 12;
const MAX_SIGNATURES = 8;

function canUseStorage(): boolean {
  return typeof window !== 'undefined' && typeof window.localStorage !== 'undefined';
}

export function loadRecentFiles(): RecentFileEntry[] {
  if (!canUseStorage()) return [];
  try {
    const raw = window.localStorage.getItem(RECENT_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    return parsed
      .filter((x): x is RecentFileEntry => Boolean(x && typeof x.name === 'string'))
      .slice(0, MAX_RECENTS);
  } catch {
    return [];
  }
}

export function recordRecentFile(entry: Omit<RecentFileEntry, 'lastOpenedAt'>): RecentFileEntry[] {
  const existing = loadRecentFiles().filter((item) =>
    entry.filePath ? item.filePath !== entry.filePath : item.name !== entry.name,
  );
  const next: RecentFileEntry[] = [
    { ...entry, lastOpenedAt: Date.now() },
    ...existing,
  ].slice(0, MAX_RECENTS);
  if (canUseStorage()) {
    try {
      window.localStorage.setItem(RECENT_KEY, JSON.stringify(next));
    } catch {
      // ignore quota errors
    }
  }
  return next;
}

export function clearRecentFiles(): void {
  if (!canUseStorage()) return;
  try {
    window.localStorage.removeItem(RECENT_KEY);
  } catch {
    // ignore
  }
}

export function loadSessionPaths(): string[] {
  if (!canUseStorage()) return [];
  try {
    const raw = window.localStorage.getItem(SESSION_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw);
    return Array.isArray(parsed)
      ? parsed.filter((p): p is string => typeof p === 'string' && p.length > 0)
      : [];
  } catch {
    return [];
  }
}

export function saveSessionPaths(paths: string[]): void {
  if (!canUseStorage()) return;
  try {
    const unique = Array.from(new Set(paths.filter((p) => p.length > 0))).slice(0, MAX_RECENTS);
    window.localStorage.setItem(SESSION_KEY, JSON.stringify(unique));
  } catch {
    // ignore
  }
}

export function loadSavedSignatures(): SavedSignature[] {
  if (!canUseStorage()) return [];
  try {
    const raw = window.localStorage.getItem(SIGNATURES_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    return parsed
      .filter(
        (x): x is SavedSignature =>
          Boolean(x && typeof x.id === 'string' && typeof x.dataUrl === 'string'),
      )
      .slice(0, MAX_SIGNATURES);
  } catch {
    return [];
  }
}

export function addSavedSignature(label: string, dataUrl: string): SavedSignature[] {
  const existing = loadSavedSignatures();
  const next: SavedSignature[] = [
    {
      id: `sig-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
      label: label.trim() || 'Signature',
      dataUrl,
      createdAt: Date.now(),
    },
    ...existing,
  ].slice(0, MAX_SIGNATURES);
  if (canUseStorage()) {
    try {
      window.localStorage.setItem(SIGNATURES_KEY, JSON.stringify(next));
    } catch {
      // ignore quota errors
    }
  }
  return next;
}

export function removeSavedSignature(id: string): SavedSignature[] {
  const next = loadSavedSignatures().filter((s) => s.id !== id);
  if (canUseStorage()) {
    try {
      window.localStorage.setItem(SIGNATURES_KEY, JSON.stringify(next));
    } catch {
      // ignore
    }
  }
  return next;
}
