; Overrides / extends Tauri NSIS Simplified Chinese strings for Virelai uninstall data deletion.
; Data path remains com.opalus.app for upgrade compatibility.
LangString deleteAppData ${LANG_SIMPCHINESE} "删除应用程序数据（项目、知识库、数据库 — 不可恢复）"
LangString deleteAppDataConfirm ${LANG_SIMPCHINESE} "你勾选了删除 Virelai 应用程序数据。$\r$\n$\r$\n这将永久删除本机项目、章节、知识库，以及 %APPDATA%\com.opalus.app 下的数据库（及相关 LocalAppData）。$\r$\n$\r$\nWindows 凭据管理器中的 API Key 不会随卸载删除。$\r$\n$\r$\n确定要继续并删除全部本地数据吗？"
