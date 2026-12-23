; PDFCake v0.6.0 Pure Rust Native — Windows NSIS Installer
; Includes English/Turkish selector, custom sidebar/header BMPs, Open With (.pdf), GitHub finish link

!include "MUI2.nsh"

Name "PDFCake"
OutFile "PDFCake-0.6.0-setup.exe"
InstallDir "$LOCALAPPDATA\PDFCake"
RequestExecutionLevel user
Unicode true

; Custom PDFCake installer artwork
!define MUI_ICON "..\..\assets\icons\icon.ico"
!define MUI_UNICON "..\..\assets\icons\icon.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "sidebar.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "sidebar.bmp"
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_BITMAP "header.bmp"
!define MUI_HEADERIMAGE_RIGHT

; Finish page with GitHub link
!define MUI_FINISHPAGE_RUN "$INSTDIR\PDFCake.exe"
!define MUI_FINISHPAGE_LINK "PDFCake on GitHub — github.com/CenkerSipahi/PDFCake"
!define MUI_FINISHPAGE_LINK_LOCATION "https://github.com/CenkerSipahi/PDFCake"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "..\..\LICENSE"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Turkish"

Function .onInit
  !insertmacro MUI_LANGDLL_DISPLAY
FunctionEnd

Section "PDFCake" SecMain
  SetOutPath "$INSTDIR"
  File "..\..\target\release\pdfcake.exe"
  Rename "$INSTDIR\pdfcake.exe" "$INSTDIR\PDFCake.exe"
  File "..\..\vendor\pdfium\pdfium.dll"
  File "..\..\LICENSE"

  ; Persist chosen installer language for first launch
  CreateDirectory "$APPDATA\com.cenkersipahi.pdfcake"
  FileOpen $0 "$APPDATA\com.cenkersipahi.pdfcake\install-lang.txt" w
  ${If} $LANGUAGE == ${LANG_TURKISH}
    FileWrite $0 "tr"
  ${Else}
    FileWrite $0 "en"
  ${EndIf}
  FileClose $0

  ; Start Menu & Desktop shortcuts
  CreateDirectory "$SMPROGRAMS\PDFCake"
  CreateShortcut "$SMPROGRAMS\PDFCake\PDFCake.lnk" "$INSTDIR\PDFCake.exe" "" "$INSTDIR\PDFCake.exe" 0
  WriteINIStr "$SMPROGRAMS\PDFCake\PDFCake on GitHub.url" "InternetShortcut" "URL" "https://github.com/CenkerSipahi/PDFCake"
  CreateShortcut "$DESKTOP\PDFCake.lnk" "$INSTDIR\PDFCake.exe" "" "$INSTDIR\PDFCake.exe" 0

  ; Windows "Open With" registration for .pdf
  WriteRegStr HKCU "Software\Classes\.pdf\OpenWithProgids" "PDFCake.Document" ""
  WriteRegStr HKCU "Software\Classes\PDFCake.Document" "" "PDFCake PDF Document"
  WriteRegStr HKCU "Software\Classes\PDFCake.Document\DefaultIcon" "" "$INSTDIR\PDFCake.exe,0"
  WriteRegStr HKCU "Software\Classes\PDFCake.Document\shell\open\command" "" '"$INSTDIR\PDFCake.exe" "%1"'
  WriteRegStr HKCU "Software\Classes\Applications\PDFCake.exe\SupportedTypes" ".pdf" ""
  WriteRegStr HKCU "Software\Classes\Applications\PDFCake.exe\shell\open\command" "" '"$INSTDIR\PDFCake.exe" "%1"'

  ; Add/Remove Programs metadata
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PDFCake" "DisplayName" "PDFCake"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PDFCake" "Publisher" "Cenker Sipahi"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PDFCake" "DisplayVersion" "0.6.0"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PDFCake" "DisplayIcon" "$INSTDIR\PDFCake.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PDFCake" "URLInfoAbout" "https://github.com/CenkerSipahi/PDFCake"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PDFCake" "UninstallString" "$INSTDIR\Uninstall.exe"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\PDFCake.exe"
  Delete "$INSTDIR\pdfium.dll"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$DESKTOP\PDFCake.lnk"
  RMDir /r "$SMPROGRAMS\PDFCake"
  DeleteRegValue HKCU "Software\Classes\.pdf\OpenWithProgids" "PDFCake.Document"
  DeleteRegKey HKCU "Software\Classes\PDFCake.Document"
  DeleteRegKey HKCU "Software\Classes\Applications\PDFCake.exe"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PDFCake"
SectionEnd
