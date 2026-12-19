import { useEffect, useRef, useState, type RefObject } from 'react';
import { tuiT, tuiTr } from './copy';
import { elapsed, Spinner } from './ui';
import type { TuiState } from './types';

type Props = {
  state: TuiState;
  activityRef: RefObject<HTMLDivElement | null>;
};

export function Activity({ state, activityRef }: Props) {
  const [now, setNow] = useState(Date.now());
  const innerRef = useRef<HTMLDivElement>(null);
  const language = state.language;
  const t = (en: string) => tuiT(language, en);

  useEffect(() => {
    if (!state.job) return;
    setNow(Date.now());
    const timer = window.setInterval(() => setNow(Date.now()), 500);
    return () => window.clearInterval(timer);
  }, [state.job?.startedAt]);

  useEffect(() => {
    const node = activityRef.current;
    if (node) node.scrollTop = node.scrollHeight;
  }, [state.lines.length, state.job, activityRef]);

  const seconds = state.job ? (now - state.job.startedAt) / 1000 : 0;

  return (
    <div className="tui-view tui-activity">
      <div className="tui-activity-head">
        <b>{t('Activity')}</b>
        {state.job ? (
          <span className="tui-job-title">
            <Spinner active />
            {state.job.spec.title} · {elapsed(seconds)}
          </span>
        ) : state.lines.length > 0 ? (
          <span className="tui-job-title is-dim">{tuiTr(language, '{count} lines', { count: state.lines.length })}</span>
        ) : null}
      </div>
      <div className="tui-rule" />
      <div className="tui-activity-body" ref={activityRef}>
        {state.lines.length === 0 ? (
          <div className="tui-empty">
            <b>{t('Operations appear here')}</b>
            <span>{t('x Run command · n New workspace')}</span>
          </div>
        ) : (
          <div className="tui-log" ref={innerRef}>
            {state.lines.map((line, index) => (
              <div key={`${index}-${line.text}`} className={`tui-log-line is-${line.kind}`}>
                {line.text}
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
