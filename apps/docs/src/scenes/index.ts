import { en } from '../i18n/en';
import { zh } from '../i18n/zh';
import { AddScene } from './AddScene';
import { CreateScene } from './CreateScene';
import { DoctorScene } from './DoctorScene';
import { ModelScene } from './ModelScene';
import { ProjectsScene } from './ProjectsScene';
import { RemoveScene } from './RemoveScene';
import { UpgradeScene } from './UpgradeScene';
import { UsageScene } from './UsageScene';
import { WsScene } from './WsScene';
import { WsRmScene } from './WsRmScene';
import type { Scene } from './types';

const createCommand =
  'grazing create checkout --dir ~/Code/apps \\\n  --project api --project web --project db \\\n  --base web=dev';

export const scenes: Scene[] = [
  {
    id: 'doctor',
    index: '01',
    title: 'doctor',
    short: { en: en.scenes.doctor.short, zh: zh.scenes.doctor.short },
    command: 'grazing doctor --dir ~/Code/apps',
    caption: { en: en.scenes.doctor.caption, zh: zh.scenes.doctor.caption },
    duration: 8800,
    Component: DoctorScene
  },
  {
    id: 'create',
    index: '02',
    title: 'create',
    short: { en: en.scenes.create.short, zh: zh.scenes.create.short },
    command: createCommand,
    caption: { en: en.scenes.create.caption, zh: zh.scenes.create.caption },
    duration: 10400,
    Component: CreateScene
  },
  {
    id: 'model',
    index: '03',
    title: 'model',
    short: { en: en.scenes.model.short, zh: zh.scenes.model.short },
    command: 'grazing model login',
    caption: { en: en.scenes.model.caption, zh: zh.scenes.model.caption },
    duration: 8200,
    Component: ModelScene
  },
  {
    id: 'add',
    index: '04',
    title: 'add',
    short: { en: en.scenes.add.short, zh: zh.scenes.add.short },
    command: 'grazing add --workspace apps/checkout --project db --base origin/main',
    caption: { en: en.scenes.add.caption, zh: zh.scenes.add.caption },
    duration: 9600,
    Component: AddScene
  },
  {
    id: 'projects',
    index: '05',
    title: 'projects',
    short: { en: en.scenes.projects.short, zh: zh.scenes.projects.short },
    command: 'grazing projects --dirty',
    caption: { en: en.scenes.projects.caption, zh: zh.scenes.projects.caption },
    duration: 10200,
    Component: ProjectsScene
  },
  {
    id: 'usage',
    index: '06',
    title: 'usage',
    short: { en: en.scenes.usage.short, zh: zh.scenes.usage.short },
    command: 'grazing usage',
    caption: { en: en.scenes.usage.caption, zh: zh.scenes.usage.caption },
    duration: 9800,
    Component: UsageScene
  },
  {
    id: 'ws',
    index: '07',
    title: 'ws',
    short: { en: en.scenes.ws.short, zh: zh.scenes.ws.short },
    command: 'grazing ws show apps/checkout',
    caption: { en: en.scenes.ws.caption, zh: zh.scenes.ws.caption },
    duration: 9600,
    Component: WsScene
  },
  {
    id: 'remove',
    index: '08',
    title: 'remove',
    short: { en: en.scenes.remove.short, zh: zh.scenes.remove.short },
    command: 'grazing remove --workspace apps/checkout --project web --yes',
    caption: { en: en.scenes.remove.caption, zh: zh.scenes.remove.caption },
    duration: 9200,
    Component: RemoveScene
  },
  {
    id: 'ws-rm',
    index: '09',
    title: 'ws rm',
    short: { en: en.scenes.wsrm.short, zh: zh.scenes.wsrm.short },
    command: 'grazing ws rm apps/checkout --yes',
    caption: { en: en.scenes.wsrm.caption, zh: zh.scenes.wsrm.caption },
    duration: 9200,
    Component: WsRmScene
  },
  {
    id: 'upgrade',
    index: '10',
    title: 'upgrade',
    short: { en: en.scenes.upgrade.short, zh: zh.scenes.upgrade.short },
    command: 'grazing upgrade',
    caption: { en: en.scenes.upgrade.caption, zh: zh.scenes.upgrade.caption },
    duration: 8600,
    Component: UpgradeScene
  }
];
