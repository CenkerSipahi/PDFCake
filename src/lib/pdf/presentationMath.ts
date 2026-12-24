export const MIN_ZOOM = 0.15;
export const MAX_ZOOM = 3;
export const MAX_FIT_ZOOM = 2.5;

export function clampZoom(zoom: number): number {
  if (!Number.isFinite(zoom)) return 1;
  return Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, Number(zoom.toFixed(2))));
}

export function shouldCommitZoomChange(currentZoom: number, nextZoom: number): boolean {
  if (!Number.isFinite(currentZoom)) return true;
  return Math.abs(clampZoom(nextZoom) - currentZoom) >= 0.005;
}

export function computePresentationFitZoom(
  pageDims: { width: number; height: number },
  avail: { width: number; height: number },
): number {
  if (
    !Number.isFinite(pageDims.width) ||
    !Number.isFinite(pageDims.height) ||
    !Number.isFinite(avail.width) ||
    !Number.isFinite(avail.height) ||
    pageDims.width <= 0 ||
    pageDims.height <= 0 ||
    avail.width <= 0 ||
    avail.height <= 0
  ) {
    return 1;
  }
  const rawFit = Math.min(avail.width / pageDims.width, avail.height / pageDims.height);
  if (!Number.isFinite(rawFit)) return 1;
  // Floor to 2 decimals so fitted pages never round past viewport bounds
  return Math.min(MAX_FIT_ZOOM, Math.max(MIN_ZOOM, Math.floor(rawFit * 100) / 100));
}
