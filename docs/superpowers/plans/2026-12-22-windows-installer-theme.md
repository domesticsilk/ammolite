# Windows Installer Palette Theme Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [x]`) syntax for tracking.

**Goal:** Give the per-user Windows installer the Ammolite warm-paper and signal-orange identity without changing its pages or install behavior.

**Architecture:** Use MUI2's built-in palette and image defines, plus two static 24-bit BMP assets sized for the header (150x57) and Welcome/Finish panel (164x314). Native Windows controls stay untouched.

**Tech Stack:** NSIS 3.10 MUI2, Bash build wrapper, Python/Pillow only for one-time asset creation and verification, Wine for isolated install tests.

**Spec:** `docs/superpowers/specs/2026-12-22-windows-installer-theme-design.md`

## Global Constraints

- Local only: no push, tag, release, workflow dispatch, or deploy.
- Keep version `0.4.1`, per-user install path, existing pages, running-app guard, silent-mode behavior, shortcuts, registry values, icon resources, and preserved `%APPDATA%\ammolite`.
- Do not touch `docs/screenshots/`.
- No `U+2014` em dash in changed files.

## Review Focus

- MUI2 color values must render the intended RGB order, not swapped red/blue.
- Bitmap assets must be 24-bit RGB BMPs, not RGBA or palette-indexed, and existing icon resources must remain intact.
- Silent install and uninstall must still exit cleanly without opening the themed interactive UI.
- Uninstaller pages must use the same palette and remove both shortcuts while preserving AppData and registry cleanup.

---

### Task 1: Add palette bitmaps and apply MUI2 theme

**Files:**
- Create: `packaging/windows/header.bmp`
- Create: `packaging/windows/welcome.bmp`
- Modify: `packaging/windows/ammolite.nsi`
- Modify: `packaging/windows/build-installer.sh`

**Interfaces:**
- Consumes: `packaging/windows/icon.ico`, existing `SOURCE_LICENSE`, `SOURCE_EXE`, `OUTFILE`.
- Produces: `HEADER_BITMAP` and `WELCOME_BITMAP` NSIS defines; themed installer at `target/x86_64-pc-windows-gnu/Ammolite-Setup-0.4.1.exe`.

- [x] **Step 1: Add failing asset checks**

Run a Python check expecting both files to exist, have exact sizes (150x57 and 164x314) and `RGB` mode, contain `#F2EDE4` background at (0, 0), and contain orange pixels. Expected: fail because the two assets do not exist yet.

- [x] **Step 2: Generate the two static palette bitmaps with Pillow**

Create `packaging/windows/header.bmp` at 150x57 RGB and `packaging/windows/welcome.bmp` at 164x314 RGB using `#F2EDE4` background, `#FAF7F0` surface panel, `#D8D0C2` hairlines, `#C94518` orange accent, `#586B54` moss detail, and the app icon from `packaging/windows/icon.ico`. Keep geometry flat with no gradients, shadows, or transparency. Inspect both converted previews before accepting.

- [x] **Step 3: Run the asset checks to verify they pass**

- [x] **Step 4: Wire the bitmaps and palette into `packaging/windows/ammolite.nsi`**

Add overridable defaults:
- `HEADER_BITMAP` = `header.bmp`
- `WELCOME_BITMAP` = `welcome.bmp`

Before the pages, add MUI2 defines:
- `MUI_BGCOLOR "F2EDE4"`
- `MUI_TEXTCOLOR "1E1C18"`
- `MUI_HEADERIMAGE`
- `MUI_HEADERIMAGE_BITMAP "${HEADER_BITMAP}"`
- `MUI_HEADERIMAGE_UNBITMAP "${HEADER_BITMAP}"`
- `MUI_WELCOMEFINISHPAGE_BITMAP "${WELCOME_BITMAP}"`
- `MUI_UNWELCOMEFINISHPAGE_BITMAP "${WELCOME_BITMAP}"`

- [x] **Step 5: Pass the bitmap paths from `packaging/windows/build-installer.sh`**

Add `-DHEADER_BITMAP=${root}/packaging/windows/header.bmp` and `-DWELCOME_BITMAP=${root}/packaging/windows/welcome.bmp` to the `makensis` invocation.

- [x] **Step 6: Run asset, compile, and Wine behavior checks**

Run the Python asset check, then:
`MAKENSIS=/tmp/opencode/makensis-wine ./packaging/windows/build-installer.sh`
Expected: MakeNSIS exits 0 with 6 install pages, 2 sections (1 required), and produces the installer PE.

Run `/tmp/opencode/verify_installer.sh target/x86_64-pc-windows-gnu/Ammolite-Setup-0.4.1.exe /tmp/opencode/wine-ammolite-test`.
Expected: 18 passed, 0 failed (files, LICENSE, shortcuts, registry, icon resources, AppData preservation, uninstall cleanup). Also verify both setup and installed uninstaller icon resources match all seven `icon.ico` sizes.

- [x] **Step 7: Inspect the committed assets visually and check no behavior regression**

Open PNG previews of both BMPs and confirm warm paper, ink contrast, orange accent, and icon legibility. Attempt an interactive Wine screenshot of the welcome page; if local display capture cannot read the window, record it as not verified.

- [x] **Step 8: Commit Task 1 locally**

```bash
git add packaging/windows/ammolite.nsi packaging/windows/build-installer.sh packaging/windows/header.bmp packaging/windows/welcome.bmp docs/superpowers/specs/2026-12-22-windows-installer-theme-design.md docs/superpowers/plans/2026-12-22-windows-installer-theme.md
git commit -m "feat(windows): theme installer with app palette"
```

---

### Task 2: Record local verification and finish

**Files:**
- Modify: `docs/verification.md`

- [ ] **Step 1: Add the theme round results to `docs/verification.md`**

Record the asset paths, dimensions, MUI2 defines, build result, Wine silent install/uninstall results, icon resource check, visual check status, and any skipped interactive display check. Note that native Windows controls keep the system style.

- [ ] **Step 2: Run final local checks**

Run:
- `cargo test --locked` (expect 280 passed)
- `python3 scripts/check_site.py` (expect PASS)
- `git diff --check`
- em-dash grep over changed files
- `git status --short` confirming `docs/screenshots/` untouched by the commit

- [ ] **Step 3: Commit Task 2 locally**

```bash
git add docs/verification.md
git commit -m "docs: record installer palette theme checks"
```
