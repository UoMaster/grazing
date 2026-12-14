export const TUI_THEMES = [
  'grazing',
  'catppuccin',
  'catppuccin-latte',
  'terminal',
  'tokyo-night',
  'tokyo-night-day',
  'dracula',
  'nord',
  'gruvbox',
  'gruvbox-light',
  'one-dark',
  'one-light',
  'solarized',
  'solarized-light',
  'kanagawa',
  'kanagawa-lotus',
  'rose-pine',
  'rose-pine-dawn',
  'vesper'
] as const;

export type TuiTheme = (typeof TUI_THEMES)[number];

export function themeIndex(theme: string): number {
  const index = TUI_THEMES.indexOf(theme as TuiTheme);
  return index < 0 ? 0 : index;
}

export function themeAt(index: number): TuiTheme {
  return TUI_THEMES[Math.min(Math.max(index, 0), TUI_THEMES.length - 1)];
}

export const THEME_SWATCHES = {
  grazing: { accent: '#a8d98b', green: '#9ad98b', mauve: '#c9a7f5' },
  catppuccin: { accent: '#89b4fa', green: '#a6e3a1', mauve: '#cba6f7' },
  'catppuccin-latte': { accent: '#1e66f5', green: '#40a02b', mauve: '#8839ef' },
  terminal: { accent: '#8bb8ff', green: '#6fe08d', mauve: '#c7a6ff' },
  'tokyo-night': { accent: '#7aa2f7', green: '#9ece6a', mauve: '#bb9af7' },
  'tokyo-night-day': { accent: '#2e7de9', green: '#587539', mauve: '#7847bd' },
  dracula: { accent: '#bd93f9', green: '#50fa7b', mauve: '#ff79c6' },
  nord: { accent: '#88c0d0', green: '#a3be8c', mauve: '#b48ead' },
  gruvbox: { accent: '#d79921', green: '#b8bb26', mauve: '#d3869b' },
  'gruvbox-light': { accent: '#076678', green: '#79740e', mauve: '#8f3f71' },
  'one-dark': { accent: '#61afef', green: '#98c379', mauve: '#c678dd' },
  'one-light': { accent: '#4078f2', green: '#50a14f', mauve: '#a626a4' },
  solarized: { accent: '#268bd2', green: '#859900', mauve: '#d33682' },
  'solarized-light': { accent: '#268bd2', green: '#859900', mauve: '#d33682' },
  kanagawa: { accent: '#7e9cd8', green: '#76946a', mauve: '#957fb8' },
  'kanagawa-lotus': { accent: '#4d699b', green: '#6f894e', mauve: '#624c83' },
  'rose-pine': { accent: '#c4a7e7', green: '#31748f', mauve: '#c4a7e7' },
  'rose-pine-dawn': { accent: '#907aa9', green: '#286983', mauve: '#907aa9' },
  vesper: { accent: '#ffc799', green: '#99ffe4', mauve: '#ffd1a8' }
} as const;
