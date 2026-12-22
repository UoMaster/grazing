import { useInView } from '../hooks/useInView';
import { useI18n } from '../i18n';

export function RuntimeSection() {
  const { t } = useI18n();
  const copy = t.runtime;
  const { ref, inView } = useInView<HTMLElement>({ threshold: 0.1, once: true });

  return (
    <section className={`section runtime-section ${inView ? 'is-in' : ''}`} id="runtime" ref={ref}>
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
        <div className="runtime-grid">
          <article className="runtime-card reveal">
            <h3>{copy.contractTitle}</h3>
            <p>{copy.contractBody}</p>
            <div className="runtime-fields">
              {copy.fields.map((field) => (
                <div className="runtime-field-row" key={field.name}>
                  <code>{field.name}</code>
                  <span>{field.desc}</span>
                </div>
              ))}
            </div>
            <h3>{copy.envTitle}</h3>
            <p>{copy.envBody}</p>
            <div className="runtime-fields">
              {copy.envVars.map(([name, desc]) => (
                <div className="runtime-field-row" key={name}>
                  <code>{name}</code>
                  <span>{desc}</span>
                </div>
              ))}
            </div>
          </article>
          <article className="runtime-card reveal">
            <h3>{copy.exampleTitle}</h3>
            <pre className="runtime-code">{copy.example}</pre>
            <h3>{copy.cliTitle}</h3>
            <div className="runtime-fields">
              {copy.cliCommands.map((item) => (
                <div className="runtime-field-row" key={item.cmd}>
                  <code>{item.cmd}</code>
                  <span>{item.desc}</span>
                </div>
              ))}
            </div>
          </article>
          <article className="runtime-card reveal">
            <h3>{copy.stateTitle}</h3>
            <ul className="runtime-list">
              {copy.stateItems.map((item) => (
                <li key={item}>{item}</li>
              ))}
            </ul>
            <h3>{copy.clientsTitle}</h3>
            <p>{copy.clientsBody}</p>
          </article>
        </div>
      </div>
    </section>
  );
}
