# SearchAnything website

The project website for SearchAnything. It is a static Vite and React site with no runtime dependencies beyond React.

## Run

```bash
npm install
npm run dev
```

## Build

```bash
npm run build
npm run preview
```

The output is in `dist` and uses relative asset paths, so it can be served from any folder or from GitHub Pages.

## Ko-fi link

The support button appears when a Ko-fi URL is configured. Set it in one of two ways:

- Edit `kofiUrl` in `src/config.js`.
- Build with an environment variable: `VITE_KOFI_URL=https://ko-fi.com/yourname npm run build`.

For GitHub Pages deployment, add a repository variable named `KOFI_URL`.

## Deploy

Push to the default branch with GitHub Pages set to the GitHub Actions source, and `.github/workflows/pages.yml` publishes `website/dist`. Any static host works as well.

## Structure

```
src/config.js        links and project constants
src/data/            themes, plugin manifests, sample index
src/lib/search.js    ranking and filtering that mirror the app
src/components/      page sections and the interactive app window
src/styles.css       design system and layout
```
