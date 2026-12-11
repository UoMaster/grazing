import { type CSSProperties } from 'react';
import { useInView } from '../hooks/useInView';
import { useI18n } from '../i18n';
import { ArrowUpRight } from './Icons';
import { InstallBar } from './InstallBar';

export function Core() {
  const { t } = useI18n();
  const copy = t.core;
  const { ref, inView } = useInView<HTMLElement>({ threshold: 0.1, once: true });

  return (
    <section className={`section core ${inView ? 'is-in' : ''}`} id="core" ref={ref}>
      <div className="container">
        <div className="section-head split reveal">
          <div>
            <div className="label">{copy.label}</div>
            <h2>
              {copy.title}
              <br />
              <span className="accent">{copy.titleAccent}</span>
            </h2>
          </div>
          <p>{copy.body}</p>
        </div>

        <div className="core-layout">
          <div className="core-diagram reveal" style={{ '--i': 1 } as CSSProperties}>
            <div className="core-clients">
              {copy.clients.map((client) => (
                <span className="core-client" key={client}>
                  {client}
                </span>
              ))}
            </div>
            <div className="core-flow">HTTP · SSE</div>
            <div className="core-node">
              <b>{copy.coreTitle}</b>
              <span>{copy.coreBody}</span>
            </div>
            <div className="core-flow">{copy.bridge}</div>
            <div className="core-node core-node-domain">
              <b>{copy.domainTitle}</b>
              <span>{copy.domainBody}</span>
            </div>
          </div>

          <div className="core-notes">
            {copy.notes.map((note, index) => (
              <article className="core-note reveal" key={note.title} style={{ '--i': index + 2 } as CSSProperties}>
                <b>{note.title}</b>
                <p>{note.body}</p>
              </article>
            ))}
          </div>
        </div>

        <div className="core-commands">
          {copy.commands.map((item, index) => (
            <article className="core-command reveal" key={item.command} style={{ '--i': index + 1 } as CSSProperties}>
              <InstallBar command={item.command} />
              <p>{item.body}</p>
            </article>
          ))}
        </div>

        <div className="core-foot reveal">
          <span>{copy.layers}</span>
          <a href={copy.releaseHref} target="_blank" rel="noreferrer">
            {copy.release} <ArrowUpRight />
          </a>
        </div>
      </div>
    </section>
  );
}
