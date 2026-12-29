import { calm, smooth } from './util';

export interface Dictation {
  app: string;
  text: string;
}

const wait = (ms: number, signal: AbortSignal) =>
  new Promise<void>((resolve, reject) => {
    const timer = setTimeout(resolve, ms);
    signal.addEventListener('abort', () => {
      clearTimeout(timer);
      reject(signal.reason);
    });
  });

/** The big Option key: the cat dives in, the letters type themselves. */
export function setupKeyboard(dictations: Dictation[]): () => void {
  const board = document.getElementById('keyboard')!;
  const big = board.querySelector<HTMLButtonElement>('.kbig')!;
  const cat = board.querySelector<HTMLElement>('.kcat')!;
  const app = document.getElementById('say-app')!;
  const said = document.getElementById('say-text')!;
  const title = [...document.querySelectorAll<HTMLElement>('.ch')];
  const keys = new Map([...board.querySelectorAll<HTMLElement>('[data-k]')].map((key) => [key.dataset.k!, key]));
  const releases = new Map<HTMLElement, number>();
  let next = 0;
  let held = false;
  let scene = new AbortController();

  function hit(char: string): void {
    const key = keys.get(char.toLowerCase());
    if (!key) return;
    key.dataset.d = '1';
    clearTimeout(releases.get(key));
    releases.set(key, window.setTimeout(() => (key.dataset.d = '0'), 130));
  }

  function press(on: boolean): void {
    big.setAttribute('aria-pressed', String(on));
    cat.dataset.in = on ? '1' : '0';
    if (on) ripple();
  }

  function ripple(): void {
    if (calm) return;
    const from = big.getBoundingClientRect();
    board.querySelectorAll<HTMLElement>('.k').forEach((key) => {
      const box = key.getBoundingClientRect();
      const distance = Math.hypot(box.left + box.width / 2 - from.left - from.width / 2, box.top + box.height / 2 - from.top - from.height / 2);
      const depth = (14 * Math.exp(-distance / 420)).toFixed(1);
      key.animate(
        [{ translate: '0 0' }, { translate: `0 ${depth}px`, offset: 0.35 }, { translate: '0 -4px', offset: 0.7 }, { translate: '0 0' }],
        { duration: 420, delay: 230 + distance * 0.45, easing: 'ease-out' },
      );
    });
  }

  function play(run: (signal: AbortSignal) => Promise<void>): void {
    scene.abort();
    scene = new AbortController();
    const { signal } = scene;
    run(signal).catch((reason) => {
      if (!signal.aborted) throw reason;
    });
  }

  async function dictate(signal: AbortSignal): Promise<void> {
    const line = dictations[next % dictations.length]!;
    title.forEach((char) => (char.dataset.o = '1'));
    app.textContent = line.app;
    said.textContent = '';
    press(true);
    await wait(480, signal);
    for (let i = 1; i <= line.text.length; i++) {
      said.textContent = line.text.slice(0, i);
      hit(line.text[i - 1]!);
      await wait(48, signal);
    }
    next++;
  }

  async function demo(signal: AbortSignal, delay: number): Promise<void> {
    await wait(delay, signal);
    for (;;) {
      await dictate(signal);
      await wait(500, signal);
      press(false);
      await wait(5200, signal);
    }
  }

  async function intro(signal: AbortSignal): Promise<void> {
    press(true);
    await wait(620, signal);
    for (const char of title) {
      char.dataset.o = '1';
      hit(char.textContent!);
      await wait(62, signal);
    }
    await wait(350, signal);
    press(false);
    await demo(signal, 1500);
  }

  function hold(): void {
    held = true;
    play(dictate);
  }

  function release(): void {
    if (!held) return;
    held = false;
    press(false);
    play(calm ? async () => {} : (signal) => demo(signal, 5200));
  }

  const isPress = (e: KeyboardEvent) => e.key === ' ' || e.key === 'Enter';
  big.addEventListener('pointerdown', (e) => e.button === 0 && hold());
  big.addEventListener('pointerup', release);
  big.addEventListener('pointercancel', release);
  big.addEventListener('pointerleave', release);
  big.addEventListener('blur', release);
  big.addEventListener('contextmenu', (e) => e.preventDefault());
  big.addEventListener('keydown', (e) => {
    if (!isPress(e)) return;
    e.preventDefault();
    if (!e.repeat) hold();
  });
  big.addEventListener('keyup', (e) => {
    if (!isPress(e)) return;
    e.preventDefault();
    release();
  });

  if (calm) {
    app.textContent = dictations[0]!.app;
    said.textContent = dictations[0]!.text;
  } else {
    play(intro);
  }

  let tilt = 0;
  return () => {
    if (calm) return;
    const screen = window.innerHeight;
    const target = smooth((window.scrollY - screen * 0.18) / (screen * 0.7));
    if (target === tilt) return;
    tilt = target;
    board.style.transform = tilt ? `perspective(1600px) rotateX(${(tilt * 26).toFixed(2)}deg)` : '';
  };
}
