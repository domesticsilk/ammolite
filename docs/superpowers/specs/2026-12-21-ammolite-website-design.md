# Ammolite website design

Date: 2026-12-21
Status: implemented; live deployment verified in docs/verification.md
Branch: `feat/maia-themes`

## Why

Ammolite has a complete README, release binaries, and an About section, but no public landing page. A small official site gives the project a clear home, puts Linux and Windows downloads one click away, and gives the GitHub About section a real Homepage URL. The site is a storefront for the desktop app, not a second product.

## Goals

- Publish a single static page at `https://domesticsilk.github.io/ammolite/`.
- Present the app through real screenshots from the 0.4.0 build, the official icon, and factual copy taken from the README and reference.
- Offer direct downloads for `ammolite-linux-x86_64` and `ammolite-windows-x86_64.exe` through the latest GitHub release URLs.
- Keep the page fast, accessible, responsive, dependency-free, and consistent with the warm-paper identity in `DESIGN.md`.
- Deploy from `main` with GitHub Actions Pages and set the live URL as the repository Homepage.

## Non-goals

- No app code, binary, saved-state, or release changes.
- No blog, multi-page docs, search, account system, analytics, contact form, newsletter, or framework.
- No JavaScript. The page works with HTML and CSS only.
- No new logo, mascot, illustration, testimonial, user count, benchmark, or performance claim.
- No changes to `docs/screenshots/`, including the owner's local edits and untracked theme-picker files.

## Approaches considered

1. **Static HTML and CSS in `site/`, deployed with GitHub Actions Pages (chosen).** No build step, no dependencies, fast, easy to keep in sync with the README, and every asset is local. A small Python checker runs in the Pages workflow to catch broken links, missing assets, or copy regressions.
2. **Astro or Vite.** Better if the project later needs a blog or multi-page docs, but adds Node tooling and maintenance for one page.
3. **README and release page only.** Zero cost, but no direct download landing page and no Homepage URL for the About section.

## Design Read and direction

Reading this as: a product landing and download page for Linux and Windows desktop users, in Ammolite's warm-paper instrument language, dial ENERGY 2 / RHYTHM 2 / MOTION 2.

- **Palette:** the app's light tokens on the page (`bg #F2EDE4`, `surface #FAF7F0`, `ink #1E1C18`, `ink_muted #6B6558`, `line #D8D0C2`, `accent #C94518`, `on_accent #FFF9F0`, `rest #586B54`) and dark tokens for one dim-room timer band and the footer (`bg #171512`, `surface #211E19`, `ink #F2ECDF`, `ink_muted #A79E8E`, `line #35302A`, `accent #E26A36`). One derived hover shade of the light accent is allowed for the primary button; all text pairings are checked for WCAG AA.
- **Typography:** the app's bundled Instrument Sans for headings, prose, and controls; Spline Sans Mono for clocks, filenames, syntax tokens, and the short uppercase section labels that open with an 8 px accent mark (the app's mono voice for small markers). Both are copied from `assets/fonts/` and converted to WOFF2 with their OFL license texts. No third-party font requests.
- **Layout:** a 1180 px editorial grid on warm paper, with an asymmetric two-column hero, a dim-room timer band, a task section with a hairline syntax ledger, a stats section with two tall screenshots, a details section with theme, Focus, and mini screenshots, a download panel, and a compact dark footer. Sections vary composition while the grid, spacing scale, and 2 px corners stay consistent.
- **Screenshots as the only product imagery:** the hero uses `main-wide.png` (with `main-light.png` on narrow screens); the timer band uses `dark-running.png`; tasks uses `main-light.png` and `task-details.png`; stats uses `stats-light.png` and `stats-charts.png`; details uses `theme-picker.png`, `focus-light.png`, and `mini-dark.png`. Every image has intrinsic width and height, descriptive alt text, and lazy loading except the hero. The hero's 1000 / 760 and 700 px 430 / 760 aspect ratios are reserved in CSS so the portrait swap does not shift layout while loading.
- **Identity motif:** the app's 1 px diagonal hatch at 5 px spacing over `line` becomes a flat offset mat behind screenshots, anchoring each frame without shadows. No color gradients, glows, glass, or background grids; the only gradient is this 1 px hatch.
- **Accent discipline:** signal orange is reserved for primary download buttons, the 8 px mark before each section label, and focus rings; links use ink and underlines. The moss token is not spread across the page.
- **Motion:** hover and press transitions of 120 ms and 80 ms, with focus rings appearing immediately; smooth anchor scrolling only under `prefers-reduced-motion: no-preference`, and every transition disabled under reduced motion. No entrance animations, scroll reveals, floats, or loops.
- **Theme:** fixed warm-paper page with one dark band and a dark footer, chosen because warm paper is the primary brand ground and the dark band mirrors the app's dim-room theme. No theme toggle.
- **Copy voice:** plain, specific, and factual. No em dash, no buzzwords, no fake numbers, no generic CTAs. Primary CTAs name the platform: `Download for Linux` and `Download for Windows`.

## Page structure

1. **Header:** icon and wordmark, section nav (`Timer`, `Tasks`, `Stats`, `Details`), `GitHub` external link, and a compact `Download` button. On narrow screens the section links collapse; brand, GitHub, and Download stay visible without a hamburger.
2. **Hero:** `A quiet timer for deep work.` with a factual lead, two direct download buttons, GPL note, and the wide screenshot on a hatched mat.
3. **Timer band (dark):** `Sixty blocks. Three ways to work.` with Pomodoro, Flowtime, and Countdown descriptions and the dark running screenshot.
4. **Tasks:** `Tasks live beside the timer.` with a hairline syntax ledger for `#tag`, `t1.5h`, `@tomorrow`, `~weekdays`, and `!09:30`, plus the light Main and Task details screenshots.
5. **Stats:** `Your focus, accounted for.` with four factual notes and the two Stats screenshots.
6. **Details:** `Calm on the eyes, small on the desk.` with the theme picker, Focus view, and mini mode screenshots.
7. **Download:** two platform panels with direct latest-release links, filenames, concise run notes, and links to releases, build instructions, and the README.
8. **Footer (dark):** brand line, project and documentation links, license note.

## Technical design

- Files: `site/index.html`, `site/styles.css`, `site/assets/favicon.png`, `site/assets/icon-152.png`, `site/assets/og.png`, `site/assets/fonts/*.woff2` and OFL texts, `site/assets/screenshots/*.png`, `scripts/check_site.py`, `.github/workflows/pages.yml`.
- All internal URLs are relative so the site works at `/ammolite/` or any future custom domain. Canonical and Open Graph URLs use the GitHub Pages address for now.
- Download links: `https://github.com/domesticsilk/ammolite/releases/latest/download/ammolite-linux-x86_64` and `.../ammolite-windows-x86_64.exe`; both were verified to return HTTP 200.
- Deployment: `.github/workflows/pages.yml` runs on pushes to `main` touching `site/**`, `scripts/check_site.py`, or the workflow, and on manual dispatch. It runs `python3 scripts/check_site.py`, uploads `site/` with `actions/upload-pages-artifact`, and deploys with `actions/deploy-pages` using `pages: write` and `id-token: write`.
- Repository setup after the first successful deploy: enable Pages with workflow build type, set Homepage to `https://domesticsilk.github.io/ammolite/`, and add a Website link to `README.md`.

## Verification

- `python3 scripts/check_site.py`: valid document basics, one h1, landmarks, local anchors and assets resolve, image dimensions match real PNG sizes, external URLs are HTTPS, exact release asset URLs, no U+2014, no pure white or black, required tokens and reduced-motion CSS present, all screenshots used, and no forbidden external scripts or styles.
- Headless Firefox screenshots at 1440, 1024, 768, 430, 390, and 360 px widths; check composition, tap targets, wrapping, and no horizontal overflow.
- Contrast check for every text/background pair in light, dark, footer, buttons, focus rings, and badges.
- GitHub Actions Pages run on `main` completes green; live page returns HTTP 200 and contains the release links.
- Anti-Slop Delivery Gate recorded in `docs/verification.md` with evidence for all four blocks.
- Not verified: real mobile devices, Safari, screen-reader output, custom domain or CDN behavior, and field Core Web Vitals.
