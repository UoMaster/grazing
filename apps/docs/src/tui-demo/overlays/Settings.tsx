import type { Dispatch } from 'react';
import type { Action, TuiState } from '../types';

type Props = {
  state: TuiState;
  dispatch: Dispatch<Action>;
};

export function SettingsOverlay({ state, dispatch }: Props) {
  const zh = state.language === '简体中文';
  return (
    <div className="tui-dialog tui-settings-dialog" role="dialog" aria-label={zh ? '设置' : 'settings'}>
      <div className="tui-dialog-bar">
        <b>{zh ? '设置' : 'settings'}</b>
        <span>{zh ? '通用' : 'general'}</span>
      </div>
      <div className="tui-settings-body">
        <div className="tui-settings-section">{zh ? '通用' : 'general'}</div>
        <button
          type="button"
          tabIndex={-1}
          className="tui-settings-row is-selected"
          onClick={() => dispatch({ type: 'settingsToggle' })}
        >
          <span>▸ {zh ? '语言' : 'language'}</span>
          <em>{state.language}</em>
        </button>
        <div className="tui-build-note">
          {zh ? '修改立即生效并全局保存' : 'changes apply immediately and are saved globally'}
        </div>
        <div className="tui-build-note">
          {zh ? '保存到 ~/.grazing/settings.json · 未设置时跟随系统语言' : 'saved to ~/.grazing/settings.json · follows the system language until set'}
        </div>
      </div>
      <div className="tui-dialog-foot">
        <span>{zh ? 'j/k 移动 · 回车或空格切换 · esc 关闭' : 'j/k move · enter or space change · esc close'}</span>
        <span>{zh ? '按 s 打开设置' : 'press s for settings'}</span>
      </div>
    </div>
  );
}
