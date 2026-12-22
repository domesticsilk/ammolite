; Ammolite per-user Windows installer. Built with NSIS 3 (Unicode).

Unicode true
ManifestDPIAware true
RequestExecutionLevel user
SetCompressor /SOLID lzma

!include "MUI2.nsh"

!ifndef APP_VERSION
  !define APP_VERSION "0.4.1"
!endif
!ifndef APP_VERSION_QUAD
  !define APP_VERSION_QUAD "0.4.1.0"
!endif
!ifndef SOURCE_EXE
  !define SOURCE_EXE "..\..\target\x86_64-pc-windows-gnu\release\ammolite.exe"
!endif
!ifndef SOURCE_LICENSE
  !define SOURCE_LICENSE "..\..\LICENSE"
!endif
!ifndef ICON
  !define ICON "icon.ico"
!endif
!ifndef OUTFILE
  !define OUTFILE "..\..\target\x86_64-pc-windows-gnu\Ammolite-Setup-${APP_VERSION}.exe"
!endif

!define APP_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Ammolite"

Name "Ammolite ${APP_VERSION}"
Caption "Installing Ammolite ${APP_VERSION}"
BrandingText "Ammolite ${APP_VERSION}"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\Programs\Ammolite"
InstallDirRegKey HKCU "Software\Ammolite" "InstallDir"

!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\ammolite.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Launch Ammolite"
!define MUI_UNCONFIRMPAGE_TEXT_TOP "Remove Ammolite"
!define MUI_UNCONFIRMPAGE_TEXT_LOCATION "Ammolite is removed for the current user. Saved focus data in %APPDATA%\ammolite is kept."

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

VIProductVersion "${APP_VERSION_QUAD}"
VIAddVersionKey /LANG=1033 "ProductName" "Ammolite"
VIAddVersionKey /LANG=1033 "FileDescription" "Ammolite setup"
VIAddVersionKey /LANG=1033 "FileVersion" "${APP_VERSION}"
VIAddVersionKey /LANG=1033 "ProductVersion" "${APP_VERSION}"
VIAddVersionKey /LANG=1033 "LegalCopyright" "GPL-3.0-only"

Section "Ammolite" SecMain
  SectionIn RO
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File "${SOURCE_EXE}"
  File "${SOURCE_LICENSE}"
  File "/oname=ammolite.ico" "${ICON}"
  WriteUninstaller "$INSTDIR\uninstall.exe"

  CreateDirectory "$SMPROGRAMS"
  CreateShortCut "$SMPROGRAMS\Ammolite.lnk" "$INSTDIR\ammolite.exe" "" "$INSTDIR\ammolite.ico" 0

  WriteRegStr HKCU "Software\Ammolite" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${APP_KEY}" "DisplayName" "Ammolite"
  WriteRegStr HKCU "${APP_KEY}" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "${APP_KEY}" "Publisher" "Ammolite"
  WriteRegStr HKCU "${APP_KEY}" "DisplayIcon" "$INSTDIR\ammolite.ico"
  WriteRegStr HKCU "${APP_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${APP_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${APP_KEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${APP_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${APP_KEY}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  Delete "$SMPROGRAMS\Ammolite.lnk"
  Delete "$INSTDIR\ammolite.exe"
  Delete "$INSTDIR\ammolite.ico"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${APP_KEY}"
  DeleteRegKey HKCU "Software\Ammolite"
SectionEnd
