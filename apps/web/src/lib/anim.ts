export const CANCELLED = Symbol('cancelled');

export class Run {
  cancelled = false;
  readonly timers = new Set<number>();

  cancel() {
    this.cancelled = true;
    for (const timer of this.timers) clearTimeout(timer);
    this.timers.clear();
  }

  check() {
    if (this.cancelled) throw CANCELLED;
  }
}

export function sleep(ms: number, run: Run): Promise<void> {
  return new Promise((resolve, reject) => {
    if (run.cancelled) {
      reject(CANCELLED);
      return;
    }
    const timer = window.setTimeout(() => {
      run.timers.delete(timer);
      if (run.cancelled) reject(CANCELLED);
      else resolve();
    }, ms);
    run.timers.add(timer);
  });
}

export async function typeText(node: HTMLElement, text: string, run: Run, speed = 13) {
  node.textContent = '';
  for (const char of text) {
    run.check();
    node.textContent += char;
    const jitter = speed * (0.72 + Math.random() * 0.56);
    await sleep(jitter, run);
  }
}

export async function reveal(nodes: Element[], run: Run, gap = 90) {
  for (const node of nodes) {
    run.check();
    node.classList.add('is-on');
    await sleep(gap, run);
  }
}

export function countTo(node: HTMLElement, to: number, run: Run, duration = 500) {
  return new Promise<void>((resolve, reject) => {
    const from = Number(node.textContent) || 0;
    const started = performance.now();
    const tick = (now: number) => {
      if (run.cancelled) {
        reject(CANCELLED);
        return;
      }
      const progress = Math.min(1, (now - started) / duration);
      const eased = 1 - Math.pow(1 - progress, 3);
      node.textContent = String(Math.round(from + (to - from) * eased));
      if (progress < 1) requestAnimationFrame(tick);
      else resolve();
    };
    requestAnimationFrame(tick);
  });
}

export function q<T extends Element>(root: ParentNode, selector: string) {
  return root.querySelector<T>(selector);
}

export function qa<T extends Element>(root: ParentNode, selector: string) {
  return Array.from(root.querySelectorAll<T>(selector));
}

export function setText(root: ParentNode, selector: string, text: string) {
  const node = q<HTMLElement>(root, selector);
  if (node) node.textContent = text;
}

export function resetClasses(root: ParentNode, selector: string, classes: string[]) {
  for (const node of qa(root, selector)) {
    for (const name of classes) node.classList.remove(name);
  }
}
