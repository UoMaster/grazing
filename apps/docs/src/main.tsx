import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import '@fontsource-variable/archivo/wdth.css';
import '@fontsource-variable/inter';
import '@fontsource-variable/jetbrains-mono';
import './styles/tokens.css';
import './styles/base.css';
import './styles/controls.css';
import './styles/nav.css';
import './styles/layout.css';
import './styles/hero.css';
import './styles/commands.css';
import './styles/naming.css';
import './styles/problem.css';
import './styles/features.css';
import './styles/core.css';
import './styles/workspace.css';
import './styles/agents.css';
import './styles/quickstart.css';
import './styles/end.css';
import './styles/scenes-base.css';
import './styles/scenes-create.css';
import './styles/scenes-model.css';
import './styles/scenes-projects.css';
import './styles/scenes-usage.css';
import './styles/scenes-remove.css';
import './styles/tui-section.css';
import './styles/tui-window.css';
import './styles/tui-themes.css';
import './styles/tui-main.css';
import './styles/tui-overview.css';
import './styles/tui-changes.css';
import './styles/tui-activity.css';
import './styles/tui-overlays.css';
import './styles/tui-dialogs.css';
import './styles/tui-runtime.css';
import './styles/runtime-section.css';
import './styles/tui-build.css';
import './styles/tui-responsive.css';
import './styles/responsive.css';
import './styles/responsive-sections.css';
import App from './App';
import { I18nProvider } from './i18n';

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <I18nProvider>
      <App />
    </I18nProvider>
  </StrictMode>
);
