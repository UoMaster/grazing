import { type CSSProperties, useEffect, useRef, useState } from 'react';
import { useInView } from '../hooks/useInView';
import { useReducedMotion } from '../hooks/useReducedMotion';
import { useI18n } from '../i18n';
import { q, qa, Run, sleep } from '../lib/anim';
import { FlagText } from './FlagText';
import { ReplayIcon, SparkIcon } from './Icons';
import { InstallBar } from './InstallBar';
import { TypedCommand } from './TypedCommand';

const branchNames = ['feat-passkey-login', 'add-passkey-auth', 'passkey-login-flow'];

export function Naming() {
  const { t } = useI18n();
  const copy = t.naming;
  const { ref, inView } = useInView<HTMLElement>({ threshold: 0.12, once: true });
  const reduced = useReducedMotion();
  const bodyRef = useRef<HTMLDivElement>(null);
  const [playKey, setPlayKey] = useState(0);

  useEffect(() => {
    const node = bodyRef.current;
    if (!node || !inView) return;
    const loading = q<HTMLElement>(node, '[data-loading]');
    const options = qa<HTMLElement>(node, '[data-option]');
    const success = q<HTMLElement>(node, '[data-success]');
    loading?.classList.remove('is-on');
    success?.classList.remove('is-on');
    for (const option of options) option.classList.remove('is-on', 'is-active');

    if (reduced) {
      for (const option of options) option.classList.add('is-on');
      options[1]?.classList.add('is-active');
      success?.classList.add('is-on');
      return;
    }

    const run = new Run();
    void (async () => {
      await sleep(650, run);
      loading?.classList.add('is-on');
      await sleep(900, run);
      loading?.classList.remove('is-on');
      for (const option of options) {
        option.classList.add('is-on');
        await sleep(180, run);
      }
      await sleep(360, run);
      options[1]?.classList.add('is-active');
      await sleep(460, run);
      success?.classList.add('is-on');
    })().catch(() => {});
    return () => run.cancel();
  }, [inView, playKey, reduced]);

  const points = [
    { tag: copy.defaultTag, body: copy.defaultBody },
    { tag: copy.tabTag, body: copy.tabBody },
    { tag: copy.scriptTag, body: copy.scriptBody },
    { tag: copy.wsTag, body: copy.wsBody }
  ];

  return (
    <section className={`section naming ${inView ? 'is-in' : ''}`} id="naming" ref={ref}>
      <div className="container">
        <div className="naming-grid">
          <div className="naming-copy reveal">
            <div className="label">{copy.label}</div>
            <h2>
              {copy.title1}
              <br />
              <span className="accent">{copy.titleAccent}</span>
            </h2>
            <p>{copy.body}</p>

            <ul className="naming-points">
              {points.map((point, index) => (
                <li className="naming-point reveal" key={point.tag} style={{ '--i': index + 1 } as CSSProperties}>
                  <b>{point.tag}</b>
                  <span>
                    <FlagText text={point.body} />
                  </span>
                </li>
              ))}
            </ul>

            <div className="naming-setup reveal" style={{ '--i': 5 } as CSSProperties}>
              <div className="naming-setup-label">
                <SparkIcon /> {copy.setupLabel}
              </div>
              <InstallBar command="grazing model login" />
              <p>
                <code>{copy.setupPath}</code> · {copy.setupNote}
              </p>
            </div>
          </div>

          <div className="naming-visual reveal" style={{ '--i': 1 } as CSSProperties}>
            <div className="naming-term">
              <div className="naming-term-bar">
                <span className="dots" aria-hidden="true">
                  <i />
                  <i />
                  <i />
                </span>
                <span className="naming-term-title">{copy.terminalTitle}</span>
                <span className="naming-model">{t.scenes.model.flash}</span>
                <button
                  type="button"
                  className="naming-replay"
                  aria-label={t.common.replay}
                  onClick={() => setPlayKey((value) => value + 1)}
                >
                  <ReplayIcon />
                </button>
              </div>

              <div className="naming-term-body" ref={bodyRef} aria-hidden="true">
                <div className="naming-cmd">
                  <span className="prompt">$</span>
                  <TypedCommand
                    text="grazing create --dir ~/Code/apps --project api --project web"
                    playKey={playKey}
                    active={inView}
                    className="naming-cmd-text"
                  />
                </div>

                <div className="naming-desc">
                  <span className="naming-desc-prompt">?</span>
                  <span className="naming-desc-label">{copy.descPrompt}</span>
                  <TypedCommand
                    text={copy.descValue}
                    playKey={playKey}
                    active={inView}
                    className="naming-desc-value"
                  />
                  <span className="cursor" />
                </div>

                <div className="naming-loading" data-loading>
                  <span className="naming-spinner" />
                  {copy.loading}
                </div>

                <div className="naming-options">
                  {branchNames.map((name, index) => (
                    <div className="naming-option" data-option key={name}>
                      <span className="num">{index + 1}</span>
                      <code>{name}</code>
                      {index === 1 ? <span className="tag">{copy.selected}</span> : null}
                    </div>
                  ))}
                </div>

                <div className="naming-success" data-success>
                  <span className="check">✓</span> {copy.successLabel} <b>{copy.success}</b>
                </div>
              </div>

              <div className="naming-term-foot" aria-hidden="true">
                <span>{copy.foot}</span>
                <span className="naming-thinking">{copy.thinking}</span>
              </div>
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}
