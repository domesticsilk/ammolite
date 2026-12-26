; Ammolite per-user Windows installer. Built with NSIS 3 (Unicode).

Unicode true
ManifestDPIAware true
RequestExecutionLevel user
SetCompressor /SOLID lzma

!include "MUI2.nsh"

!ifndef APP_VERSION
  !define APP_VERSION "0.6.0"
!endif
!ifndef APP_VERSION_QUAD
  !define APP_VERSION_QUAD "0.6.0.0"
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
!ifndef HEADER_BITMAP
  !define HEADER_BITMAP "header.bmp"
!endif
!ifndef WELCOME_BITMAP
  !define WELCOME_BITMAP "welcome.bmp"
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
!define MUI_BGCOLOR "F2EDE4"
!define MUI_TEXTCOLOR "1E1C18"
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_BITMAP "${HEADER_BITMAP}"
!define MUI_HEADERIMAGE_UNBITMAP "${HEADER_BITMAP}"
!define MUI_WELCOMEFINISHPAGE_BITMAP "${WELCOME_BITMAP}"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "${WELCOME_BITMAP}"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\ammolite.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Launch Ammolite"
!define MUI_UNCONFIRMPAGE_TEXT_TOP "Remove Ammolite"
!define MUI_UNCONFIRMPAGE_TEXT_LOCATION "Ammolite is removed for the current user. Saved focus data in %APPDATA%\ammolite is kept."

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${SOURCE_LICENSE}"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_COMPONENTS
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

Function CheckAmmoliteClosed
  IfSilent check_ammolite_done
check_ammolite_again:
  nsExec::ExecToStack 'cmd /c tasklist /FI "IMAGENAME eq ammolite.exe" /NH | findstr /I /C:"ammolite.exe"'
  Pop $0
  Pop $1
  StrCmp $0 "0" check_ammolite_running check_ammolite_done
check_ammolite_running:
  MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "Ammolite is running. Close it from the tray and click Retry to continue, or Cancel to stop." IDRETRY check_ammolite_again
  Quit
check_ammolite_done:
FunctionEnd

Function un.CheckAmmoliteClosed
  IfSilent un_check_ammolite_done
un_check_ammolite_again:
  nsExec::ExecToStack 'cmd /c tasklist /FI "IMAGENAME eq ammolite.exe" /NH | findstr /I /C:"ammolite.exe"'
  Pop $0
  Pop $1
  StrCmp $0 "0" un_check_ammolite_running un_check_ammolite_done
un_check_ammolite_running:
  MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "Ammolite is running. Close it from the tray and click Retry to continue, or Cancel to stop." IDRETRY un_check_ammolite_again
  Quit
un_check_ammolite_done:
FunctionEnd

Section "Ammolite" SecMain
  SectionIn RO
  Call CheckAmmoliteClosed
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

Section "Desktop shortcut" SecDesktop
  SetShellVarContext current
  CreateShortCut "$DESKTOP\Ammolite.lnk" "$INSTDIR\ammolite.exe" "" "$INSTDIR\ammolite.ico" 0
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  Call un.CheckAmmoliteClosed
  Delete "$DESKTOP\Ammolite.lnk"
  Delete "$SMPROGRAMS\Ammolite.lnk"
  Delete "$INSTDIR\ammolite.exe"
  Delete "$INSTDIR\ammolite.ico"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${APP_KEY}"
  DeleteRegKey HKCU "Software\Ammolite"
SectionEnd
