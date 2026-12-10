import { type CSSProperties, type KeyboardEvent, useEffect, useRef, useState } from 'react';
import { useInView } from '../hooks/useInView';
import { useI18n } from '../i18n';
import { useReducedMotion } from '../hooks/useReducedMotion';
import { scenes } from '../scenes';
import { FlagText } from './FlagText';
import { ChevronLeft, ChevronRight, ReplayIcon } from './Icons';
import { TypedCommand } from './TypedCommand';

const count = scenes.length;

export function Commands() {
  const { t, language } = useI18n();
  const { ref: sectionRef, inView } = useInView<HTMLElement>({ threshold: 0.12, rootMargin: '0px 0px -12% 0px' });
  const reduced = useReducedMotion();
  const listRef = useRef<HTMLDivElement>(null);
  const [active, setActive] = useState(0);
  const [playKey, setPlayKey] = useState(0);
  const [autoplay, setAutoplay] = useState(true);
  const [paused, setPaused] = useState(false);
  const scene = scenes[active];

  const select = (index: number) => {
    const next = (index + count) % count;
    setActive(next);
    setPlayKey((value) => value + 1);
  };

  useEffect(() => {
    if (!autoplay || paused || !inView || reduced) return;
    const timer = window.setTimeout(() => {
      setActive((index) => (index + 1) % count);
      setPlayKey((value) => value + 1);
    }, scene.duration);
    return () => clearTimeout(timer);
  }, [active, autoplay, paused, inView, reduced, scene.duration, playKey]);

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const keys = ['ArrowDown', 'ArrowRight', 'ArrowUp', 'ArrowLeft', 'Home', 'End'];
    if (!keys.includes(event.key)) return;
    event.preventDefault();
    const next =
      event.key === 'Home'
        ? 0
        : event.key === 'End'
          ? count - 1
          : event.key === 'ArrowDown' || event.key === 'ArrowRight'
            ? active + 1
            : active - 1;
    select(next);
    requestAnimationFrame(() => {
      const buttons = listRef.current?.querySelectorAll<HTMLButtonElement>('[role="tab"]');
      buttons?.[(next + count) % count]?.focus();
    });
  };

  return (
    <section className={`section commands ${inView ? 'is-in' : ''}`} id="commands" ref={sectionRef}>
      <div className="container">
        <div className="section-head reveal">
          <div className="label">{t.commands.label}</div>
          <h2>
            {t.commands.title}
            <br />
            <span className="accent">{t.commands.titleAccent}</span>
          </h2>
          <p>
            {t.commands.bodyBefore}
            <code>{t.commands.bodyCode}</code>
            {t.commands.bodyAfter}
          </p>
        </div>

        <div
          className="explorer reveal"
          style={{ '--i': 1 } as CSSProperties}
          onPointerEnter={() => setPaused(true)}
          onPointerLeave={() => setPaused(false)}
        >
          <div
            className="cmd-list"
            role="tablist"
            aria-label={t.commands.tablist}
            aria-orientation="vertical"
            onKeyDown={onKeyDown}
            ref={listRef}
          >
            {scenes.map((item, index) => (
              <button
                key={item.id}
                type="button"
                className={`cmd-item ${index === active ? 'is-active' : ''}`}
                role="tab"
                aria-selected={index === active}
                aria-controls={`panel-${item.id}`}
                id={`tab-${item.id}`}
                tabIndex={index === active ? 0 : -1}
                onClick={() => select(index)}
              >
                <span className="cmd-index">{item.index}</span>
                <span className="cmd-body">
                  <b>{item.title}</b>
                  <small>{item.short[language]}</small>
                </span>
                <span className="cmd-arrow" aria-hidden="true">
                  →
                </span>
              </button>
            ))}
          </div>

          <div className="cmd-stage" role="tabpanel" id={`panel-${scene.id}`} aria-labelledby={`tab-${scene.id}`}>
            <div className="cmd-stage-bar">
              <span className="dots" aria-hidden="true">
                <i />
                <i />
                <i />
              </span>
              <span className="cmd-stage-title">
                grazing — <b>{scene.title}</b>
              </span>
              <div className="cmd-stage-tools">
                <span className="cmd-counter">
                  {scene.index} / {String(count).padStart(2, '0')}
                </span>
                <button type="button" className="icon-btn" aria-label={t.common.previous} onClick={() => select(active - 1)}>
                  <ChevronLeft />
                </button>
                <button type="button" className="icon-btn" aria-label={t.common.next} onClick={() => select(active + 1)}>
                  <ChevronRight />
                </button>
                <button
                  type="button"
                  className={`autoplay ${autoplay ? 'is-on' : ''}`}
                  aria-pressed={autoplay}
                  aria-label={autoplay ? t.common.autoplayOn : t.common.autoplayOff}
                  onClick={() => setAutoplay((value) => !value)}
                >
                  <span className="autoplay-dot" />
                  {t.commands.auto}
                </button>
              </div>
            </div>

            <div className="cmd-command">
              <span className="prompt" aria-hidden="true">
                $
              </span>
              <TypedCommand text={scene.command} playKey={playKey} active={inView} />
            </div>

            <div className="cmd-canvas">
              <scene.Component active={inView} playKey={playKey} />
            </div>

            <div className="cmd-bottom">
              <p className="cmd-caption">
                <FlagText text={scene.caption[language]} />
              </p>
              <button type="button" className="replay" onClick={() => setPlayKey((value) => value + 1)}>
                <ReplayIcon /> {t.common.replay}
              </button>
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}
