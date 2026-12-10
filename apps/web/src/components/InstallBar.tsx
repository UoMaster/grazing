import { CopyButton } from './CopyButton';

type InstallBarProps = {
  command: string;
  className?: string;
};

export function InstallBar({ command, className = '' }: InstallBarProps) {
  return (
    <div className={`install-bar ${className}`.trim()}>
      <span className="prompt" aria-hidden="true">
        $
      </span>
      <code>{command}</code>
      <CopyButton text={command} />
    </div>
  );
}
