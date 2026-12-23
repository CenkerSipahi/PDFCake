!macro NSIS_HOOK_POSTINSTALL
  CreateDirectory "$APPDATA\com.cenkersipahi.pdfcake"
  FileOpen $0 "$APPDATA\com.cenkersipahi.pdfcake\install-lang.txt" w
  ${If} $LANGUAGE == ${LANG_TURKISH}
    FileWrite $0 "tr"
  ${Else}
    FileWrite $0 "en"
  ${EndIf}
  FileClose $0
!macroend
