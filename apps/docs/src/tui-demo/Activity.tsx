import { useEffect, useRef, useState, type RefObject } from 'react';
import { elapsed, Spinner } from './ui';
import type { TuiState } from './types';

type Props = {
  state: TuiState;
  activityRef: RefObject<HTMLDivElement | null>;
};

export function Activity({ state, activityRef }: Props) {
  const [follow, setFollow] = useState(true);
  const [now, setNow] = useState(Date.now());
  const innerRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!state.job) return;
    setFollow(true);
    setNow(Date.now());
    const timer = window.setInterval(() => setNow(Date.now()), 500);
    return () => window.clearInterval(timer);
  }, [state.job?.startedAt]);

  useEffect(() => {
    if (!follow) return;
    const node = activityRef.current;
    if (node) node.scrollTop = node.scrollHeight;
  }, [state.lines.length, follow, activityRef]);

  useEffect(() => {
    const node = activityRef.current;
    if (node) node.scrollTop = node.scrollHeight;
  }, [activityRef]);

  const seconds = state.job ? (now - state.job.startedAt) / 1000 : 0;

  return (
    <div className="tui-view tui-activity">
      <div className="tui-activity-head">
        <b>activity</b>
        {state.job ? (
          <span className="tui-job-title">
            <Spinner active />
            {state.job.spec.title} · {elapsed(seconds)}
          </span>
        ) : (
          <span className="tui-job-title is-dim">{state.lines.length} lines</span>
        )}
        {!follow ? (
          <button
            type="button"
            tabIndex={-1}
            className="tui-follow"
            onClick={() => {
              setFollow(true);
              if (activityRef.current) activityRef.current.scrollTop = activityRef.current.scrollHeight;
            }}
          >
            ↓ follow
          </button>
        ) : null}
      </div>
      <div className="tui-rule" />
      <div
        className="tui-activity-body"
        ref={activityRef}
        onScroll={() => {
          const node = activityRef.current;
          if (!node) return;
          const atBottom = node.scrollHeight - node.scrollTop - node.clientHeight < 8;
          setFollow(atBottom);
        }}
      >
        {state.lines.length === 0 ? (
          <div className="tui-empty">
            <b>operations appear here</b>
            <span>s sync · x run command · n new workspace</span>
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
