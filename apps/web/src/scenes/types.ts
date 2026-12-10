import type { ComponentType } from 'react';

export type SceneProps = {
  active: boolean;
  playKey: number;
};

export type Localized = {
  en: string;
  zh: string;
};

export type Scene = {
  id: string;
  index: string;
  title: string;
  short: Localized;
  command: string;
  caption: Localized;
  duration: number;
  Component: ComponentType<SceneProps>;
};
