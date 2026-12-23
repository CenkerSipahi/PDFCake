export interface LruEntry<T> {
  value: T;
  bytes: number;
}

export class ByteBudgetLruCache<T> {
  private readonly maxBytes: number;
  private readonly onEvict?: (key: string, value: T, bytes: number) => void;
  private readonly map = new Map<string, LruEntry<T>>();
  private currentBytes = 0;

  constructor(
    maxBytes: number,
    onEvict?: (key: string, value: T, bytes: number) => void,
  ) {
    if (maxBytes <= 0) {
      throw new Error('maxBytes must be greater than 0');
    }
    this.maxBytes = maxBytes;
    this.onEvict = onEvict;
  }

  get size(): number {
    return this.map.size;
  }

  get usedBytes(): number {
    return this.currentBytes;
  }

  get budgetBytes(): number {
    return this.maxBytes;
  }

  has(key: string): boolean {
    return this.map.has(key);
  }

  get(key: string): T | undefined {
    const entry = this.map.get(key);
    if (!entry) return undefined;
    // Promote to most-recently-used by reinserting at tail
    this.map.delete(key);
    this.map.set(key, entry);
    return entry.value;
  }

  set(key: string, value: T, bytes: number): void {
    const safeBytes = Math.max(0, Math.round(bytes));

    const existing = this.map.get(key);
    if (existing) {
      this.map.delete(key);
      this.currentBytes -= existing.bytes;
      if (this.onEvict && existing.value !== value) {
        this.onEvict(key, existing.value, existing.bytes);
      }
    }

    // If a single entry exceeds total budget, evict everything and skip caching it
    if (safeBytes > this.maxBytes) {
      if (this.onEvict) {
        this.onEvict(key, value, safeBytes);
      }
      this.evictToBudget();
      return;
    }

    this.map.set(key, { value, bytes: safeBytes });
    this.currentBytes += safeBytes;
    this.evictToBudget();
  }

  delete(key: string): boolean {
    const entry = this.map.get(key);
    if (!entry) return false;
    this.map.delete(key);
    this.currentBytes -= entry.bytes;
    if (this.onEvict) {
      this.onEvict(key, entry.value, entry.bytes);
    }
    return true;
  }

  clear(): void {
    const entries = Array.from(this.map.entries());
    this.map.clear();
    this.currentBytes = 0;
    if (this.onEvict) {
      for (const [key, entry] of entries) {
        this.onEvict(key, entry.value, entry.bytes);
      }
    }
  }

  keys(): string[] {
    return Array.from(this.map.keys());
  }

  private evictToBudget(): void {
    while (this.currentBytes > this.maxBytes && this.map.size > 0) {
      const oldestKey = this.map.keys().next().value;
      if (oldestKey === undefined) break;
      const oldest = this.map.get(oldestKey);
      if (!oldest) break;
      this.map.delete(oldestKey);
      this.currentBytes -= oldest.bytes;
      if (this.onEvict) {
        this.onEvict(oldestKey, oldest.value, oldest.bytes);
      }
    }
  }
}

export function releaseCanvasMemory(canvas: HTMLCanvasElement | null | undefined): void {
  if (!canvas) return;
  try {
    canvas.width = 0;
    canvas.height = 0;
  } catch {
    // Ignore in non-DOM test environments
  }
}
