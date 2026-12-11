import { type CSSProperties } from 'react';
import { useInView } from '../hooks/useInView';
import { useI18n } from '../i18n';
import { FlagText } from './FlagText';
import { ShieldIcon } from './Icons';

export function Features() {
  const { t } = useI18n();
  const copy = t.features;
  const { ref, inView } = useInView<HTMLElement>({ threshold: 0.1, once: true });

  const features = [
    {
      index: '01',
      tag: copy.registryTag,
      title: copy.registryTitle,
      body: (
        <>
          <code>~/.grazing/workspace.json</code> <FlagText text={copy.registryBody} />
        </>
      ),
      micro: (
        <div className="micro micro-registry">
          <div className="micro-file">
            workspace.json
            <i />
            <i />
            <i />
          </div>
          <span className="micro-pulse" />
          {copy.registryMicro}
        </div>
      )
    },
    {
      index: '02',
      tag: copy.basesTag,
      title: copy.basesTitle,
      body: <FlagText text={copy.basesBody} />,
      micro: (
        <div className="micro micro-bases">
          <div className="micro-base">
            <b>api</b>
            <span>main</span>
            <em>checkout</em>
          </div>
          <div className="micro-base">
            <b>web</b>
            <span>release</span>
            <em>checkout</em>
          </div>
          <div className="micro-base">
            <b>db</b>
            <span>origin/main</span>
            <em>checkout</em>
          </div>
        </div>
      )
    },
    {
      index: '03',
      tag: copy.scriptingTag,
      title: copy.scriptingTitle,
      body: <FlagText text={copy.scriptingBody} />,
      micro: (
        <div className="micro micro-json">
          <span>{'{'}</span>
          <span>
            &nbsp;&nbsp;<b>&quot;workspace&quot;</b>: &quot;apps/checkout&quot;,
          </span>
          <span>
            &nbsp;&nbsp;<b>&quot;projects&quot;</b>: 3
          </span>
          <span>{'}'}</span>
        </div>
      )
    },
    {
      index: '04',
      tag: copy.safetyTag,
      title: copy.safetyTitle,
      body: <FlagText text={copy.safetyBody} />,
      micro: (
        <div className="micro micro-safe">
          <span className="micro-shield">
            <ShieldIcon />
          </span>
          <span>
            <b>{copy.safetyMicro}</b>
            {copy.safetySub}
          </span>
        </div>
      )
    },
    {
      index: '05',
      tag: copy.globalTag,
      title: copy.globalTitle,
      body: <FlagText text={copy.globalBody} />,
      micro: (
        <div className="micro micro-grid" aria-hidden="true">
          {Array.from({ length: 24 }, (_, index) => (
            <i
              key={index}
              className={[2, 9, 14, 21].includes(index) ? 'hot' : [1, 5, 10, 17, 22].includes(index) ? 'warm' : ''}
            />
          ))}
        </div>
      )
    },
    {
      index: '06',
      tag: copy.agentsTag,
      title: copy.agentsTitle,
      body: <FlagText text={copy.agentsBody} />,
      micro: (
        <div className="micro micro-agents">
          <div className="micro-agent">
            <b>feat-auth</b>
            api · web · db
            <br />
            <span className="cursor" /> {copy.agentsEditing}
          </div>
          <div className="micro-agent">
            <b>fix-billing</b>
            api · web · db
            <br />
            <span className="cursor" /> {copy.agentsTesting}
          </div>
        </div>
      )
    }
  ];

  return (
    <section className={`section features ${inView ? 'is-in' : ''}`} id="details" ref={ref}>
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

        <div className="feature-grid">
          {features.map((feature, index) => (
            <article className="feature reveal" key={feature.index} style={{ '--i': index } as CSSProperties}>
              <div className="feature-top">
                <span>{feature.index}</span>
                <b>{feature.tag}</b>
              </div>
              <h3>{feature.title}</h3>
              <p>{feature.body}</p>
              {feature.micro}
            </article>
          ))}
        </div>
      </div>
    </section>
  );
}
