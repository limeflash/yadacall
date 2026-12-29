import { EYES } from './cat-eyes';
import { calm, clamp, onScreen } from './util';

const COLUMNS = 17;
const ROWS = 5;
const IDLE_AFTER_MS = 3500;

interface Cat {
  box: HTMLElement;
  eyes: HTMLElement[];
  x: number;
  y: number;
  frame: number;
}

const percent = (v: number) => `${(v * 100).toFixed(2)}%`;

function show(cat: Cat): void {
  const column = Math.round(((cat.x + 1) * (COLUMNS - 1)) / 2);
  const row = Math.round(((cat.y + 1) * (ROWS - 1)) / 2);
  const frame = row * COLUMNS + column;
  if (frame === cat.frame) return;
  cat.frame = frame;
  cat.box.style.backgroundPosition = `${percent(column / (COLUMNS - 1))} ${percent(row / (ROWS - 1))}`;
  cat.eyes.forEach((eye, i) => {
    const [x, y, width, height, tilt] = EYES[frame]!.slice(i * 5, i * 5 + 5) as [number, number, number, number, number];
    eye.style.left = percent(x - width / 2);
    eye.style.top = percent(y - height / 2);
    eye.style.width = percent(width);
    eye.style.height = percent(height);
    eye.style.transform = `rotate(${tilt}deg)`;
  });
}

/** The cats look at the pointer, and look around on their own when it rests. */
export function setupCats(): (now: number) => void {
  const cats: Cat[] = [...document.querySelectorAll<HTMLElement>('[data-cat]')].map((box) => ({
    box,
    eyes: [...box.querySelectorAll<HTMLElement>('.e3')],
    x: 0.35,
    y: 0,
    frame: -1,
  }));
  const pointer = { x: 0, y: 0, at: -Infinity };
  window.addEventListener('pointermove', (e) => Object.assign(pointer, { x: e.clientX, y: e.clientY, at: performance.now() }), { passive: true });

  const sheet = new Image();
  sheet.src = /url\("(.+?)"\)/.exec(cats[0]!.box.style.backgroundImage)![1]!;
  sheet.decode().finally(() => cats.forEach((cat) => (cat.box.dataset.ready = '')));

  return (now) => {
    const idle = performance.now() - pointer.at > IDLE_AFTER_MS;
    cats.forEach((cat, i) => {
      const box = cat.box.getBoundingClientRect();
      if (!onScreen(box)) return;
      let x = 0.4;
      let y = 0;
      if (!calm && idle) {
        const t = now / 1000 + i * 2;
        x = Math.sin(t * 0.55) * 0.75;
        y = Math.sin(t * 0.83) * 0.35;
      } else if (!calm) {
        x = clamp((pointer.x - box.left - box.width / 2) / 420, -1, 1);
        y = clamp((pointer.y - box.top - box.height * 0.6) / 320, -1, 1);
      }
      cat.x += (x - cat.x) * 0.12;
      cat.y += (y - cat.y) * 0.12;
      show(cat);
    });
  };
}
