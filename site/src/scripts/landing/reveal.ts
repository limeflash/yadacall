import { calm, onScreen, smooth } from './util';

export function setupReveal(): () => void {
  const page = document.getElementById('page')!;
  const final = document.getElementById('download')!;
  const paint = final.querySelector<HTMLElement>('.finbg')!;

  page.classList.add('js');
  const observer = new IntersectionObserver(
    (entries) =>
      entries.forEach((entry) => {
        if (!entry.isIntersecting) return;
        entry.target.classList.add('on');
        observer.unobserve(entry.target);
      }),
    { threshold: 0.12 },
  );
  page.querySelectorAll('.rv').forEach((block) => observer.observe(block));

  return () => {
    const box = final.getBoundingClientRect();
    if (!onScreen(box)) return;
    const screen = window.innerHeight;
    const p = calm ? 1 : smooth((screen - box.top) / (screen * 0.85));
    paint.style.setProperty('--r', `${(4 + p * 150).toFixed(1)}%`);
  };
}
