import { calm, clamp, onScreen, progress, smooth } from './util';

const CLEAN_FROM = 0.62;

/** Filler words get crossed out and squeezed away on scroll, the rest gets its spelling and punctuation. */
export function setupSpeech(): () => void {
  const section = document.getElementById('speech')!;
  const screen = section.querySelector<HTMLElement>('.cpin')!;
  const raw = section.querySelector<HTMLElement>('[data-speech="raw"]')!;
  const clean = section.querySelector<HTMLElement>('[data-speech="clean"]')!;
  const fillers = [...section.querySelectorAll<HTMLElement>('.dr')].map((el) => ({ el, width: 0 }));
  const words = [...section.querySelectorAll<HTMLElement>('.fx')].map((el) => ({ el, clean: false, flash: 0 }));

  function measure(): void {
    fillers.forEach(({ el }) => (el.style.width = ''));
    fillers.forEach((word) => (word.width = word.el.getBoundingClientRect().width));
  }
  measure();
  document.fonts.ready.then(measure);
  window.addEventListener('resize', measure);

  return () => {
    const box = section.getBoundingClientRect();
    if (!onScreen(box)) return;
    const p = progress(box, screen.clientHeight);

    fillers.forEach(({ el, width }, i) => {
      const step = clamp((p - 0.1 - i * 0.055) / 0.16);
      const gone = smooth((step - 0.45) / 0.55);
      el.style.setProperty('--s', smooth(step / 0.45).toFixed(3));
      el.style.width = gone ? `${(width * (1 - gone)).toFixed(1)}px` : '';
      el.style.opacity = String(1 - gone);
    });

    words.forEach((word, i) => {
      const isClean = p > CLEAN_FROM + i * 0.025;
      if (isClean === word.clean) return;
      word.clean = isClean;
      const { raw: before, clean: after } = word.el.dataset;
      word.el.textContent = `${isClean ? after : before} `;
      if (before === after) return;
      word.el.dataset.f = isClean ? '1' : '0';
      clearTimeout(word.flash);
      word.flash = window.setTimeout(() => (word.el.dataset.f = '0'), 700);
      if (isClean && !calm) {
        word.el.animate([{ transform: 'translateY(.18em)' }, { transform: 'none' }], { duration: 400, easing: 'cubic-bezier(.3,1.5,.5,1)' });
      }
    });

    raw.dataset.h = p > CLEAN_FROM ? '0' : '1';
    clean.dataset.h = p > CLEAN_FROM ? '1' : '0';
  };
}
