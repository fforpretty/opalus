; Overrides / extends Tauri NSIS English strings for Virelai uninstall data deletion.
; Data path remains com.opalus.app for upgrade compatibility.
LangString deleteAppData ${LANG_ENGLISH} "Delete application data (projects, knowledge, database — permanent)"
LangString deleteAppDataConfirm ${LANG_ENGLISH} "You chose to delete Virelai application data.$\r$\n$\r$\nThis permanently removes local projects, chapters, knowledge, and the database under %APPDATA%\com.opalus.app (and related LocalAppData).$\r$\n$\r$\nAPI keys in Windows Credential Manager are not removed by uninstall.$\r$\n$\r$\nContinue and delete all local Virelai data?"
