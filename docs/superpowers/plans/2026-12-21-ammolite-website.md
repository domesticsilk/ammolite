# Ammolite Website Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build and deploy a dependency-free static landing page for Ammolite at `https://domesticsilk.github.io/ammolite/` with direct Linux and Windows downloads.

**Architecture:** A self-contained `site/` directory holds `index.html`, `styles.css`, fonts, icon, Open Graph image, and copied screenshots. `scripts/check_site.py` validates the page with the Python standard library and runs in `.github/workflows/pages.yml` before GitHub Pages deploys `site/`.

**Tech Stack:** HTML5, CSS, local WOFF2 fonts, Python 3 standard library checker, GitHub Actions Pages.

**Spec:** `docs/superpowers/specs/2026-12-21-ammolite-website-design.md`

## Global Constraints

- No JavaScript, frameworks, third-party scripts, analytics, or external font requests.
- No em dash (U+2014) in site copy, docs, or source. No pure white or black.
- Use only app palette tokens plus one derived light accent hover shade; all body pairings meet WCAG AA.
- Every image has width, height, and alt text; hero image is eager with `fetchpriority="high"`; all other screenshots use `loading="lazy"`.
- Do not touch `docs/screenshots/` or its pre-existing local edits and untracked 52 to 60 files. Stage only files created or updated by this plan.
- Commit and push the site to `feat/maia-themes` and fast-forward `main`, matching the README update flow, so Pages deploys from `main`.

## Review Focus

- Narrow viewports at 360 and 390 px: header controls stay visible, long commands and filenames wrap without page-level horizontal overflow, and tap targets stay at least 44 px.
- Tablet widths around 768 and 1024 px: grids reflow intentionally, screenshots do not collide, and text columns stay readable rather than stretching.
- Code and filename wrapping: `ammolite-windows-x86_64.exe`, `~weekdays`, and the `chmod` command never push a grid track or the page wider than its container.
- Placeholder or dead links: every nav item, footer link, download URL, and README link must resolve before deployment.
- Focus and contrast in the dark timer band and footer: focus rings, muted text, links, and captions must remain readable on dark tokens.

---

### Task 1: Site shell, assets, and validation script

**Files:**
- Create: `scripts/check_site.py`
- Create: `site/index.html`, `site/styles.css`, `site/assets/favicon.png`, `site/assets/icon-152.png`, `site/assets/og.png`, `site/assets/robots.txt`
- Create: `site/assets/fonts/` (WOFF2 files and OFL texts), `site/assets/screenshots/` (nine copied PNGs)

**Interfaces:**
- Produces: `python3 scripts/check_site.py` exits 0 only when the page passes structural, link, asset, copy, image-dimension, and CSS token checks; exits 1 with a list of failures otherwise.

- [ ] **Step 1: Create asset folders and the checker script.**
  - Copy fonts from `assets/fonts/`, convert Instrument Sans 400/500/600/700 and Spline Sans Mono 500/600 to WOFF2, keep OFL texts.
  - Copy the nine screenshots from `docs/readme/` into `site/assets/screenshots/`; generate favicon (32 px), header icon (152 px), and a 1200 x 630 Open Graph card from the official icon and fonts.
  - Checker verifies: `lang="en"`, unique title, meta description, single `h1`, header/nav/main/footer landmarks, skip link, local links/assets/anchors, HTTPS external URLs, release download URLs, every `<img>` has width/height/alt and matches PNG dimensions, hero eager/high priority, no U+2014, no `#fff`/`#000` colors, required CSS tokens and reduced-motion block, no external scripts/stylesheets/fonts, and all nine screenshots referenced.
- [ ] **Step 2: Run checker against minimal placeholder page and confirm failure.** Expected: exit 1 with missing section, link, and content checks.
- [ ] **Step 3: Build the full page and styles in Task 2, then rerun until Task 1 asset checks pass.**

### Task 2: Page content and responsive design

**Files:**
- Modify: `site/index.html`, `site/styles.css`

**Interfaces:**
- Consumes: local assets and tokens from Task 1.
- Produces: sections `#timer`, `#tasks`, `#stats`, `#details`, `#download`, semantic header/footer, and all interactive controls implemented as native links.

- [ ] **Step 1: Write `site/index.html`** with the header, hero, timer band, tasks, stats, details, download panel, footer, meta tags, and direct release download links.
- [ ] **Step 2: Write `site/styles.css`** with `@font-face`, palette tokens, typography scale, responsive grids at content-driven breakpoints, hatched screenshot mats, focus/hover/active states, and reduced-motion support.
- [ ] **Step 3: Run `python3 scripts/check_site.py` and confirm PASS.**
- [ ] **Step 4: Take headless Firefox screenshots at 1440, 1024, 768, 430, 390, and 360 px.** Inspect each for overflow, clipping, overlap, hierarchy, and dark-section contrast; fix issues and repeat.

### Task 3: Pages workflow and repository docs

**Files:**
- Create: `.github/workflows/pages.yml`
- Modify: `README.md` (website link in header and Documentation), `docs/verification.md` (website round and Anti-Slop Delivery Gate), `docs/superpowers/specs/2026-12-21-ammolite-website-design.md` status if needed

**Interfaces:**
- Produces: workflow named `Pages` triggered on `main` changes under `site/**`, `scripts/check_site.py`, and the workflow file, plus `workflow_dispatch`; runs `python3 scripts/check_site.py`, uploads `site/`, and deploys Pages.

- [ ] **Step 1: Add the Pages workflow** with `contents: read`, `pages: write`, `id-token: write`, concurrency group `pages`, and `environment: github-pages`.
- [ ] **Step 2: Update README and verification log** with website URL, local checks, responsive checks, contrast audit, and Delivery Gate PASS lines.
- [ ] **Step 3: Run final checks:** `python3 scripts/check_site.py`, em dash grep on touched files, `git diff --check`, `cargo test --locked` (unchanged app sanity), and `git status --short` to confirm owner screenshots are untouched.
- [ ] **Step 4: Commit only the website, script, workflow, spec, plan, README, and verification files.**

### Task 4: Deploy and verify live

**Files:**
- No repository file changes; GitHub Pages settings and repository Homepage.

- [ ] **Step 1: Push `feat/maia-themes` and fast-forward `main` to the website commit.**
- [ ] **Step 2: Ensure Pages is configured for workflow deployment**, then watch the `Pages` workflow on `main` complete successfully.
- [ ] **Step 3: Set repository Homepage** to `https://domesticsilk.github.io/ammolite/`.
- [ ] **Step 4: Verify the live page** returns HTTP 200, contains the expected title and release links, and both `releases/latest/download/` URLs return HTTP 200. Record deploy run ID and live URL in `docs/verification.md` if that changes the committed log, or report without an extra commit if no file changed.
