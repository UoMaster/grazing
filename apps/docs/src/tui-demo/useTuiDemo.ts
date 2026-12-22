import { useEffect, useReducer, useRef } from 'react';
import { currentBuild } from './state';
import { scanProjects, suggestNames } from './data';
import { reducer } from './reduce';
import { initialState } from './state';

export function useTuiDemo() {
  const [state, dispatch] = useReducer(reducer, undefined, initialState);
  const activityRef = useRef<HTMLDivElement>(null);
  const patchRef = useRef<HTMLDivElement>(null);
  const helpRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const job = state.job;
    if (!job) return;
    if (job.index >= job.spec.lines.length) {
      const timer = window.setTimeout(() => dispatch({ type: 'jobFinish' }), 360);
      return () => window.clearTimeout(timer);
    }
    const line = job.spec.lines[job.index];
    const timer = window.setTimeout(() => dispatch({ type: 'jobLine' }), line?.pause ?? 180);
    return () => window.clearTimeout(timer);
  }, [state.job]);

  useEffect(() => {
    if (!state.toast) return;
    const toast = state.toast;
    const timer = window.setTimeout(() => dispatch({ type: 'dismissToast', id: toast.id }), 2800);
    return () => window.clearTimeout(timer);
  }, [state.toast]);

  useEffect(() => {
    if (!state.pendingCopy) return;
    const copy = state.pendingCopy;
    void navigator.clipboard?.writeText(copy.text).catch(() => {});
    dispatch({ type: 'clearCopy' });
  }, [state.pendingCopy]);

  const build = currentBuild(state);

  useEffect(() => {
    if (!build?.scanning) return;
    const timer = window.setTimeout(() => {
      dispatch({ type: 'buildScanDone', projects: scanProjects(build.dir, build.existing) });
    }, 620);
    return () => window.clearTimeout(timer);
  }, [build?.scanning, build?.dir, build?.existing]);

  useEffect(() => {
    if (!build?.namesLoading) return;
    const timer = window.setTimeout(() => {
      dispatch({ type: 'buildNamesDone', names: suggestNames(build.intent) });
    }, 980);
    return () => window.clearTimeout(timer);
  }, [build?.namesLoading, build?.intent]);

  const top = state.overlays[state.overlays.length - 1];
  const loadingTools = top?.kind === 'agents' && top.loading;

  useEffect(() => {
    if (!loadingTools) return;
    const timer = window.setTimeout(() => dispatch({ type: 'agentTools' }), 520);
    return () => window.clearTimeout(timer);
  }, [loadingTools]);

  const busyRuntime = Object.values(state.runtimes).find((project) => project.phase === 'switching' || project.phase === 'stopping');
  useEffect(() => {
    if (!busyRuntime) return;
    const source = busyRuntime.source;
    const delay = busyRuntime.phase === 'switching' ? 900 : 650;
    const timer = window.setTimeout(() => dispatch({ type: 'runtimeFinish', source }), delay);
    return () => window.clearTimeout(timer);
  }, [busyRuntime?.source, busyRuntime?.phase]);

  const previewLoading = top?.kind === 'agents' && top.step === 'name' && top.previewLoading;

  useEffect(() => {
    if (!previewLoading) return;
    const timer = window.setTimeout(() => dispatch({ type: 'agentPreview' }), 520);
    return () => window.clearTimeout(timer);
  }, [previewLoading]);

  return { state, dispatch, refs: { activity: activityRef, patch: patchRef, help: helpRef } };
}

export type TuiEngine = ReturnType<typeof useTuiDemo>;
