import type { Line } from '../../lib/i18n';
import { ACCENT, TEXT, clamp, fitCanvas, onScreen, progress, rgba, smooth } from './util';

export interface StoryText {
  lines: Line[];
  owners: string[];
  agreed: string;
}

/** Lines of the call that end up in the to-do list. */
const TASKS = [1, 2, 4];

interface Glyph {
  char: string;
  me: boolean;
  line: number;
  task: number;
  x: number;
  y: number;
  taskX: number;
  taskY: number;
}

interface Layout {
  middle: number;
  font: number;
  left: number;
  taskTop: number;
  taskStep: number;
  glyphs: Glyph[];
}

function layOut(g: CanvasRenderingContext2D, width: number, height: number, lines: Line[]): Layout {
  const narrow = width < 520;
  g.font = '500 100px Onest, sans-serif';
  const widest = Math.max(...lines.map((line) => g.measureText(line.text).width)) / 100;
  const font = Math.min(clamp(width / 19, 15, 38), (width - (narrow ? 40 : 64)) / (widest + 1.95));
  g.font = `500 ${font}px Onest, sans-serif`;

  const left = narrow ? 20 : 24;
  const middle = narrow ? height * 0.42 : height / 2;
  const lineStep = font * 2.35;
  const taskStep = font * 3;
  const taskTop = middle - taskStep * 0.6;
  const glyphs = lines.flatMap((line, i) => {
    const task = TASKS.indexOf(i);
    return [...line.text].map((char, j) => {
      const x = left + g.measureText(line.text.slice(0, j)).width;
      return { char, me: line.me, line: i, task, x, y: middle + (i - 2) * lineStep, taskX: x + font * 1.9, taskY: taskTop + task * taskStep };
    });
  });
  return { middle, font, left, taskTop, taskStep, glyphs };
}

/** A sound wave turns into the text of the call, and the text into a to-do list. */
export function setupStory(text: StoryText): (now: number) => void {
  const section = document.getElementById('story')!;
  const screen = section.querySelector<HTMLElement>('.pin')!;
  const canvas = section.querySelector('canvas')!;
  const captions = [...section.querySelectorAll<HTMLElement>('.capt')];
  const g = canvas.getContext('2d')!;
  let layout: Layout | null = null;
  document.fonts.ready.then(() => (layout = null));

  function drawGlyphs(l: Layout, width: number, height: number, t: number, p: number, toTasks: number): void {
    const count = l.glyphs.length;
    const written = clamp((p - 0.16) / 0.44);
    const speaking = Math.floor(t * 0.9) % text.lines.length;
    const barWidth = Math.max(2, (width / count) * 0.42);

    l.glyphs.forEach((glyph, i) => {
      const k = smooth((written - (i / count) * 0.62) / 0.38);
      const eased = 1 - (1 - k) ** 2;
      const barX = ((i + 0.5) / count) * width;
      let x = barX + (glyph.x - barX) * eased;
      let y = l.middle + (glyph.y - l.middle) * eased - Math.sin(k * Math.PI) * 60 * Math.sin(i * 1.7);
      const color = glyph.me ? ACCENT : TEXT;

      const bar = 1 - smooth((k - 0.15) / 0.45);
      if (bar > 0.01) {
        const loudness = Math.abs(Math.sin(i * 0.63 + t * 3.1) * Math.cos(i * 0.21 - t * 1.9)) * (glyph.line === speaking ? 1 : 0.42) * Math.sin(((i + 0.5) / count) * Math.PI);
        const h = (6 + loudness * height * 0.52) * (1 - k * 0.9);
        g.strokeStyle = rgba(color, bar * (glyph.me ? 0.95 : 0.8));
        g.lineWidth = barWidth;
        g.beginPath();
        g.moveTo(x, y - h / 2);
        g.lineTo(x, y + h / 2);
        g.stroke();
      }

      let alpha = smooth((k - 0.4) / 0.5);
      if (glyph.task < 0) {
        alpha *= 1 - smooth((p - 0.66) / 0.12);
        x -= toTasks * 40;
      } else {
        x += (glyph.taskX - glyph.x) * toTasks;
        y += (glyph.taskY - glyph.y) * toTasks;
      }
      if (alpha < 0.01) return;
      g.fillStyle = rgba(glyph.task >= 0 && toTasks > 0.5 ? TEXT : color, alpha);
      g.fillText(glyph.char, x, y);
    });
  }

  function drawTasks(l: Layout, p: number, toTasks: number): void {
    const size = l.font * 1.05;
    g.font = `500 ${l.font * 0.72}px Onest, sans-serif`;
    g.fillStyle = rgba('#8b8b94', toTasks);
    g.fillText(text.agreed, l.left, l.taskTop - l.taskStep * 0.72);
    text.owners.forEach((owner, i) => {
      const y = l.taskTop + i * l.taskStep;
      const done = i === 0 ? smooth((p - 0.93) / 0.05) : 0;
      g.beginPath();
      g.roundRect(l.left, y - size / 2, size, size, size * 0.3);
      g.strokeStyle = rgba('#6a6a74', toTasks * (1 - done));
      g.lineWidth = 2;
      g.stroke();
      if (done > 0) {
        g.fillStyle = rgba(ACCENT, done);
        g.fill();
        g.strokeStyle = rgba('#0c0c0e', done);
        g.lineWidth = size * 0.12;
        g.lineJoin = 'round';
        g.beginPath();
        g.moveTo(l.left + size * 0.28, y);
        g.lineTo(l.left + size * 0.44, y + size * 0.17);
        g.lineTo(l.left + size * 0.74, y - size * 0.17);
        g.stroke();
      }
      g.fillStyle = rgba('#a6a6ae', smooth((p - 0.8) / 0.1));
      g.fillText(owner, l.left + l.font * 1.9, y + l.font * 1.12);
    });
  }

  return (now) => {
    const box = section.getBoundingClientRect();
    if (!onScreen(box)) return;
    const p = progress(box, screen.clientHeight);
    const step = p < 0.3 ? 0 : p < 0.7 ? 1 : 2;
    captions.forEach((caption, i) => (caption.dataset.s = i === step ? 'now' : i < step ? 'prev' : 'next'));

    const { clientWidth: width, clientHeight: height } = canvas;
    if (!width) return;
    if (fitCanvas(canvas, width, height)) layout = null;
    layout ??= layOut(g, width, height, text.lines);

    g.clearRect(0, 0, width, height);
    g.font = `500 ${layout.font}px Onest, sans-serif`;
    g.textBaseline = 'middle';
    g.lineCap = 'round';
    const toTasks = smooth((p - 0.68) / 0.2);
    drawGlyphs(layout, width, height, now / 1000, p, toTasks);
    if (toTasks > 0.01) drawTasks(layout, p, toTasks);
  };
}
