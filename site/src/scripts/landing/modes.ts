/** Dictation and calls switch off separately, but one of them always stays on. */
export function setupModes(): void {
  const keys = [...document.querySelectorAll<HTMLButtonElement>('.mk')];
  const isOn = (key: HTMLButtonElement) => key.getAttribute('aria-pressed') === 'true';

  function set(key: HTMLButtonElement, on: boolean): void {
    key.setAttribute('aria-pressed', String(on));
    key.querySelector('small')!.textContent = (on ? key.dataset.on : key.dataset.off)!;
    (key.nextElementSibling as HTMLElement).dataset.off = on ? '0' : '1';
  }

  keys.forEach((key) =>
    key.addEventListener('click', () => {
      const on = !isOn(key);
      set(key, on);
      if (!on) keys.filter((other) => other !== key).forEach((other) => set(other, true));
    }),
  );
}
