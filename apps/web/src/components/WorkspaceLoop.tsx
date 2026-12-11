import { type CSSProperties } from 'react';
import { useInView } from '../hooks/useInView';
import { useI18n } from '../i18n';

export function WorkspaceLoop() {
  const { t } = useI18n();
  const copy = t.loop;
  const { ref, inView } = useInView<HTMLElement>({ threshold: 0.1, once: true });

  const cards = [
    { id: 'status', index: '01', copy: copy.status },
    { id: 'diff', index: '02', copy: copy.diff },
    { id: 'exec', index: '03', copy: copy.exec },
    { id: 'sync', index: '04', copy: copy.sync },
    { id: 'ship', index: '05', copy: copy.ship },
    { id: 'path', index: '06', copy: copy.path },
    { id: 'automation', index: '07', copy: copy.automation }
  ];

  return (
    <section className={`section loop ${inView ? 'is-in' : ''}`} id="loop" ref={ref}>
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

        <div className="loop-grid">
          {cards.map((card, index) => (
            <article className="loop-card reveal" key={card.id} style={{ '--i': index } as CSSProperties}>
              <div className="loop-card-head">
                <span>{card.index}</span>
                <b>{card.copy.tag}</b>
              </div>
              <h3>{card.copy.title}</h3>
              <p>{card.copy.body}</p>
              <ul className="loop-points">
                {card.copy.points.map((point) => (
                  <li key={point}>{point}</li>
                ))}
              </ul>
              <div className="loop-terminal">
                <div className="loop-terminal-bar">
                  <span />
                  <code>{card.copy.command}</code>
                </div>
                <pre>{card.copy.preview.join('\n')}</pre>
              </div>
            </article>
          ))}
        </div>

        <div className="loop-foot reveal">
          <span className="check">✓</span> {copy.foot}
        </div>
      </div>
    </section>
  );
}
