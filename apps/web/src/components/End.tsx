import { useInView } from '../hooks/useInView';
import { useI18n } from '../i18n';
import { ArrowRight, GitHubIcon } from './Icons';
import { InstallBar } from './InstallBar';

const install = 'cargo install --git https://github.com/UoMaster/grazing --locked';

function Ripples() {
  return (
    <svg viewBox="0 0 800 800" aria-hidden="true">
      <g transform="rotate(-14 400 400)">
        <ellipse cx="400" cy="400" rx="120" ry="86" />
        <ellipse cx="400" cy="400" rx="208" ry="150" />
        <ellipse cx="400" cy="400" rx="310" ry="224" />
        <ellipse cx="400" cy="400" rx="428" ry="310" />
      </g>
    </svg>
  );
}

export function End() {
  const { t } = useI18n();
  const copy = t.end;
  const { ref, inView } = useInView<HTMLElement>({ threshold: 0.1, once: true });

  return (
    <section className={`end ${inView ? 'is-in' : ''}`} id="install" ref={ref}>
      <div className="end-ripples" aria-hidden="true">
        <Ripples />
      </div>
      <div className="container">
        <div className="end-inner">
          <div className="label reveal">{copy.label}</div>
          <h2 className="reveal">
            {copy.title1}
            <br />
            <span className="accent">{copy.titleAccent}</span>
          </h2>
          <p className="reveal">{copy.body}</p>
          <div className="reveal">
            <InstallBar command={install} />
          </div>
          <div className="end-actions reveal">
            <a className="btn btn-accent cut" href="https://github.com/UoMaster/grazing" target="_blank" rel="noreferrer">
              <GitHubIcon /> {copy.star}
            </a>
            <a className="btn btn-ghost cut" href="#commands">
              {copy.commands} <ArrowRight />
            </a>
          </div>
          <div className="end-meta reveal">{copy.meta}</div>
        </div>
      </div>
      <div className="end-word" aria-hidden="true">
        grazing
      </div>
    </section>
  );
}
