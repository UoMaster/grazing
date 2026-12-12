export const INSTALL_COMMAND = 'curl -fsSL https://uomaster.github.io/grazing/install.sh | sh';

export const INSTALL_COMMAND_WINDOWS =
  'powershell -ExecutionPolicy Bypass -c "irm https://uomaster.github.io/grazing/install.ps1 | iex"';

export type InstallOption = {
  label: string;
  command: string;
  prompt: string;
};

export const INSTALL_OPTIONS: InstallOption[] = [
  { label: 'macOS / Linux', command: INSTALL_COMMAND, prompt: '$' },
  { label: 'Windows', command: INSTALL_COMMAND_WINDOWS, prompt: 'PS>' },
];
