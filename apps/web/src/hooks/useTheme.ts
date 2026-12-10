import { useEffect, useState } from 'react';

export type Ground = 'ink' | 'paper';

function currentGround(): Ground {
  if (typeof document === 'undefined') return 'ink';
  return document.documentElement.dataset.ground === 'paper' ? 'paper' : 'ink';
}

export function useTheme() {
  const [ground, setGround] = useState<Ground>(currentGround);

  useEffect(() => {
    document.documentElement.dataset.ground = ground;
    document.documentElement.style.colorScheme = ground === 'paper' ? 'light' : 'dark';
    try {
      localStorage.setItem('grazing-ground', ground);
    } catch {}
  }, [ground]);

  return { ground, setGround };
}
