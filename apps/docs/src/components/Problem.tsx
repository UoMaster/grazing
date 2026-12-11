import { type CSSProperties, useEffect, useRef, useState } from 'react';
import { useInView } from '../hooks/useInView';
import { useI18n } from '../i18n';
import { useReducedMotion } from '../hooks/useReducedMotion';
import { countTo, q, qa, Run, sleep, typeText } from '../lib/anim';
import { CheckIcon, ReplayIcon } from './Icons';

const manual = [
  { cmd: 'git switch main && git pull', tag: 'api' },
  { cmd: 'git switch -c checkout', tag: 'api' },
  { cmd: 'git worktree add ../checkout/api', tag: 'api' },
  { cmd: 'git switch dev && git pull', tag: 'web' },
  { cmd: 'git switch -c checkout', tag: 'web' },
  { cmd: 'git worktree add ../checkout/web', tag: 'web' },
  { cmd: 'git switch main && git pull', tag: 'db' },
  { cmd: 'git switch -c checkout', tag: 'db' },
  { cmd: 'git worktree add ../checkout/db', tag: 'db' }
];

const command =
  'grazing create checkout --dir ~/Code/apps \\\n  --project api --project web --project db \\\n  --base web=dev';

export function Problem() {
  const { t } = useI18n();
  const { ref: sectionRef, inView } = useInView<HTMLElement>({ threshold: 0.2, once: true });
  const commandRef = useRef<HTMLElement>(null);
  const reduced = useReducedMotion();
  const [replayKey, setReplayKey] = useState(0);

  useEffect(() => {
    const section = sectionRef.current;
    const commandNode = commandRef.current;
    if (!section || !commandNode) return;
    const lines = qa<HTMLElement>(section, '[data-line]');
    const checks = qa<HTMLElement>(section, '[data-check]');
    const count = q<HTMLElement>(section, '[data-count]');

    const reset = () => {
      for (const line of lines) line.classList.remove('is-on', 'is-struck');
      for (const check of checks) check.classList.remove('is-on');
      commandNode.textContent = '';
      if (count) count.textContent = '0';
    };

    reset();
    if (!inView) return;

    if (reduced) {
      for (const line of lines) line.classList.add('is-on', 'is-struck');
      for (const check of checks) check.classList.add('is-on');
      commandNode.textContent = command;
      if (count) count.textContent = '9';
      return;
    }

    const run = new Run();
    void (async () => {
      await sleep(180, run);
      for (const line of lines) {
        line.classList.add('is-on');
        await sleep(70, run);
      }
      if (count) await countTo(count, 9, run, 420);
      await sleep(260, run);
      for (const line of lines) {
        line.classList.add('is-struck');
        await sleep(45, run);
      }
      await typeText(commandNode, command, run, 7);
      for (const check of checks) {
        check.classList.add('is-on');
        await sleep(130, run);
      }
    })().catch(() => {});

    return () => run.cancel();
  }, [inView, reduced, replayKey, sectionRef]);

  return (
    <section className={`section problem ${inView ? 'is-in' : ''}`} id="problem" ref={sectionRef}>
      <div className="container">
        <div className="section-head reveal">
          <div className="label">{t.problem.label}</div>
          <h2>
            {t.problem.titleBefore}
            <br />
            <span className="accent">{t.problem.titleAccent}</span>
          </h2>
          <p>{t.problem.body}</p>
        </div>

        <div className="problem-panel reveal" style={{ '--i': 1 } as CSSProperties}>
          <div className="problem-head">
            <div className="problem-title">
              <span className="dot" /> {t.problem.byHand} <span className="dim">· {t.problem.projects}</span>
            </div>
            <div className="problem-count">
              <b data-count>0</b> {t.problem.steps}
            </div>
          </div>

          <div className="problem-body">
            <div className="manual-side">
              <div className="manual-lines">
                {manual.map((line, index) => (
                  <div className="manual-line" data-line key={`${line.tag}-${index}`}>
                    <span className="prompt" aria-hidden="true">
                      $
                    </span>
                    <span className="cmd-text">{line.cmd}</span>
                    <span className="project-tag">{line.tag}</span>
                  </div>
                ))}
              </div>
              <div className="manual-note">
                <span className="warn">!</span> {t.problem.missed}
              </div>
            </div>

            <div className="problem-divider" />

            <div className="grazing-side">
              <div className="grazing-command">
                <span className="prompt" aria-hidden="true">
                  $
                </span>
                <code ref={commandRef} />
              </div>
              <ul className="grazing-checks">
                <li data-check>
                  <span className="check">
                    <CheckIcon />
                  </span>
                  <span>
                    <b>3</b> {t.problem.checks[0]}
                  </span>
                </li>
                <li data-check>
                  <span className="check">
                    <CheckIcon />
                  </span>
                  <span>
                    <b>3</b> {t.problem.checks[1]}
                  </span>
                </li>
                <li data-check>
                  <span className="check">
                    <CheckIcon />
                  </span>
                  <span>{t.problem.checks[2]}</span>
                </li>
              </ul>
              <div className="manual-note good">
                <span className="check">✓</span> {t.problem.oneCommand}
              </div>
            </div>
          </div>

          <div className="problem-foot">
            <div className="score">
              <b>9</b>
              <span>{t.problem.stepsByHand}</span>
            </div>
            <span className="score-arrow" aria-hidden="true">
              →
            </span>
            <div className="score accent">
              <b>1</b>
              <span>{t.problem.commandWith}</span>
            </div>
            <button type="button" className="replay" onClick={() => setReplayKey((value) => value + 1)}>
              <ReplayIcon /> {t.common.replay}
            </button>
          </div>
        </div>
      </div>
    </section>
  );
}
