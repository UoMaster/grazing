import { useState } from 'react';
import type { InstallOption } from '../lib/install';
import { CopyButton } from './CopyButton';

type InstallBarProps = {
  command?: string;
  options?: InstallOption[];
  className?: string;
};

export function InstallBar({ command, options, className = '' }: InstallBarProps) {
  const [active, setActive] = useState(0);
  const choices = options ?? (command ? [{ label: '', command, prompt: '$' }] : []);
  const current = choices[Math.min(active, choices.length - 1)];
  if (!current) return null;

  if (!options) {
    return (
      <div className={`install-bar ${className}`.trim()}>
        <span className="prompt" aria-hidden="true">
          {current.prompt}
        </span>
        <code>{current.command}</code>
        <CopyButton text={current.command} />
      </div>
    );
  }

  return (
    <div className={`install-bar install-bar-options ${className}`.trim()}>
      <div className="install-tabs" role="tablist">
        {choices.map((option, index) => (
          <button
            key={option.label}
            type="button"
            role="tab"
            aria-selected={index === active}
            className={`install-tab ${index === active ? 'is-active' : ''}`.trim()}
            onClick={() => setActive(index)}
          >
            {option.label}
          </button>
        ))}
      </div>
      <div className="install-command">
        <span className="prompt" aria-hidden="true">
          {current.prompt}
        </span>
        <code>{current.command}</code>
        <CopyButton text={current.command} />
      </div>
    </div>
  );
}
