function cleanExternalPath(raw: string): string {
  let value = raw.trim();
  if (
    value.length >= 2 &&
    ((value.startsWith('"') && value.endsWith('"')) ||
      (value.startsWith("'") && value.endsWith("'")))
  ) {
    value = value.slice(1, -1).trim();
  }
  return value;
}

/**
 * Normalizes the payload received from Tauri's `open-external-pdf` event into
 * a deduplicated array of non-empty path strings. Safely wraps single strings
 * so JS `for...of` never iterates character-by-character.
 */
export function normalizeExternalPdfPayload(payload: unknown): string[] {
  const candidates =
    typeof payload === 'string'
      ? [payload]
      : Array.isArray(payload)
        ? payload
        : [];

  const result: string[] = [];
  const seen = new Set<string>();
  for (const item of candidates) {
    if (typeof item !== 'string') continue;
    const cleaned = cleanExternalPath(item);
    if (!cleaned || seen.has(cleaned)) continue;
    seen.add(cleaned);
    result.push(cleaned);
  }
  return result;
}
