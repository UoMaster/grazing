import { useEffect, useState } from 'react';
import type { Ground } from '../hooks/useTheme';
import { useI18n } from '../i18n';
import { CloseIcon, GitHubIcon, LogoMark } from './Icons';
import { LanguageToggle } from './LanguageToggle';

type NavProps = {
  ground: Ground;
  onGround: (ground: Ground) => void;
};

function GroundToggle({ ground, onGround }: NavProps) {
  const { t } = useI18n();

  return (
    <div className="ground" role="group" aria-label={t.common.ground}>
      <button type="button" aria-pressed={ground === 'ink'} onClick={() => onGround('ink')}>
        ink
      </button>
      <button type="button" aria-pressed={ground === 'paper'} onClick={() => onGround('paper')}>
        paper
      </button>
    </div>
  );
}

export function Nav({ ground, onGround }: NavProps) {
  const { t } = useI18n();
  const [open, setOpen] = useState(false);
  const links = [
    [t.nav.dashboard, '#dashboard'],
    [t.nav.commands, '#commands'],
    [t.nav.loop, '#loop'],
    [t.runtime.navLabel, '#runtime'],
    [t.nav.naming, '#naming'],
    [t.nav.details, '#details'],
    [t.nav.core, '#core'],
    [t.nav.agents, '#agents'],
    [t.nav.quickstart, '#quickstart']
  ];

  useEffect(() => {
    if (!open) return;
    const previous = document.body.style.overflow;
    document.body.style.overflow = 'hidden';
    const close = (event: KeyboardEvent) => {
      if (event.key === 'Escape') setOpen(false);
    };
    window.addEventListener('keydown', close);
    return () => {
      document.body.style.overflow = previous;
      window.removeEventListener('keydown', close);
    };
  }, [open]);

  return (
    <>
      <header className="nav">
        <a className="brand" href="#top" aria-label="grazing home" onClick={() => setOpen(false)}>
          <LogoMark />
          <span className="brand-word">grazing</span>
          <span className="brand-version">{t.nav.version}</span>
        </a>
        <nav className="nav-links" aria-label="Primary">
          {links.map(([label, href]) => (
            <a key={href} href={href}>
              {label}
            </a>
          ))}
        </nav>
        <div className="nav-spacer" />
        <div className="nav-actions">
          <GroundToggle ground={ground} onGround={onGround} />
          <LanguageToggle />
          <a
            className="nav-gh"
            href="https://github.com/UoMaster/grazing"
            target="_blank"
            rel="noreferrer"
            aria-label={t.common.github}
          >
            <GitHubIcon />
          </a>
          <a className="btn btn-accent btn-sm cut" href="#install">
            {t.common.install}
          </a>
          <button
            type="button"
            className="menu-btn"
            aria-label={t.common.openMenu}
            aria-expanded={open}
            aria-controls="mobile-menu"
            onClick={() => setOpen(true)}
          >
            <span />
            <span />
            <span />
          </button>
        </div>
      </header>

      <div className={`sheet ${open ? 'is-open' : ''}`} id="mobile-menu" aria-hidden={!open}>
        <div className="sheet-head">
          <a className="brand" href="#top" onClick={() => setOpen(false)}>
            <LogoMark />
            <span className="brand-word">grazing</span>
          </a>
          <button type="button" className="sheet-close" aria-label={t.common.closeMenu} onClick={() => setOpen(false)}>
            <CloseIcon />
          </button>
        </div>
        <nav className="sheet-links" aria-label="Mobile">
          {links.map(([label, href]) => (
            <a key={href} href={href} onClick={() => setOpen(false)}>
              {label}
              <span>↗</span>
            </a>
          ))}
          <a href="#install" onClick={() => setOpen(false)}>
            {t.common.install}
            <span>↗</span>
          </a>
        </nav>
        <div className="sheet-foot">
          <a href="https://github.com/UoMaster/grazing" target="_blank" rel="noreferrer">
            {t.common.github} ↗
          </a>
          <div className="sheet-controls">
            <LanguageToggle />
            <GroundToggle ground={ground} onGround={onGround} />
          </div>
        </div>
      </div>
    </>
  );
}
