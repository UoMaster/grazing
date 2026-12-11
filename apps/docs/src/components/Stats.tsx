import { useI18n } from '../i18n';
import { BranchIcon, FileIcon, PowerIcon, TerminalIcon } from './Icons';

const values = ['1', '12', '1', '1'];
const icons = [BranchIcon, TerminalIcon, FileIcon, PowerIcon];

export function Stats() {
  const { t } = useI18n();
  const labels = [t.stats.branch, t.stats.commands, t.stats.registry, t.stats.daemons];

  return (
    <div className="stats" aria-label="grazing at a glance">
      {labels.map((label, index) => {
        const Icon = icons[index];
        return (
          <div className="stat" key={label}>
            <b>{values[index]}</b>
            <span>
              <Icon />
              {label}
              {values[index] === '0' ? <i className="live" /> : null}
            </span>
          </div>
        );
      })}
    </div>
  );
}
