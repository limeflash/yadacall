import { calm, smooth } from './util';

/** Screens of the app that belong to one of the tabs beside the window. */
const TAB_OF: Record<string, string> = { Recording: 'RecordIdle', Transcript: 'Main', Library: 'Main' };

export function setupAppWindow(): () => void {
  const frame = document.getElementById('app-frame') as HTMLIFrameElement;
  const box = frame.parentElement!;
  const about = document.querySelector<HTMLElement>('.tabd')!;
  const tabs = [...document.querySelectorAll<HTMLButtonElement>('.tabk')];

  function select(screen: string): void {
    const own = tabs.find((tab) => tab.dataset.screen === (TAB_OF[screen] ?? screen));
    if (!own) return;
    tabs.forEach((tab) => tab.setAttribute('aria-pressed', String(tab === own)));
    about.textContent = own.dataset.text!;
  }

  const load = (screen = 'Dictation') => {
    if (!frame.src) frame.src = `${frame.dataset.src}#${screen}`;
    else frame.contentWindow?.postMessage({ openScreen: screen }, location.origin);
  };

  tabs.forEach((tab) =>
    tab.addEventListener('click', () => {
      select(tab.dataset.screen!);
      load(tab.dataset.screen);
    }),
  );
  window.addEventListener('message', (e) => {
    if (e.source === frame.contentWindow && e.data?.yadacallScreen) select(e.data.yadacallScreen);
  });
  new IntersectionObserver(
    (entries, observer) => {
      if (!entries.some((entry) => entry.isIntersecting)) return;
      observer.disconnect();
      if (!frame.src) load();
    },
    { rootMargin: '1200px' },
  ).observe(box);

  let lean = -1;
  return () => {
    if (calm) return;
    const screen = window.innerHeight;
    const next = 1 - smooth((screen * 1.02 - box.getBoundingClientRect().top) / (screen * 0.6));
    if (next === lean) return;
    lean = next;
    box.style.rotate = lean ? `x ${(lean * 16).toFixed(2)}deg` : '';
    box.style.scale = lean ? (1 - lean * 0.08).toFixed(3) : '';
  };
}
