; Start menu entry with "hacd" in its name, because Windows search only finds words of the name.
; Renaming keeps the AppUserModelID that notifications need, and also covers updates from older versions.
!define HACD_START_LINK "$SMPROGRAMS\${PRODUCTNAME} (hacd).lnk"

!macro NSIS_HOOK_POSTINSTALL
  ${If} ${FileExists} "$SMPROGRAMS\${PRODUCTNAME}.lnk"
    Delete "${HACD_START_LINK}"
    Rename "$SMPROGRAMS\${PRODUCTNAME}.lnk" "${HACD_START_LINK}"
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    !insertmacro IsShortcutTarget "${HACD_START_LINK}" "$INSTDIR\${MAINBINARYNAME}.exe"
    Pop $ShortcutTargetMatches
    ${If} $ShortcutTargetMatches = 1
      !insertmacro UnpinShortcut "${HACD_START_LINK}"
      Delete "${HACD_START_LINK}"
    ${EndIf}
  ${EndIf}
!macroend
