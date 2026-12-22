# Windows installer palette theme design (2026-12-22)

## Intent

Make the per-user Windows installer read as Ammolite at first glance by carrying the app's warm paper palette into the NSIS chrome, while leaving the standard NSIS pages and install behavior intact.

## Goals

- Use the app light palette: warm paper background `#F2EDE4`, ink text `#1E1C18`, cream surface `#FAF7F0`, hairline `#D8D0C2`, and signal orange `#C94518`, with optional small moss `#586B54` detail.
- Apply `MUI_BGCOLOR` and `MUI_TEXTCOLOR` to the header, Welcome, and Finish areas of both installer and uninstaller.
- Ship two small palette bitmaps used by installer and uninstaller: a 150x57 header strip and a 164x314 Welcome/Finish panel.
- Keep all existing installer behavior: per-user install path, GPL license page, components page with default-on desktop shortcut, running-app Retry/Cancel guard, silent-mode behavior, Start menu and desktop shortcuts, icon resources, registry values, and preserved `%APPDATA%\ammolite` data.

## Non-goals

- Theming native Windows controls (buttons, checkboxes, tree/list controls, license text box, directory picker, progress bar, title bar).
- A dark-palette installer variant, runtime light/dark switching, custom fonts, animations, or custom UI dialog resources.
- Changing the published `v0.4.1` release, workflow, tag, or site.

## Approaches considered

- **A. Palette MUI2 plus two bitmaps (picked):** use MUI2 color defines and two small BMPs; low change and a visible warm-paper/orange identity. Native controls stay Windows-styled, and only the header, Welcome, and Finish chrome carry the palette.
- **B. Colors only, no bitmaps:** only the MUI background and text colors change, while the default NSIS blue/white wizard and header artwork stay. Less code, but the default blue remains the dominant visual.
- **C. Full custom pages with nsDialogs:** theme every surface by rebuilding the license, directory, components, progress, and uninstall pages. Most consistent, but a large and fragile rewrite of working installer behavior; not justified for an installer.

## Asset design

- `packaging/windows/header.bmp` (150x57, 24-bit BMP): warm paper background, a 1 px hairline at the bottom, the Ammolite icon at the left, and a small orange accent mark.
- `packaging/windows/welcome.bmp` (164x314, 24-bit BMP): warm paper background, a cream surface panel with a 1 px hairline border, the Ammolite icon, an orange dial-inspired arc with block ticks, and a small moss accent square. No gradients, shadows, or transparency.
- Assets are generated once from `icon.ico` and committed as static BMPs; the installer build keeps only NSIS and Rust dependencies.

## NSIS changes

- Define the palette and image paths in `packaging/windows/ammolite.nsi`, with default relative paths and overridable defines for the build script.
- Set `MUI_BGCOLOR`, `MUI_TEXTCOLOR`, `MUI_HEADERIMAGE`, `MUI_HEADERIMAGE_BITMAP`, `MUI_HEADERIMAGE_UNBITMAP`, `MUI_WELCOMEFINISHPAGE_BITMAP`, and `MUI_UNWELCOMEFINISHPAGE_BITMAP`.
- Pass the two bitmap paths from `packaging/windows/build-installer.sh` alongside the existing icon and license defines.

## Verification and constraints

- Local only: no push, tag, release, workflow dispatch, or deploy. Preserve the user's existing `docs/screenshots/` changes and keep `U+2014` out of changed files.
- Compile with the temporary local NSIS 3.10 under Wine and inspect the resulting installer and installed uninstaller for the expected pages and icon resources.
- Re-run the isolated Wine silent install/uninstall checks, plus a visual check of the generated bitmaps and, if capture works under the local display, the installer window.
- Record results in `docs/verification.md` and update `docs/superpowers/plans/` with the executed checklist.
