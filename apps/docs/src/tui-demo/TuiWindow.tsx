import { useEffect, useRef, useState, type PointerEvent as ReactPointerEvent } from 'react';
import { Activity } from './Activity';
import { Changes } from './Changes';
import { Footer } from './Footer';
import { Overview } from './Overview';
import { Sidebar } from './Sidebar';
import { TuiTabs } from './TuiTabs';
import { BuildOverlay } from './overlays/Build';
import { AgentsOverlay } from './overlays/Agents';
import { ConfirmOverlay } from './overlays/Confirm';
import { ContextOverlay } from './overlays/Context';
import { HelpOverlay } from './overlays/Help';
import { InputOverlay } from './overlays/Input';
import { PaletteOverlay } from './overlays/Palette';
import { PickerOverlay } from './overlays/Picker';
import { ThemeOverlay } from './overlays/Theme';
import { SettingsOverlay } from './overlays/Settings';
import { RuntimeOverlay } from './overlays/Runtime';
import { RuntimeParamsOverlay } from './overlays/RuntimeParams';
import { tuiT, tuiTr } from './copy';
import { handleTuiKey } from './keymap';
import { runtimeChromeEntries } from './runtime';
import { selectedWorkspace, topOverlay } from './state';
import type { Overlay } from './types';
import type { TuiEngine } from './useTuiDemo';
import { Spinner } from './ui';

type Props = {
  engine: TuiEngine;
  full: boolean;
  onFull: () => void;
  onReset: () => void;
  labels: { expand: string; close: string; reset: string; focus: string; idle: string };
};

const toastIcon = {
  info: 'ℹ',
  success: '✓',
  error: '✕'
} as const;

export function TuiWindow({ engine, full, onFull, onReset, labels }: Props) {
  const { state, dispatch, refs } = engine;
  const rootRef = useRef<HTMLDivElement>(null);
  const [focused, setFocused] = useState(false);
  const [compact, setCompact] = useState(false);
  const [engaged, setEngaged] = useState(false);
  const overlayCount = state.overlays.length;
  const top = topOverlay(state);
  const workspace = selectedWorkspace(state);
  const build = top?.kind === 'build' ? top.build : undefined;
  const buildTyping = Boolean(
    build && (build.step === 'intent' || (build.step === 'name' && !build.namesLoading && (build.manualMode || build.names.length === 0)))
  );
  const buildKey = build ? `${build.step}:${build.manualMode}:${build.namesLoading}:${build.names.length}` : '';
  const topKind = top?.kind;
  const language = state.language;
  const t = (en: string) => tuiT(language, en);
  const runtimeEntries = runtimeChromeEntries(state, state.selected, language);

  useEffect(() => {
    const query = window.matchMedia('(max-width: 980px)');
    const update = () => setCompact(query.matches);
    update();
    query.addEventListener('change', update);
    return () => query.removeEventListener('change', update);
  }, []);

  useEffect(() => {
    if (full) rootRef.current?.focus({ preventScroll: true });
  }, [full]);

  useEffect(() => {
    if (compact && state.focus === 'sidebar') dispatch({ type: 'setFocus', focus: 'main' });
  }, [compact, state.focus, dispatch]);

  useEffect(() => {
    if (overlayCount > 0 && !engaged) setEngaged(true);
  }, [overlayCount, engaged]);

  useEffect(() => {
    const timer = window.setTimeout(() => {
      if (state.ended) {
        rootRef.current?.focus({ preventScroll: true });
        return;
      }
      const inputOverlay = topKind === 'palette' || topKind === 'input' || topKind === 'picker';
      if (inputOverlay || buildTyping) {
        rootRef.current?.querySelector<HTMLInputElement>('.tui-overlay.is-top input')?.focus({ preventScroll: true });
        return;
      }
      if (overlayCount === 0 && state.filterActive) {
        rootRef.current?.querySelector<HTMLInputElement>('.tui-filter input')?.focus({ preventScroll: true });
        return;
      }
      if (!full && !engaged && overlayCount === 0) return;
      rootRef.current?.focus({ preventScroll: true });
    }, 0);
    return () => window.clearTimeout(timer);
  }, [overlayCount, topKind, buildTyping, buildKey, state.filterActive, state.ended, full, engaged]);

  const dragRef = useRef<{ x: number; y: number } | null>(null);
  const suppressClick = useRef(false);
  const focusOnUp = useRef(true);

  const focusRoot = () => rootRef.current?.focus({ preventScroll: true });

  const onPointerDown = (event: ReactPointerEvent<HTMLDivElement>) => {
    if (event.button !== 0) return;
    setEngaged(true);
    suppressClick.current = false;
    const target = event.target as HTMLElement;
    focusOnUp.current = !target.closest('input, textarea, select');
    if (!focusOnUp.current) return;
    dragRef.current = { x: event.clientX, y: event.clientY };
    focusRoot();
  };

  const onPointerMove = (event: ReactPointerEvent<HTMLDivElement>) => {
    const origin = dragRef.current;
    if (!origin) return;
    if (Math.abs(event.clientX - origin.x) > 3 || Math.abs(event.clientY - origin.y) > 3) {
      suppressClick.current = true;
      dragRef.current = null;
    }
  };

  const onPointerUp = () => {
    dragRef.current = null;
    if (!suppressClick.current && focusOnUp.current) focusRoot();
    window.setTimeout(() => {
      suppressClick.current = false;
    }, 0);
  };

  const onClickCapture = (event: React.MouseEvent<HTMLDivElement>) => {
    if (!suppressClick.current) return;
    event.preventDefault();
    event.stopPropagation();
    suppressClick.current = false;
  };

  const onContext = (project: string | undefined, event: React.MouseEvent<HTMLElement>) => {
    const rect = rootRef.current?.getBoundingClientRect();
    const x = rect ? Math.max(8, Math.min(event.clientX - rect.left, rect.width - 300)) : undefined;
    const y = rect ? Math.max(8, Math.min(event.clientY - rect.top, rect.height - 310)) : undefined;
    dispatch({ type: 'openContext', project, x, y });
  };

  const renderOverlay = (overlay: Overlay, index: number) => {
    const isTop = index === state.overlays.length - 1;
    const clear = overlay.kind === 'context';
    return (
      <div
        key={`${overlay.kind}-${index}`}
        className={`tui-overlay ${isTop ? 'is-top' : ''} ${clear ? 'is-clear' : 'is-dim'}`}
        style={{ zIndex: 20 + index }}
      >
        {isTop ? (
          <button
            type="button"
            tabIndex={-1}
            className="tui-overlay-backdrop"
            aria-label="close overlay"
            onClick={() => {
              if (clear) dispatch({ type: 'closeOverlay' });
            }}
          />
        ) : null}
        {overlay.kind === 'help' ? <HelpOverlay language={language} dispatch={dispatch} helpRef={refs.help} /> : null}
        {overlay.kind === 'palette' ? <PaletteOverlay state={state} dispatch={dispatch} /> : null}
        {overlay.kind === 'context' ? <ContextOverlay language={language} context={overlay} dispatch={dispatch} /> : null}
        {overlay.kind === 'confirm' ? <ConfirmOverlay language={language} confirm={overlay.confirm} dispatch={dispatch} /> : null}
        {overlay.kind === 'input' ? <InputOverlay language={language} input={overlay} dispatch={dispatch} /> : null}
        {overlay.kind === 'picker' ? <PickerOverlay state={state} picker={overlay} dispatch={dispatch} /> : null}
        {overlay.kind === 'theme' ? <ThemeOverlay language={language} overlay={overlay} dispatch={dispatch} /> : null}
        {overlay.kind === 'settings' ? <SettingsOverlay state={state} dispatch={dispatch} /> : null}
        {overlay.kind === 'build' ? <BuildOverlay state={state} build={overlay.build} dispatch={dispatch} /> : null}
        {overlay.kind === 'agents' ? <AgentsOverlay language={language} agents={overlay} dispatch={dispatch} /> : null}
        {overlay.kind === 'runtime' ? <RuntimeOverlay state={state} dispatch={dispatch} /> : null}
        {overlay.kind === 'runtimeParams' ? <RuntimeParamsOverlay language={language} overlay={overlay} dispatch={dispatch} /> : null}
      </div>
    );
  };

  return (
    <div
      data-tui-theme={state.theme === 'grazing' ? undefined : state.theme}
      data-focus={state.focus}
      className={`tui-window ${full ? 'is-full' : ''} ${focused ? 'is-focused' : ''} ${state.sidebar ? '' : 'is-sidebar-hidden'} ${state.view === 'changes' && state.changes.fullscreen ? 'is-changes-full' : ''} ${top && top.kind !== 'context' ? 'has-modal' : ''}`}
      ref={rootRef}
      tabIndex={0}
      role="application"
      aria-label="grazing interactive dashboard"
      onKeyDown={(event) => handleTuiKey(event, state, dispatch, refs, compact)}
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onPointerUp={onPointerUp}
      onPointerCancel={onPointerUp}
      onClickCapture={onClickCapture}
      onFocusCapture={() => setFocused(true)}
      onBlurCapture={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget as Node | null)) setFocused(false);
      }}
    >
      <div className="tui-chrome">
        <span className="tui-dots" aria-hidden="true">
          <i />
          <i />
          <i />
        </span>
        <span className="tui-chrome-title">
          grazing <span>—</span> <b>dashboard</b>
        </span>
        <span className="tui-chip">TUI</span>
        <span className={`tui-focus ${focused ? 'is-on' : ''}`}>
          <i />
          {focused ? labels.focus : labels.idle}
        </span>
        <div className="tui-chrome-tools">
          <button type="button" tabIndex={-1} onClick={onReset}>
            {labels.reset}
          </button>
          <button type="button" tabIndex={-1} onClick={onFull}>
            {full ? labels.close : labels.expand}
          </button>
        </div>
      </div>

      <div className="tui-logo">
        <span>grazing</span>
        {runtimeEntries.length > 0 ? (
          <div className="tui-runtime-global" aria-label={t('Runtime status')}>
            {runtimeEntries.map((entry, index) => (
              <span key={`${entry.tone}-${entry.reference}-${index}`} className={`tui-runtime-global-entry is-${entry.tone}`}>
                {index > 0 ? <em> · </em> : null}
                <b>{entry.prefix}</b>
                {entry.reference ? <> {entry.reference}</> : null}
              </span>
            ))}
          </div>
        ) : null}
        {state.update.installed ? (
          <button
            type="button"
            tabIndex={-1}
            className="tui-update-notice is-ok"
            onClick={() => dispatch({ type: 'runCommand', command: { kind: 'upgrade' } })}
          >
            {tuiTr(language, '✓ Updated to v{version} · restart grazing', { version: state.update.installed })}
          </button>
        ) : state.update.available ? (
          <button
            type="button"
            tabIndex={-1}
            className="tui-update-notice"
            onClick={() => dispatch({ type: 'runCommand', command: { kind: 'upgrade' } })}
          >
            {tuiTr(language, '↑ v{version} available · u Upgrade', { version: state.update.latest })}
          </button>
        ) : null}
      </div>

      <div className="tui-body">
        <Sidebar state={state} dispatch={dispatch} onContext={onContext} />
        <div className="tui-main">
          {compact || !state.sidebar ? (
            <div className="tui-mobile-bar">
              <button type="button" tabIndex={-1} onClick={() => dispatch({ type: 'openPalette' })}>
                ☰ {workspace?.reference ?? t('Workspaces')}
              </button>
              <span>
                {workspace
                  ? workspace.projects.length === 1
                    ? tuiTr(language, '1 project', { count: 1 })
                    : tuiTr(language, '{count} projects', { count: workspace.projects.length })
                  : ''}
              </span>
            </div>
          ) : null}
          <TuiTabs state={state} dispatch={dispatch} />
          {state.view === 'overview' ? <Overview state={state} dispatch={dispatch} onContext={onContext} /> : null}
          {state.view === 'changes' ? <Changes state={state} dispatch={dispatch} patchRef={refs.patch} /> : null}
          {state.view === 'activity' ? <Activity state={state} activityRef={refs.activity} /> : null}
          <Footer state={state} dispatch={dispatch} activityRef={refs.activity} patchRef={refs.patch} />
        </div>
      </div>

      {state.overlays.map(renderOverlay)}

      {state.toast ? (
        <button
          type="button"
          tabIndex={-1}
          className={`tui-toast is-${state.toast.kind}`}
          onClick={() => dispatch({ type: 'dismissToast', id: state.toast?.id ?? 0 })}
        >
          <b>{toastIcon[state.toast.kind]}</b>
          <span>{state.toast.text}</span>
        </button>
      ) : null}

      {state.ended ? (
        <div className="tui-ended">
          <div className="tui-ended-card">
            <b>{t('Grazing exited')}</b>
            <span>{t('The alternate screen is restored · your workspaces are unchanged')}</span>
            <code>$ grazing</code>
            <button type="button" tabIndex={-1} className="tui-button is-accent" onClick={() => dispatch({ type: 'restart' })}>
              {t('Restart session')} <kbd>↵</kbd>
            </button>
          </div>
        </div>
      ) : null}

      {state.job && state.view !== 'activity' && top?.kind !== 'confirm' ? (
        <div className="tui-running">
          <Spinner active /> {state.job.spec.title}
        </div>
      ) : null}
    </div>
  );
}
