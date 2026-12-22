# Windows Installer Polish Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [x]`) syntax for tracking.

**Goal:** Upgrade the per-user Windows NSIS installer with a license page, optional desktop shortcut, branded installer/uninstaller icons, and a running-app Retry/Cancel guard, verified locally under Wine.

**Architecture:** All changes stay in `packaging/windows/ammolite.nsi` plus local verification notes. MUI2 pages and sections handle the UI and shortcuts; a shared NSIS function runs a built-in `tasklist` check through `nsExec` before install and uninstall; existing registry keys, install path, and `%APPDATA%\ammolite` data behavior remain unchanged.

**Tech Stack:** NSIS 3 (Unicode, MUI2, built-in nsExec plugin), Wine, x86_64-pc-windows-gnu Rust target, existing `packaging/windows/icon.ico` and `LICENSE`.

**Spec:** `docs/superpowers/specs/2026-12-22-windows-installer-polish-design.md`

## Global Constraints

- No push, tag, release, workflow dispatch, or site deploy. All work stays local.
- Keep the installer per-user with `RequestExecutionLevel user` and `InstallDir "$LOCALAPPDATA\Programs\Ammolite"`.
- Keep existing install directory, registry keys, executable names, and `%APPDATA%\ammolite` data after uninstall.
- No new NSIS plugins; only built-in `nsExec` and Windows `tasklist`/`findstr`.
- Keep English UI, NSIS Unicode mode, and the existing `ammolite.ico` installed for shortcuts.
- Never modify local `docs/screenshots/` changes or untracked screenshots.

## Review Focus

- A user closes Ammolite after the first Retry/Cancel prompt: the repeated check must detect the process is gone and continue instead of looping forever.
- A user chooses Cancel at the prompt: install or uninstall must stop before overwriting or deleting files.
- Silent installs and uninstalls (`/S`): the running-app prompt must not block automation.
- Upgrade over an existing install: old shortcuts and files are replaced, and user data in `%APPDATA%\ammolite` is preserved.
- Uninstall after installing without the desktop shortcut: deleting a missing desktop shortcut is a no-op and the install directory still removes cleanly.

---

### Task 1: Upgrade NSIS installer script

**Files:**
- Modify: `packaging/windows/ammolite.nsi`
- Test: local NSIS compile plus isolated Wine install/uninstall

**Interfaces:**
- Consumes: existing defines `APP_VERSION`, `APP_VERSION_QUAD`, `SOURCE_EXE`, `SOURCE_LICENSE`, `ICON`, `OUTFILE`, and registry key `APP_KEY`.
- Produces: MUI pages Welcome, License, Directory, Components, Instfiles, Finish; sections `SecMain` (required) and `SecDesktop` (optional, selected by default); function `CheckAmmoliteClosed`.

- [x] **Step 1: Confirm the license page and existing executable icons**

MUI2 already sets `Icon` and `UninstallIcon` from `MUI_ICON` and `MUI_UNICON`; leave those defines untouched and verify both setup and uninstaller resources contain all seven `icon.ico` sizes. Insert `!insertmacro MUI_PAGE_LICENSE "${SOURCE_LICENSE}"` after `MUI_PAGE_WELCOME` and before `MUI_PAGE_DIRECTORY`.

- [x] **Step 2: Add the Components page and optional desktop shortcut section**

Insert `!insertmacro MUI_PAGE_COMPONENTS` after `MUI_PAGE_DIRECTORY`. Add a `Section "Desktop shortcut" SecDesktop` that calls `SetShellVarContext current`, creates `$DESKTOP\Ammolite.lnk` with target `$INSTDIR\ammolite.exe`, icon `$INSTDIR\ammolite.ico`, and index `0`. Keep `SecMain` required with `SectionIn RO` and keep the existing Start menu shortcut.

- [x] **Step 3: Add the running-app guard**

Add `Function CheckAmmoliteClosed` that returns immediately with `IfSilent check_done`, runs:

```nsis
nsExec::ExecToStack 'cmd /c tasklist /FI "IMAGENAME eq ammolite.exe" /NH | findstr /I /C:"ammolite.exe"'
```

Pop the exit code and output. If exit code is not `0`, jump to `check_done`. If running, show `MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "Ammolite is running. Close it from the tray and click Retry to continue, or Cancel to stop." IDRETRY check_again`, and on Cancel call `Quit`. Call `Call CheckAmmoliteClosed` at the start of `SecMain` and the uninstall section.

- [x] **Step 4: Update uninstall cleanup**

Delete `$DESKTOP\Ammolite.lnk` alongside `$SMPROGRAMS\Ammolite.lnk`, installed `ammolite.exe`, `ammolite.ico`, `LICENSE`, and `uninstall.exe`, then remove the install directory. Keep the existing registry cleanup and do not touch `$APPDATA\ammolite`.

- [x] **Step 5: Compile the installer locally and inspect**

Build the Windows release executable and installer locally without network publish. Use a temporary NSIS tool under `/tmp/opencode` if `makensis` is not installed. Expected: makensis exits 0 and produces `Ammolite-Setup-0.4.1.exe` as a PE32 NSIS installer.

- [x] **Step 6: Run isolated Wine install/uninstall checks**

Use a fresh `WINEPREFIX=/tmp/opencode/wine-ammolite-test` and silent install/uninstall. Verify installed `ammolite.exe`, `LICENSE`, `ammolite.ico`, `uninstall.exe`, Start menu and desktop shortcuts, uninstall registry values (`DisplayName`, `DisplayVersion`, `DisplayIcon`, `InstallLocation`, `UninstallString`), and that a seeded `%APPDATA%\ammolite\probe.json` file survives uninstall. Verify uninstall removes program files, shortcuts, install directory, and uninstall registry keys. Also record whether installer and uninstaller resources contain the Ammolite icon.

- [x] **Step 7: Commit locally**

```bash
git add packaging/windows/ammolite.nsi docs/superpowers/specs/2026-12-22-windows-installer-polish-design.md docs/superpowers/plans/2026-12-22-windows-installer-polish.md
git commit -m "feat(windows): polish the per-user installer"
```

Do not push.

---

### Task 2: Record verification locally

**Files:**
- Modify: `docs/verification.md`

- [x] **Step 1: Add a local installer round entry**

Record the exact compile result, silent install/uninstall evidence, shortcut and registry checks, data preservation, icon resource checks, and any test limitation (for example, normal GUI path not clicked under Wine if only silent mode was run). Keep the existing entries untouched and do not mention a new release.

- [x] **Step 2: Run repository checks and commit locally**

Run `git diff --check`, verify no U+2014 in changed files, and confirm `docs/screenshots/` local changes are unchanged. Commit only the verification note locally with `git add docs/verification.md && git commit -m "docs: record local Windows installer checks"`. Do not push.
