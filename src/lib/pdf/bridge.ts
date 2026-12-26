import type {
  AnnotationItem,
  CompressProfile,
  CompressResult,
  OcrResult,
  PageDiffResult,
  PagePlanItem,
  PdfMetadata,
  UpdateInfo,
} from '../types';

export interface OpenedPdfFile {
  name: string;
  bytes: Uint8Array;
  filePath?: string;
}

export function isTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

function baseName(filePath: string): string {
  const parts = filePath.split(/[/\\]/);
  return parts[parts.length - 1] || 'document.pdf';
}

function pickFilesViaInput(multiple: boolean): Promise<OpenedPdfFile[]> {
  return new Promise((resolve) => {
    const input = document.createElement('input');
    input.type = 'file';
    input.accept = '.pdf,application/pdf';
    input.multiple = multiple;
    input.style.display = 'none';

    let settled = false;
    const finish = (files: OpenedPdfFile[]) => {
      if (settled) return;
      settled = true;
      input.remove();
      resolve(files);
    };

    input.addEventListener('change', async () => {
      const list = Array.from(input.files ?? []);
      const results: OpenedPdfFile[] = [];
      for (const file of list) {
        const buffer = await file.arrayBuffer();
        results.push({
          name: file.name,
          bytes: new Uint8Array(buffer),
        });
      }
      finish(results);
    });

    input.addEventListener('cancel', () => finish([]));
    document.body.appendChild(input);
    input.click();
  });
}

function sanitizeDownloadFilename(filename: string): string {
  const cleaned = filename
    .replace(/[\x00-\x1F\x7F]/g, '')
    .replace(/[/\\<>:"|?*]/g, '_')
    .replace(/^\.+/, '')
    .trim();
  return cleaned || 'document';
}

function downloadBlob(filename: string, blob: Blob): void {
  const safeName = sanitizeDownloadFilename(filename);
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = safeName;
  a.style.display = 'none';
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

export async function openPdfFiles(multiple = true): Promise<OpenedPdfFile[]> {
  if (isTauri()) {
    const [{ open }, { readFile }] = await Promise.all([
      import('@tauri-apps/plugin-dialog'),
      import('@tauri-apps/plugin-fs'),
    ]);
    const selected = await open({
      multiple,
      filters: [{ name: 'PDF', extensions: ['pdf'] }],
    });
    if (!selected) return [];
    const paths = Array.isArray(selected) ? selected : [selected];
    const results: OpenedPdfFile[] = [];
    for (const filePath of paths) {
      const data = await readFile(filePath);
      results.push({
        name: baseName(filePath),
        filePath,
        bytes: new Uint8Array(data),
      });
    }
    return results;
  }

  return pickFilesViaInput(multiple);
}

export async function savePdfBytes(
  bytes: Uint8Array,
  suggestedName: string,
  targetPath?: string,
): Promise<string | null> {
  if (isTauri()) {
    const [{ save }, { writeFile }] = await Promise.all([
      import('@tauri-apps/plugin-dialog'),
      import('@tauri-apps/plugin-fs'),
    ]);
    const outPath =
      targetPath ||
      (await save({
        defaultPath: suggestedName.endsWith('.pdf') ? suggestedName : `${suggestedName}.pdf`,
        filters: [{ name: 'PDF', extensions: ['pdf'] }],
      }));
    if (!outPath) return null;
    await writeFile(outPath, bytes);
    return outPath;
  }

  const filename = suggestedName.endsWith('.pdf') ? suggestedName : `${suggestedName}.pdf`;
  const copy = new Uint8Array(bytes.byteLength);
  copy.set(bytes);
  downloadBlob(filename, new Blob([copy.buffer], { type: 'application/pdf' }));
  return filename;
}

export async function saveImageBlob(
  blob: Blob,
  suggestedName: string,
  format: 'png' | 'jpeg',
): Promise<string | null> {
  const ext = format === 'jpeg' ? 'jpg' : 'png';
  const filename = suggestedName.endsWith(`.${ext}`) ? suggestedName : `${suggestedName}.${ext}`;

  if (isTauri()) {
    const [{ save }, { writeFile }] = await Promise.all([
      import('@tauri-apps/plugin-dialog'),
      import('@tauri-apps/plugin-fs'),
    ]);
    const outPath = await save({
      defaultPath: filename,
      filters: [{ name: format.toUpperCase(), extensions: [ext] }],
    });
    if (!outPath) return null;
    const buffer = await blob.arrayBuffer();
    await writeFile(outPath, new Uint8Array(buffer));
    return outPath;
  }

  downloadBlob(filename, blob);
  return filename;
}

export async function mergePdfs(
  sources: Array<{ bytes: Uint8Array; filePath?: string }>,
  outputPath?: string,
): Promise<Uint8Array> {
  const allHavePaths = sources.length > 0 && sources.every((s) => Boolean(s.filePath));
  if (isTauri() && allHavePaths && outputPath) {
    const [{ invoke }, { readFile }] = await Promise.all([
      import('@tauri-apps/api/core'),
      import('@tauri-apps/plugin-fs'),
    ]);
    await invoke('merge_pdfs', {
      inputPaths: sources.map((s) => s.filePath),
      outputPath,
    });
    const result = await readFile(outputPath);
    return new Uint8Array(result);
  }
  const { mergePdfBytes } = await import('./webOps');
  return mergePdfBytes(sources.map((s) => s.bytes));
}

export async function splitPdf(
  source: { bytes: Uint8Array; filePath?: string },
  pages1Based: number[],
  outputPath?: string,
): Promise<Uint8Array> {
  if (isTauri() && source.filePath && outputPath) {
    const [{ invoke }, { readFile }] = await Promise.all([
      import('@tauri-apps/api/core'),
      import('@tauri-apps/plugin-fs'),
    ]);
    await invoke('split_pdf', {
      inputPath: source.filePath,
      pages: pages1Based,
      outputPath,
    });
    const result = await readFile(outputPath);
    return new Uint8Array(result);
  }
  const { extractPdfPages } = await import('./webOps');
  return extractPdfPages(source.bytes, pages1Based);
}

export async function transformPages(
  source: { bytes: Uint8Array; filePath?: string },
  plan: PagePlanItem[],
  outputPath?: string,
): Promise<Uint8Array> {
  if (isTauri() && source.filePath && outputPath) {
    const [{ invoke }, { readFile }] = await Promise.all([
      import('@tauri-apps/api/core'),
      import('@tauri-apps/plugin-fs'),
    ]);
    await invoke('transform_pages', {
      inputPath: source.filePath,
      pagePlan: plan,
      outputPath,
    });
    const result = await readFile(outputPath);
    return new Uint8Array(result);
  }
  const { transformPdfPages } = await import('./webOps');
  return transformPdfPages(source.bytes, plan);
}

export async function getMetadata(
  source: { bytes: Uint8Array; filePath?: string },
): Promise<PdfMetadata> {
  if (isTauri() && source.filePath) {
    const { invoke } = await import('@tauri-apps/api/core');
    const result = await invoke<Partial<PdfMetadata>>('get_metadata', {
      inputPath: source.filePath,
    });
    return {
      title: result.title ?? '',
      author: result.author ?? '',
      subject: result.subject ?? '',
      keywords: result.keywords ?? '',
      creator: result.creator ?? '',
      producer: result.producer ?? '',
      pageCount: result.pageCount ?? 0,
    };
  }
  const { readPdfMetadata } = await import('./webOps');
  return readPdfMetadata(source.bytes);
}

export async function stripMetadata(
  source: { bytes: Uint8Array; filePath?: string },
  outputPath?: string,
): Promise<Uint8Array> {
  if (isTauri() && source.filePath && outputPath) {
    const [{ invoke }, { readFile }] = await Promise.all([
      import('@tauri-apps/api/core'),
      import('@tauri-apps/plugin-fs'),
    ]);
    await invoke('strip_metadata', {
      inputPath: source.filePath,
      outputPath,
    });
    const result = await readFile(outputPath);
    return new Uint8Array(result);
  }
  const { stripPdfMetadata } = await import('./webOps');
  return stripPdfMetadata(source.bytes);
}

export async function applyAnnotations(
  bytes: Uint8Array,
  annotations: AnnotationItem[],
): Promise<Uint8Array> {
  const { savePdfWithAnnotations } = await import('./webOps');
  return savePdfWithAnnotations(bytes, annotations);
}

export async function compressPdf(
  source: { bytes: Uint8Array; filePath?: string },
  profile: CompressProfile,
  outputPath?: string,
): Promise<{ bytes: Uint8Array; result: CompressResult }> {
  if (isTauri() && source.filePath && outputPath) {
    const [{ invoke }, { readFile }] = await Promise.all([
      import('@tauri-apps/api/core'),
      import('@tauri-apps/plugin-fs'),
    ]);
    const result = await invoke<CompressResult>('compress_pdf', {
      inputPath: source.filePath,
      outputPath,
      profile,
    });
    const out = await readFile(outputPath);
    return { bytes: new Uint8Array(out), result };
  }
  const { compressPdfBytes } = await import('./webOps');
  return compressPdfBytes(source.bytes, profile);
}

export async function encryptPdf(
  inputPath: string,
  outputPath: string,
  userPassword: string,
  ownerPassword: string,
): Promise<void> {
  if (!isTauri()) {
    throw new Error('AES-256 encryption requires the PDFCake desktop app.');
  }
  const { invoke } = await import('@tauri-apps/api/core');
  await invoke('encrypt_pdf', {
    inputPath,
    outputPath,
    userPassword,
    ownerPassword,
  });
}

export async function decryptPdf(
  inputPath: string,
  outputPath: string,
  password: string,
): Promise<Uint8Array> {
  if (!isTauri()) {
    throw new Error('PDF decryption requires the PDFCake desktop app.');
  }
  const [{ invoke }, { readFile }] = await Promise.all([
    import('@tauri-apps/api/core'),
    import('@tauri-apps/plugin-fs'),
  ]);
  await invoke('decrypt_pdf', {
    inputPath,
    outputPath,
    password,
  });
  const out = await readFile(outputPath);
  return new Uint8Array(out);
}

export async function runPageOcr(
  pngBytes: Uint8Array,
  lang: 'eng' | 'tur' | 'tur+eng',
): Promise<OcrResult> {
  if (isTauri()) {
    try {
      const { invoke } = await import('@tauri-apps/api/core');
      const res = await invoke<{ text: string; engine: string }>('run_ocr_local', {
        pngBytes: Array.from(pngBytes),
        lang,
      });
      return { text: res.text, engine: 'tesseract-cli' };
    } catch (err) {
      const msg = String(err);
      if (!msg.includes('TESSERACT_NOT_FOUND')) {
        throw err;
      }
    }
  }

  const { createWorker } = await import('tesseract.js');
  const worker = await createWorker(lang);
  try {
    const blob = new Blob([pngBytes.slice().buffer], { type: 'image/png' });
    const {
      data: { text },
    } = await worker.recognize(blob);
    return { text: text.trim(), engine: 'tesseract-js' };
  } finally {
    await worker.terminate();
  }
}

export const APP_VERSION = '0.6.0';

export async function checkForUpdates(): Promise<UpdateInfo> {
  const fallback: UpdateInfo = {
    currentVersion: APP_VERSION,
    latestVersion: APP_VERSION,
    hasUpdate: false,
    releaseUrl: 'https://github.com/CenkerSipahi/PDFCake/releases',
    releaseNotes: '',
  };
  if (isTauri()) {
    const { invoke } = await import('@tauri-apps/api/core');
    return invoke<UpdateInfo>('check_for_updates');
  }
  try {
    const res = await fetch('https://api.github.com/repos/CenkerSipahi/PDFCake/releases/latest');
    if (!res.ok) return { ...fallback, releaseNotes: `GitHub returned HTTP ${res.status}.` };
    const data = (await res.json()) as { tag_name?: string; html_url?: string; body?: string };
    const latest = (data.tag_name ?? APP_VERSION).replace(/^[vV]/, '');
    return {
      currentVersion: APP_VERSION,
      latestVersion: latest,
      hasUpdate: latest !== APP_VERSION && latest.localeCompare(APP_VERSION, undefined, { numeric: true }) > 0,
      releaseUrl: data.html_url ?? fallback.releaseUrl,
      releaseNotes: (data.body ?? '').slice(0, 2000),
    };
  } catch {
    return { ...fallback, releaseNotes: 'Could not reach GitHub Releases (offline).' };
  }
}

export async function downloadAndInstallUpdate(url: string, filename: string): Promise<string> {
  if (!isTauri()) {
    throw new Error('In-app update install is available in the desktop app.');
  }
  const { invoke } = await import('@tauri-apps/api/core');
  return invoke<string>('download_and_install_update', { url, filename });
}

export async function pickOutputDirectory(): Promise<string | null> {
  if (!isTauri()) return null;
  const { open } = await import('@tauri-apps/plugin-dialog');
  const dir = await open({ directory: true, multiple: false });
  return typeof dir === 'string' ? dir : null;
}

export async function writeBytesToPath(filePath: string, bytes: Uint8Array): Promise<void> {
  const { writeFile } = await import('@tauri-apps/plugin-fs');
  await writeFile(filePath, bytes);
}

export async function saveTextFile(content: string, suggestedName: string): Promise<string | null> {
  const bytes = new TextEncoder().encode(content);
  if (isTauri()) {
    const [{ save }, { writeFile }] = await Promise.all([
      import('@tauri-apps/plugin-dialog'),
      import('@tauri-apps/plugin-fs'),
    ]);
    const out = await save({ defaultPath: suggestedName });
    if (!out) return null;
    await writeFile(out, bytes);
    return out;
  }
  downloadBlob(suggestedName, new Blob([bytes], { type: 'text/plain;charset=utf-8' }));
  return suggestedName;
}

export async function getStartupFiles(): Promise<string[]> {
  if (!isTauri()) return [];
  try {
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke<string[]>('get_startup_files');
  } catch {
    return [];
  }
}

export async function readPdfFile(filePath: string): Promise<Uint8Array> {
  if (isTauri()) {
    const { invoke } = await import('@tauri-apps/api/core');
    const raw = await invoke<ArrayBuffer | Uint8Array | number[]>('read_pdf_file', {
      path: filePath,
    });
    if (raw instanceof Uint8Array) return raw;
    if (raw instanceof ArrayBuffer) return new Uint8Array(raw);
    return new Uint8Array(raw);
  }
  throw new Error('Reading disk paths requires the PDFCake desktop app.');
}

export async function getInitialLanguage(): Promise<'en' | 'tr' | null> {
  if (!isTauri()) return null;
  try {
    const { invoke } = await import('@tauri-apps/api/core');
    const lang = await invoke<string | null>('get_initial_language');
    return lang === 'tr' || lang === 'en' ? lang : null;
  } catch {
    return null;
  }
}

export async function listInstalledLanguages(): Promise<Array<'en' | 'tr'>> {
  if (!isTauri()) return ['en'];
  try {
    const { invoke } = await import('@tauri-apps/api/core');
    const langs = await invoke<string[]>('list_installed_languages');
    return langs.filter((l): l is 'en' | 'tr' => l === 'en' || l === 'tr');
  } catch {
    return [];
  }
}

export async function loadInstalledLanguagePack(
  code: 'en' | 'tr',
): Promise<Record<string, string> | null> {
  if (!isTauri()) return null;
  try {
    const { invoke } = await import('@tauri-apps/api/core');
    const raw = await invoke<string>('load_installed_language_pack', { lang: code });
    return JSON.parse(raw) as Record<string, string>;
  } catch {
    return null;
  }
}

export async function downloadLanguagePack(
  code: 'en' | 'tr',
): Promise<{ pack: Record<string, string>; source: 'github' | 'bundled' }> {
  if (isTauri()) {
    try {
      const { invoke } = await import('@tauri-apps/api/core');
      const raw = await invoke<string>('download_language_pack', { lang: code });
      return { pack: JSON.parse(raw) as Record<string, string>, source: 'github' };
    } catch {
      // Fall back to remote raw fetch or bundled lazy chunk if offline/private repo
    }
  }
  const url = `https://raw.githubusercontent.com/CenkerSipahi/PDFCake/main/locales/${code}.json`;
  const res = await fetch(url);
  if (!res.ok) {
    throw new Error(`HTTP ${res.status}`);
  }
  const json = (await res.json()) as Record<string, string>;
  return { pack: json, source: 'github' };
}

export async function addWatermark(
  source: { bytes: Uint8Array; filePath?: string },
  opts: {
    text: string;
    opacity?: number;
    angle?: number;
    fontSize?: number;
    color?: string;
    pageRange?: string;
    pageIndices?: number[];
  },
  outputPath?: string,
): Promise<Uint8Array> {
  if (isTauri() && source.filePath && outputPath) {
    const [{ invoke }, { readFile }] = await Promise.all([
      import('@tauri-apps/api/core'),
      import('@tauri-apps/plugin-fs'),
    ]);
    await invoke('add_watermark_pdf', {
      inputPath: source.filePath,
      outputPath,
      text: opts.text,
      opacity: opts.opacity ?? 0.22,
      angle: opts.angle ?? 45,
      fontSize: opts.fontSize ?? 48,
      pageIndices: opts.pageIndices ?? null,
    });
    return new Uint8Array(await readFile(outputPath));
  }
  const { addWatermarkToPdf } = await import('./webOps');
  return addWatermarkToPdf(source.bytes, opts);
}

export async function addHeaderFooter(
  source: { bytes: Uint8Array; filePath?: string },
  opts: {
    headerLeft?: string;
    headerCenter?: string;
    headerRight?: string;
    footerLeft?: string;
    footerCenter?: string;
    footerRight?: string;
    fontSize?: number;
    color?: string;
  },
  outputPath?: string,
): Promise<Uint8Array> {
  if (isTauri() && source.filePath && outputPath) {
    const [{ invoke }, { readFile }] = await Promise.all([
      import('@tauri-apps/api/core'),
      import('@tauri-apps/plugin-fs'),
    ]);
    await invoke('add_header_footer_pdf', {
      inputPath: source.filePath,
      outputPath,
      headerLeft: opts.headerLeft ?? '',
      headerCenter: opts.headerCenter ?? '',
      headerRight: opts.headerRight ?? '',
      footerLeft: opts.footerLeft ?? '',
      footerCenter: opts.footerCenter ?? '',
      footerRight: opts.footerRight ?? '',
      fontSize: opts.fontSize ?? 9,
    });
    return new Uint8Array(await readFile(outputPath));
  }
  const { addHeaderFooterToPdf } = await import('./webOps');
  return addHeaderFooterToPdf(source.bytes, opts);
}

export async function extractPdfText(
  source: { filePath?: string },
): Promise<string[] | null> {
  if (isTauri() && source.filePath) {
    const { invoke } = await import('@tauri-apps/api/core');
    return invoke<string[]>('extract_pdf_text_rust', { inputPath: source.filePath });
  }
  return null;
}

export async function comparePdfsRust(
  pathA?: string,
  pathB?: string,
): Promise<PageDiffResult[] | null> {
  if (isTauri() && pathA && pathB) {
    const { invoke } = await import('@tauri-apps/api/core');
    return invoke<PageDiffResult[]>('compare_pdfs_rust', { pathA, pathB });
  }
  return null;
}

export interface OnboardingState {
  walkthroughVersion: number;
  paletteOnboarded: boolean;
}

export async function getOnboardingState(): Promise<OnboardingState | null> {
  if (!isTauri()) return null;
  try {
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke<OnboardingState>('get_onboarding_state');
  } catch {
    return null;
  }
}

export async function saveOnboardingState(state: OnboardingState): Promise<void> {
  if (!isTauri()) return;
  try {
    const { invoke } = await import('@tauri-apps/api/core');
    await invoke('save_onboarding_state', { state });
  } catch {
    // ignore persistence errors
  }
}

export async function openExternalUrl(url: string): Promise<void> {
  if (!url.startsWith('https://')) return;
  if (isTauri()) {
    try {
      const { invoke } = await import('@tauri-apps/api/core');
      await invoke('open_external_url', { url });
      return;
    } catch {
      // fall through
    }
  }
  window.open(url, '_blank', 'noopener,noreferrer');
}
