# grazing docs and website

The official site and documentation for grazing, built with React, TypeScript, and Vite.

## Development

```bash
npm install
npm run dev
```

## Build

```bash
npm run build
npm run preview
```

The production build is written to `dist/`. It is a static site and can be deployed to any
static host, including GitHub Pages. Asset URLs are relative, so the build also works from a
subdirectory.

## Structure

```text
src/components   page sections and shared UI
src/scenes       animated command demos
src/tui-demo     playable in-browser replica of the terminal dashboard
src/i18n         English and Chinese dictionaries
src/styles       tokens, layout, scene, and dashboard styles
public           favicon and social preview image
```

## Dashboard demo

The home page includes a playable replica of the `grazing` terminal dashboard. It uses the same
layout, keys, dialogs, and build flow as the TUI, with mock workspaces and an in-memory registry.
Nothing is written, cloned, or executed.

Click the window to capture the keyboard; `Esc` from the sidebar releases focus. The chrome can
expand the demo to the full viewport or reset the mock registry. The demo follows the site's ink
and paper themes, and every overlay, diff, job, and confirmation is rendered as DOM.
