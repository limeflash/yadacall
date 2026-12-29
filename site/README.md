# YadaCall site

Astro static site for GitHub Pages: RU landing (`/`), EN landing (`/en/`), privacy policy (`/privacy/`, `/en/privacy/`), 404.

```sh
pnpm install
pnpm dev        # http://localhost:4321/yadacall/
pnpm build      # -> dist/
pnpm check      # astro check
```

- Address: `src/lib/site.ts` (`SITE`, `BASE`). A custom domain later = change those two constants.
- Copy: `src/lib/i18n.ts` (landing) and `src/lib/strings.ts` (SEO, privacy policy).
- Landing: `src/components/landing/` is one component per section, `src/scripts/landing/` is one module per animation. `main.ts` runs them from a single `requestAnimationFrame` loop, each module skips its work while its section is off screen.
- Cat: `src/assets/cat-turn.webp` holds 17 × 5 head positions, `src/scripts/landing/cat-eyes.ts` holds the eyes for each of them.
- App window: `public/demo/` is the clickable prototype exported from the design together with its runtime. It loads in an iframe when the visitor gets close to it and takes nothing from other servers.
- Release version and download links come from the GitHub API at build time (`GITHUB_TOKEN` is used if set, any failure falls back to `releases/latest`) and are refreshed in the browser (`src/scripts/downloads.ts`).
