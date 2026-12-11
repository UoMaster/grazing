import { useEffect, useState } from 'react';

const frames = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];

export function useSpinner(active: boolean) {
  const [frame, setFrame] = useState(0);
  useEffect(() => {
    if (!active) return;
    const timer = window.setInterval(() => setFrame((value) => (value + 1) % frames.length), 90);
    return () => window.clearInterval(timer);
  }, [active]);
  return active ? frames[frame] : '·';
}

export function Spinner({ active }: { active: boolean }) {
  const frame = useSpinner(active);
  return <span className={active ? 'tui-spinner' : 'tui-spinner is-idle'}>{frame}</span>;
}

export function Hint({ keys, label, onClick }: { keys: string; label: string; onClick?: () => void }) {
  const content = (
    <>
      <b>{keys}</b>
      <span>{label}</span>
    </>
  );
  if (!onClick) return <span className="tui-hint">{content}</span>;
  return (
    <button type="button" className="tui-hint" tabIndex={-1} onClick={onClick}>
      {content}
    </button>
  );
}

export function elapsed(seconds: number) {
  if (seconds < 60) return `${Math.max(0, Math.floor(seconds))}s`;
  return `${Math.floor(seconds / 60)}m ${Math.floor(seconds % 60)}s`;
}
