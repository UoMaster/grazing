import { useEffect, useRef } from 'react';
import { useReducedMotion } from '../hooks/useReducedMotion';
import { Run, typeText } from '../lib/anim';

type TypedCommandProps = {
  text: string;
  playKey: number;
  active: boolean;
  className?: string;
};

export function TypedCommand({ text, playKey, active, className }: TypedCommandProps) {
  const ref = useRef<HTMLElement>(null);
  const reduced = useReducedMotion();

  useEffect(() => {
    const node = ref.current;
    if (!node) return;
    node.textContent = '';
    if (!active || reduced) {
      node.textContent = text;
      return;
    }
    const run = new Run();
    void typeText(node, text, run, 10).catch(() => {});
    return () => run.cancel();
  }, [text, playKey, active, reduced]);

  return <code ref={ref} className={className} />;
}
