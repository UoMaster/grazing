import { type CSSProperties } from 'react';
import { useInView } from '../hooks/useInView';
import { useI18n } from '../i18n';
import { INSTALL_COMMAND, INSTALL_COMMAND_WINDOWS } from '../lib/install';
import { ArrowUpRight } from './Icons';
import { InstallBar } from './InstallBar';

export function Quickstart() {
  const { t } = useI18n();
  const copy = t.quickstart;
  const { ref, inView } = useInView<HTMLElement>({ threshold: 0.1, once: true });

  return (
    <section className={`section quickstart ${inView ? 'is-in' : ''}`} id="quickstart" ref={ref}>
      <div className="container">
        <div className="section-head reveal">
          <div className="label">{copy.label}</div>
          <h2>
            {copy.title}
            <br />
            <span className="accent">{copy.titleAccent}</span>
          </h2>
          <p>{copy.body}</p>
        </div>

        <div className="steps">
          {copy.steps.map((step, index) => (
            <article className="step reveal" key={step.command} style={{ '--i': index } as CSSProperties}>
              <span className="step-num">{String(index + 1).padStart(2, '0')}</span>
              <h3>{step.title}</h3>
              <p>{step.body}</p>
              <InstallBar command={step.command} />
            </article>
          ))}
        </div>

        <div className="quick-note reveal" style={{ '--i': 3 } as CSSProperties}>
          <span>{copy.requires}</span>
          <span>
            {copy.installWith}{' '}
            <code>{INSTALL_COMMAND}</code>
          </span>
          <span>
            {copy.installWithWindows}{' '}
            <code>{INSTALL_COMMAND_WINDOWS}</code>
          </span>
          <a href="https://github.com/UoMaster/grazing#readme" target="_blank" rel="noreferrer">
            {copy.readme} <ArrowUpRight />
          </a>
        </div>
      </div>
    </section>
  );
}
