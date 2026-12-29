export const ACCENT = '#7dd3a0';
export const TEXT = '#f3f3f5';

export const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;

export const clamp = (v: number, min = 0, max = 1): number => Math.max(min, Math.min(max, v));

export function smooth(v: number): number {
  const x = clamp(v);
  return x * x * (3 - 2 * x);
}

export function rgba(hex: string, alpha: number): string {
  const channel = (i: number) => parseInt(hex.slice(i, i + 2), 16);
  return `rgba(${channel(1)},${channel(3)},${channel(5)},${alpha.toFixed(3)})`;
}

export function onScreen(box: DOMRect, margin = 50): boolean {
  return box.bottom > -margin && box.top < window.innerHeight + margin;
}

/** How far a section with a sticky screen inside is scrolled, 0 to 1. */
export function progress(box: DOMRect, screen: number): number {
  return calm ? 1 : clamp(-box.top / Math.max(1, box.height - screen));
}

/** Matches the canvas to its size on the page; returns true when it had to change. */
export function fitCanvas(canvas: HTMLCanvasElement, width: number, height: number): boolean {
  const scale = Math.min(2, window.devicePixelRatio || 1);
  const w = Math.round(width * scale);
  const h = Math.round(height * scale);
  const changed = canvas.width !== w || canvas.height !== h;
  if (changed) {
    canvas.width = w;
    canvas.height = h;
  }
  canvas.getContext('2d')!.setTransform(scale, 0, 0, scale, 0, 0);
  return changed;
}
