; NSIS hooks for Virelai (tauri.conf.json → bundle.windows.nsis.installerHooks).
; When the user checks "Delete application data", require an interactive confirm
; before the uninstaller section actually removes %APPDATA% / %LOCALAPPDATA%.

!macro NSIS_HOOK_PREUNINSTALL
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    IfSilent skip_virelai_delete_confirm
    ${If} $PassiveMode = 1
      Goto skip_virelai_delete_confirm
    ${EndIf}
    MessageBox MB_YESNO|MB_ICONEXCLAMATION|MB_DEFBUTTON2 "$(deleteAppDataConfirm)" IDYES keep_virelai_delete
    StrCpy $DeleteAppDataCheckboxState 0
    keep_virelai_delete:
    skip_virelai_delete_confirm:
  ${EndIf}
!macroend
