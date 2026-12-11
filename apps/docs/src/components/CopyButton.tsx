import { useEffect, useRef, useState } from 'react';
import { useI18n } from '../i18n';
import { CheckIcon, CopyIcon } from './Icons';

type CopyButtonProps = {
  text: string;
  className?: string;
};

export function CopyButton({ text, className = 'copy' }: CopyButtonProps) {
  const { t } = useI18n();
  const [copied, setCopied] = useState(false);
  const timer = useRef<number | null>(null);

  useEffect(() => {
    return () => {
      if (timer.current) clearTimeout(timer.current);
    };
  }, []);

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(text);
    } catch {
      const area = document.createElement('textarea');
      area.value = text;
      area.style.position = 'fixed';
      area.style.opacity = '0';
      document.body.appendChild(area);
      area.select();
      document.execCommand('copy');
      area.remove();
    }
    setCopied(true);
    if (timer.current) clearTimeout(timer.current);
    timer.current = window.setTimeout(() => setCopied(false), 1500);
  };

  return (
    <button
      type="button"
      className={className}
      onClick={copy}
      aria-label={copied ? t.common.copied : t.common.copy}
    >
      {copied ? <CheckIcon /> : <CopyIcon />}
      <span>{copied ? t.common.copied : t.common.copy}</span>
    </button>
  );
}
