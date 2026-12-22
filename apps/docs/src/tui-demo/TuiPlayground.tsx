import { useEffect, useState, type CSSProperties } from 'react';
import { useInView } from '../hooks/useInView';
import { useI18n } from '../i18n';
import { TuiWindow } from './TuiWindow';
import { useTuiDemo } from './useTuiDemo';
import type { DemoCommand } from './types';

export function TuiPlayground() {
  const { t } = useI18n();
  const copy = t.dashboard;
  const engine = useTuiDemo();
  const { ref, inView } = useInView<HTMLElement>({ threshold: 0.08, once: true });
  const [full, setFull] = useState(false);

  useEffect(() => {
    if (!full) return;
    const previous = document.body.style.overflow;
    document.body.style.overflow = 'hidden';
    return () => {
      document.body.style.overflow = previous;
    };
  }, [full]);

  const actions: { key: string; label: string; command: DemoCommand }[] = [
    { key: 'n', label: copy.try.newWorkspace, command: { kind: 'newWorkspace' } },
    { key: '', label: copy.try.agentTools, command: { kind: 'agentTools' } },
    { key: 'x', label: copy.try.run, command: { kind: 'runAll' } },
    { key: 'R', label: copy.try.runtime, command: { kind: 'runtimeRun' } },
    { key: 'v', label: copy.try.runtimeLogs, command: { kind: 'runtimeLogs' } },
    { key: 'u', label: copy.try.upgrade, command: { kind: 'upgrade' } },
    { key: '?', label: copy.try.help, command: { kind: 'help' } },
    { key: 't', label: copy.try.theme, command: { kind: 'theme' } },
    { key: 's', label: copy.try.settings, command: { kind: 'settings' } }
  ];

  return (
    <section className={`section tui-section ${inView ? 'is-in' : ''}`} id="dashboard" ref={ref}>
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
          <div className="tui-intro">
            <p>{copy.body}</p>
            <div className="tui-badges">
              {copy.badges.map((badge) => (
                <span key={badge}>{badge}</span>
              ))}
            </div>
          </div>
        </div>

        <div className="tui-stage reveal">
          <TuiWindow
            engine={engine}
            full={full}
            onFull={() => setFull((value) => !value)}
            onReset={() => engine.dispatch({ type: 'restart' })}
            labels={copy.chrome}
          />
        </div>

        <div className="tui-try reveal">
          <span className="tui-try-label">{copy.tryLabel}</span>
          {actions.map((action) => (
            <button
              key={action.label}
              type="button"
              onClick={() => engine.dispatch({ type: 'runCommand', command: action.command })}
            >
              {action.key ? <kbd>{action.key}</kbd> : null} {action.label}
            </button>
          ))}
          <button type="button" onClick={() => engine.dispatch({ type: 'openPalette' })}>
            <kbd>^p</kbd> {copy.try.palette}
          </button>
          <span className="tui-try-hint">{copy.stageHint}</span>
        </div>

        <p className="tui-theme-note">{copy.themeNote}</p>

        <div className="tui-feature-grid">
          {copy.features.map((feature, index) => (
            <article className="tui-feature reveal" key={feature.tag} style={{ '--i': index } as CSSProperties}>
              <div className="tui-feature-tag">{feature.tag}</div>
              <h3>{feature.title}</h3>
              <p>{feature.body}</p>
            </article>
          ))}
        </div>

        <div className="tui-note reveal">
          <span className="tui-note-dot" />
          <p>
            {copy.noteBefore}
            <b>{copy.noteStrong}</b>
            {copy.noteAfter}
          </p>
          <a href="#commands">{copy.commands} →</a>
        </div>
      </div>
    </section>
  );
}
