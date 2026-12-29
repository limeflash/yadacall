import { API_LATEST } from '../lib/site';
import { dlUrl, parseRelease, type DlOs, type ReleaseData } from '../lib/release';

const NAMES: Record<DlOs, string> = { mac: 'macOS', win: 'Windows', linux: 'Linux' };
const CACHE_KEY = 'yc-release-v2';
const CACHE_MS = 60 * 60 * 1000;

function detectOs(): DlOs | 'phone' {
  const agent = navigator.userAgent;
  const touchMac = /mac/i.test(navigator.platform) && navigator.maxTouchPoints > 1;
  if (/iphone|ipad|android/i.test(agent) || touchMac) return 'phone';
  if (/win/i.test(navigator.platform)) return 'win';
  if (/linux/i.test(navigator.platform)) return 'linux';
  return 'mac';
}

function cached(): ReleaseData | null {
  try {
    const entry = JSON.parse(sessionStorage.getItem(CACHE_KEY) ?? 'null');
    return entry && Date.now() - entry.t < CACHE_MS ? entry.d : null;
  } catch {
    return null;
  }
}

async function latest(): Promise<ReleaseData | null> {
  const known = cached();
  if (known) return known;
  try {
    const answer = await fetch(API_LATEST, { headers: { Accept: 'application/vnd.github+json' } });
    const release = answer.ok ? parseRelease(await answer.json()) : null;
    if (release) sessionStorage.setItem(CACHE_KEY, JSON.stringify({ t: Date.now(), d: release }));
    return release;
  } catch {
    return null;
  }
}

/** Points the buttons at the visitor's system. The links baked in at build time stay if GitHub does not answer. */
export async function setupDownloads(): Promise<void> {
  const os = detectOs();
  const links = document.querySelectorAll<HTMLAnchorElement>('[data-download]');
  const target = (link: HTMLAnchorElement) => (link.dataset.download === 'auto' ? os : (link.dataset.download as DlOs));

  links.forEach((link) => {
    const { download, any } = link.dataset;
    const system = target(link);
    if (download !== 'auto') link.hidden = system === os;
    if (link.dataset.for) link.textContent = system === 'phone' ? any! : link.dataset.for + NAMES[system];
    const own = document.querySelector<HTMLAnchorElement>(`[data-download="${system}"]`);
    if (download === 'auto' && own) link.href = own.href;
  });
  const needs = document.getElementById('download-needs')!;
  needs.textContent = os === 'phone' ? 'macOS, Windows, Linux' : needs.dataset[os]!;

  const terminal = document.getElementById('terminal')!;
  if (os !== 'mac') terminal.hidden = true;

  const release = await latest();
  if (!release) return;
  links.forEach((link) => {
    const system = target(link);
    link.href = system === 'phone' ? release.url : dlUrl(release, system);
  });
  terminal.hidden = os !== 'mac' || !release.macZip;
}

export function setupCopyButtons(): void {
  document.querySelectorAll<HTMLButtonElement>('[data-copy]').forEach((button) => {
    const label = button.textContent;
    button.addEventListener('click', async () => {
      await navigator.clipboard.writeText(button.dataset.copy!);
      button.textContent = button.dataset.copied!;
      setTimeout(() => (button.textContent = label), 1600);
    });
  });
}
