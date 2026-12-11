import { type CSSProperties } from 'react';
import { useInView } from '../hooks/useInView';
import { useI18n } from '../i18n';
import { CheckIcon } from './Icons';

export function Agents() {
  const { t } = useI18n();
  const copy = t.agents;
  const { ref, inView } = useInView<HTMLElement>({ threshold: 0.12, once: true });

  return (
    <section className={`section agents ${inView ? 'is-in' : ''}`} id="agents" ref={ref}>
      <div className="container">
        <div className="agents-grid">
          <div className="agents-copy reveal">
            <div className="label">{copy.label}</div>
            <h2>
              {copy.title1}
              <br />
              {copy.title2}
              <br />
              <span className="accent">{copy.titleAccent}</span>
            </h2>
            <p>{copy.body}</p>
            <ul className="check-list">
              {copy.checks.map((check) => (
                <li key={check}>
                  <CheckIcon /> {check}
                </li>
              ))}
            </ul>
          </div>

          <div className="agents-visual reveal" style={{ '--i': 1 } as CSSProperties}>
            <div className="agent-card">
              <div className="agent-head">
                <span className="agent-dot" />
                <b>apps/feat-auth</b>
                <span className="agent-tag">claude</span>
              </div>
              <div className="agent-branch">
                {copy.workspace} → <b>feat-auth</b>
              </div>
              <div className="agent-rows">
                <div className="agent-row">
                  <span>api</span>
                  <code>feat-auth</code>
                  <em>{copy.clean}</em>
                </div>
                <div className="agent-row">
                  <span>web</span>
                  <code>feat-auth</code>
                  <em>{copy.clean}</em>
                </div>
                <div className="agent-row">
                  <span>db</span>
                  <code>feat-auth</code>
                  <em>{copy.clean}</em>
                </div>
              </div>
              <div className="agent-cursor">
                <span className="cursor" /> {copy.editing}
              </div>
            </div>

            <div className="agent-note">{copy.sameSource}</div>

            <div className="agent-card alt">
              <div className="agent-head">
                <span className="agent-dot" />
                <b>apps/fix-billing</b>
                <span className="agent-tag">codex</span>
              </div>
              <div className="agent-branch">
                {copy.workspace} → <b>fix-billing</b>
              </div>
              <div className="agent-rows">
                <div className="agent-row">
                  <span>api</span>
                  <code>fix-billing</code>
                  <em>{copy.clean}</em>
                </div>
                <div className="agent-row">
                  <span>web</span>
                  <code>fix-billing</code>
                  <em>{copy.clean}</em>
                </div>
                <div className="agent-row">
                  <span>db</span>
                  <code>fix-billing</code>
                  <em>{copy.clean}</em>
                </div>
              </div>
              <div className="agent-cursor">
                <span className="cursor" /> {copy.testing}
              </div>
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}
