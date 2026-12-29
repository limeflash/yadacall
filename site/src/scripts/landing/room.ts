import { ACCENT, calm, fitCanvas, onScreen, rgba, smooth } from './util';

type Box = [left: number, top: number, right: number, bottom: number];

const CELL = 5;
const PHRASE = 46;
const PERIOD = 340;
const SHADES = 14;
const RADIUS = 27;

interface Dot {
  cell: number;
  x: number;
  y: number;
  alpha: number;
}

interface Room {
  width: number;
  height: number;
  airWidth: number;
  airHeight: number;
  wallHeight: number;
  /** The internet is to the right of the room, not below it. */
  beside: boolean;
  out: { x: number; y: number; width: number; height: number };
  doorX: number;
  columns: number;
  rows: number;
  left: number;
  top: number;
  inside: Dot[];
  outside: Omit<Dot, 'cell'>[];
  source: number[];
  now: Float32Array;
  before: Float32Array;
  tick: number;
  open: number;
}

function distance(x: number, y: number, [left, top, right, bottom]: Box): number {
  return Math.hypot(Math.max(left - x, 0, x - right), Math.max(top - y, 0, y - bottom));
}

/** The sound of the cat fills a dotted room and bounces off its walls; only text can leave. */
export function setupRoom(): () => void {
  const root = document.getElementById('room')!;
  const canvas = root.querySelector('canvas')!;
  const g = canvas.getContext('2d')!;
  const find = (selector: string) => root.querySelector<HTMLElement>(selector)!;
  const air = find('.air');
  const out = find('.out');
  const three = find('.three');
  const cat = find('.rcat');
  const talk = find('.tx');
  const lines = [...talk.children] as HTMLElement[];
  const toggle = find('#cloud-switch');
  const netNote = find('#net-note');
  const summaryNote = find('#summary-note');
  let cloud = false;
  let shown = lines.length;
  let started = false;
  let room: Room | null = null;

  toggle.addEventListener('click', () => {
    cloud = !cloud;
    toggle.setAttribute('aria-checked', String(cloud));
    find('.fly').dataset.off = cloud ? '0' : '1';
    netNote.textContent = (cloud ? netNote.dataset.text : netNote.dataset.quiet)!;
    summaryNote.textContent = (cloud ? summaryNote.dataset.cloud : summaryNote.dataset.local)!;
  });

  air.addEventListener('pointerdown', (e) => {
    if (!room) return;
    const box = root.getBoundingClientRect();
    splash(room, e.clientX - box.left, e.clientY - box.top);
  });

  function build(width: number, height: number): Room {
    const origin = root.getBoundingClientRect();
    const boxOf = (el: HTMLElement): Box => {
      const box = el.getBoundingClientRect();
      return [box.left - origin.left, box.top - origin.top, box.right - origin.left, box.bottom - origin.top];
    };
    const w = air.offsetWidth;
    const h = air.offsetHeight;
    const columns = Math.floor((w - 22) / 10) * 2 + 1;
    const rows = Math.floor((h - 22) / 10) * 2 + 1;
    const left = (w - (columns - 1) * CELL) / 2;
    const top = (h - (rows - 1) * CELL) / 2;
    const beside = out.offsetLeft > 40;

    const title = boxOf(air.querySelector<HTMLElement>('.tt2')!);
    const talkBox = boxOf(talk);
    const outTitle = boxOf(out.querySelector<HTMLElement>('.tt2')!);
    outTitle[2] = Math.max(outTitle[2], outTitle[0] + 190);
    if (!beside) {
      title[0] = 0;
      title[2] = w;
      outTitle[0] = 0;
      outTitle[1] = 0;
      outTitle[3] = height;
      if (w < 640) {
        talkBox[0] = 0;
        talkBox[2] = w;
        talkBox[3] = h;
      }
    }

    const catX = cat.offsetLeft;
    const catY = cat.offsetTop;
    const catSize = cat.offsetWidth;
    const dim = beside ? 0.12 : 0;
    const inside: Dot[] = [];
    for (let j = 0; j < rows; j += 2) {
      for (let i = 0; i < columns; i += 2) {
        const x = left + i * CELL;
        const y = top + j * CELL;
        const cornerX = Math.max(36 - x, x - w + 36, 0);
        const cornerY = Math.max(36 - y, 0);
        if (cornerX && cornerY && Math.hypot(cornerX, cornerY) > RADIUS) continue;
        const nearCat = Math.hypot((x - catX) / 1.02, y - catY + catSize * 0.02);
        const alpha =
          smooth((distance(x, y, title) - 6) / 46) *
          (dim + (1 - dim) * smooth((distance(x, y, talkBox) - 4) / 60)) *
          smooth((nearCat - catSize * 0.43) / (catSize * 0.14));
        if (alpha > 0.02) inside.push({ cell: j * columns + i, x, y, alpha });
      }
    }

    const outside: Room['outside'] = [];
    for (let y = out.offsetTop + (beside ? top : 10); y < out.offsetTop + out.offsetHeight - 6; y += 10) {
      for (let x = out.offsetLeft + 3; x < out.offsetLeft + out.offsetWidth; x += 10) {
        const alpha = smooth((distance(x, y, outTitle) - 6) / 46);
        if (alpha > 0.02) outside.push({ x, y, alpha });
      }
    }

    const source: number[] = [];
    for (let j = 0; j < rows; j++) {
      for (let i = 0; i < columns; i++) {
        if (Math.hypot(i - (catX - left) / CELL, j - (catY - top) / CELL) < (catSize * 0.3) / CELL) source.push(j * columns + i);
      }
    }

    return {
      width,
      height,
      airWidth: w,
      airHeight: h,
      wallHeight: beside ? three.offsetTop + three.offsetHeight : h,
      beside,
      out: { x: out.offsetLeft, y: out.offsetTop, width: out.offsetWidth, height: out.offsetHeight },
      doorX: find('.fly').offsetLeft + 62,
      columns,
      rows,
      left,
      top,
      inside,
      outside,
      source,
      now: new Float32Array(columns * rows),
      before: new Float32Array(columns * rows),
      tick: 0,
      open: 0,
    };
  }

  function splash(r: Room, x: number, y: number): void {
    const radius = 6;
    const ci = (x - r.left) / CELL;
    const cj = (y - r.top) / CELL;
    for (let j = Math.max(1, Math.floor(cj - radius * 2)); j < Math.min(r.rows - 1, cj + radius * 2); j++) {
      for (let i = Math.max(1, Math.floor(ci - radius * 2)); i < Math.min(r.columns - 1, ci + radius * 2); i++) {
        const q = ((i - ci) ** 2 + (j - cj) ** 2) / radius ** 2;
        r.now[j * r.columns + i]! += 0.7 * Math.exp(-q * 1.4);
      }
    }
  }

  function step(r: Room): void {
    const { columns, rows, now: u, before: v } = r;
    r.tick++;
    const t = r.tick % PERIOD;
    if (t < PHRASE) {
      const push = Math.sin((t / PHRASE) * Math.PI) ** 2 * (0.026 + 0.008 * Math.sin(r.tick * 0.7));
      for (const cell of r.source) u[cell]! += push;
    }
    for (let j = 0, k = 0; j < rows; j++) {
      for (let i = 0; i < columns; i++, k++) {
        const here = u[k]!;
        const around =
          u[i ? k - 1 : k + 1]! + u[i < columns - 1 ? k + 1 : k - 1]! + u[j ? k - columns : k + columns]! + u[j < rows - 1 ? k + columns : k - columns]!;
        v[k] = (here + (here - v[k]!) * 0.988 + 0.2 * (around - 4 * here)) * 0.9972;
      }
    }
    r.now = v;
    r.before = u;
  }

  function dot(x: number, y: number, radius: number): void {
    g.moveTo(x + radius, y);
    g.arc(x, y, radius, 0, 6.2832);
  }

  function drawInside(r: Room): void {
    const shades: Dot[][] = Array.from({ length: SHADES + 1 }, () => []);
    for (const d of r.inside) {
      const wave = Math.max(0, r.now[d.cell]! - 0.012) * 3.2;
      const level = Math.min(1, (wave / (wave + 0.5)) * 1.2);
      shades[Math.round(level * d.alpha * SHADES)]!.push(d);
    }
    shades.forEach((dots, i) => {
      if (!dots.length) return;
      const level = i / SHADES;
      const radius = 0.9 + level * 1.7;
      g.fillStyle = i ? rgba(ACCENT, 0.17 + level * 0.5) : 'rgba(255,255,255,.14)';
      g.beginPath();
      dots.forEach((d) => dot(d.x, d.y, i ? radius : radius * d.alpha));
      g.fill();
    });
  }

  function drawOutside(r: Room): void {
    const x = r.beside ? r.out.x + r.out.width / 2 : r.doorX;
    const y = r.out.y + r.out.height / 2;
    const lit: { x: number; y: number; glow: number }[] = [];
    g.fillStyle = 'rgba(255,255,255,.17)';
    g.beginPath();
    for (const d of r.outside) {
      const glow = r.open * Math.exp(-((d.x - x) ** 2 + (d.y - y) ** 2) / 9000);
      if (glow > 0.06) lit.push({ x: d.x, y: d.y, glow });
      else dot(d.x, d.y, 0.9 * d.alpha);
    }
    g.fill();
    for (const d of lit) {
      g.fillStyle = rgba(ACCENT, 0.16 + d.glow * 0.4);
      g.beginPath();
      dot(d.x, d.y, 0.9 + d.glow);
      g.fill();
    }
  }

  function drawWalls(r: Room): void {
    const { airWidth: w, wallHeight, columns, rows } = r;
    g.lineWidth = 1.5;
    g.strokeStyle = rgba(ACCENT, 0.32);
    g.beginPath();
    g.roundRect(1, 1, w - 2, wallHeight - 2, 35);
    g.stroke();

    g.lineCap = 'butt';
    const glow = (cell: number, x1: number, y1: number, x2: number, y2: number) => {
      const wave = Math.max(0, r.now[cell]! - 0.012) * 3.5;
      const level = wave / (wave + 0.5);
      if (level < 0.05) return;
      g.strokeStyle = rgba(ACCENT, level * 0.85);
      g.lineWidth = 1.5 + level * 1.5;
      g.beginPath();
      g.moveTo(x1, y1);
      g.lineTo(x2, y2);
      g.stroke();
    };
    for (let j = 7; j < rows - (r.beside ? 1 : 7); j++) {
      const y = r.top + j * CELL;
      glow(j * columns, 1, y - 2.6, 1, y + 2.6);
      glow(j * columns + columns - 1, w - 1, y - 2.6, w - 1, y + 2.6);
    }
    for (let i = 7; i < columns - 7; i++) {
      const x = r.left + i * CELL;
      glow(i, x - 2.5, 1, x + 2.5, 1);
    }
  }

  function drawDoor(r: Room): void {
    const half = r.open * 44;
    if (half < 0.6) return;
    g.strokeStyle = ACCENT;
    g.lineWidth = 2.5;
    g.lineCap = 'round';
    const post = (x: number, y: number, dx: number, dy: number) => {
      g.beginPath();
      g.moveTo(x, y);
      g.lineTo(x + dx, y + dy);
      g.stroke();
    };
    if (r.beside) {
      const x = r.airWidth - 1;
      const y = r.out.y + r.out.height / 2;
      g.clearRect(x - 4, y - half, 8, half * 2);
      post(x, y - half, r.open * 22, 0);
      post(x, y + half, r.open * 22, 0);
    } else {
      const wide = half * 1.55;
      const y = r.wallHeight - 1;
      g.clearRect(r.doorX - wide, y - 4, wide * 2, 8);
      post(r.doorX - wide, y, 0, r.open * 24);
      post(r.doorX + wide, y, 0, r.open * 24);
    }
  }

  function showLines(count: number): void {
    shown = count;
    lines.forEach((line, i) => (line.dataset.h = i < count ? '0' : '1'));
  }

  return () => {
    const box = root.getBoundingClientRect();
    if (!onScreen(box, 20)) return;
    const width = root.clientWidth;
    const height = root.clientHeight;
    if (!room || room.width !== width || room.height !== height) {
      room = build(width, height);
      for (let i = 0; i < (calm ? 430 : 325); i++) step(room);
      if (!calm && !started) showLines(0);
      started = true;
    }
    fitCanvas(canvas, width, height);
    if (!calm) {
      step(room);
      if (room.tick % PERIOD === 112 && shown < lines.length) showLines(shown + 1);
    }
    room.open += ((cloud ? 1 : 0) - room.open) * (calm ? 1 : 0.1);

    g.clearRect(0, 0, width, height);
    drawInside(room);
    drawOutside(room);
    drawWalls(room);
    drawDoor(room);
  };
}
