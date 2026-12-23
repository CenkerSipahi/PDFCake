!define MUI_FINISHPAGE_LINK "PDFCake on GitHub — github.com/CenkerSipahi/PDFCake"
!define MUI_FINISHPAGE_LINK_LOCATION "https://github.com/CenkerSipahi/PDFCake"

!macro NSIS_HOOK_POSTINSTALL
  CreateDirectory "$APPDATA\com.cenkersipahi.pdfcake"
  FileOpen $0 "$APPDATA\com.cenkersipahi.pdfcake\install-lang.txt" w
  ${If} $LANGUAGE == ${LANG_TURKISH}
    FileWrite $0 "tr"
  ${Else}
    FileWrite $0 "en"
  ${EndIf}
  FileClose $0

  ; Add a clean GitHub shortcut in Start Menu
  CreateDirectory "$SMPROGRAMS\PDFCake"
  WriteINIStr "$SMPROGRAMS\PDFCake\PDFCake on GitHub.url" "InternetShortcut" "URL" "https://github.com/CenkerSipahi/PDFCake"
!macroend
