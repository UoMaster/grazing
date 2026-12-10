import { useI18n } from '../i18n';
import { LogoMark } from './Icons';

export function Footer() {
  const { t } = useI18n();

  return (
    <footer className="foot">
      <a className="foot-brand" href="#top" aria-label={t.common.backTop}>
        <LogoMark />
        <b>grazing</b>
      </a>
      <div className="foot-links">
        <a href="#commands">{t.nav.commands}</a>
        <a href="#details">{t.nav.details}</a>
        <a href="#agents">{t.nav.agents}</a>
        <a href="#quickstart">{t.nav.quickstart}</a>
        <a href="https://github.com/UoMaster/grazing" target="_blank" rel="noreferrer">
          {t.common.github}
        </a>
        <a href="https://github.com/UoMaster/grazing#readme" target="_blank" rel="noreferrer">
          {t.common.readme}
        </a>
      </div>
      <div className="foot-meta">
        <span>{t.nav.version}</span>
        <span>{t.footer.registry}</span>
        <span className="live" />
        <span>{t.footer.copyright}</span>
      </div>
    </footer>
  );
}
