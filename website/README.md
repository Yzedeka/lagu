# Lagu website

Marketing site for **Lagu Music Player r1.0**, a lightweight, local-first
desktop music player. Built with Vite + React + TypeScript and deployed as a
static site on **Cloudflare Pages**.

## Stack

- **Vite + React + TypeScript**
- Reuses the app's updated branding: the colour note mark (`note-color.png`)
  in the header/footer, white wordmark (`lagu-wordmark.png`), gradient app
  icon/favicon (`Branding/lagu-icon.png`), the `mesh-gradient.webp` hero
  backdrop (optimised from `Branding/mesh-gradient.png`) and `og-image.png`
  social card (from `Branding/lagu-frame.png`), plus the Inter typeface and
  Material Symbols icon font.
- **Docs are rendered from `../docs`**: the same Markdown as the repository, so
  the site and the docs never drift apart.
- **Screenshots** in `public/screenshots/` are real 2560 × 1440 captures from
  the r1.0 app.

## Routes

The site is a single static page with a small hash router:

| Route | Page |
| --- | --- |
| `#/` | Home: hero, image tour, features, shortcuts, download CTA, FAQ |
| `#/download` | Download page with platform cards marked "coming soon" (no installers yet) |
| `#/linux` | Same as `#/download` |
| `#/docs` | Documentation (rendered from `../docs`) |

## Develop

```bash
npm install
npm run dev        # http://localhost:5173 (or --port 5174 if the app dev server is running)
npm run build      # static site into dist/
npm run typecheck  # TypeScript check
```

## Deploy to Cloudflare Pages

Build command `npm run build`, output directory `dist`. No Pages Functions or
bindings are required. The site is fully static.

## Structure

```
index.html
public/
  favicon.png           gradient app icon
  og-image.png          social card from Branding/lagu-frame.png
  screenshots/          2560 × 1440 captures from the r1.0 app
src/
  App.tsx               hash routes (home / download / docs)
  releases.ts           app name and version label (r1.0)
  config.ts             repo, sponsor and OS helpers
  styles.css            site design system
  icons/                Material Symbols wrappers
  assets/               colour note mark, wordmark, mesh-gradient backdrop
  components/
    Nav.tsx             sticky header with the brand centred
    Hero.tsx            headline, download CTA, Now Playing capture
    Showcase.tsx        auto-advancing tour of real app screenshots
    Features.tsx        feature grid
    Shortcuts.tsx       default keybindings + fixed controls
    DownloadCta.tsx     closing "coming soon" call-to-action
    Faq.tsx             frequently asked questions
    Downloads.tsx       download page (buttons held for r1.0)
    Docs.tsx            Markdown documentation reader
    Footer.tsx          brand, links and version
  lib/                  router, docs loader, markdown renderer, scroll helper
```
