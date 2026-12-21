/** English (US) — canonical key set for MessageKey. */
export const enUS = {
  "errors.generic": "Something went wrong. Please try again.",

  "errors.backup.validation":
    "Backup could not start. Pick a new file name that does not already exist, inside a folder that already exists.",
  "errors.backup.io":
    "Backup failed because the destination could not be written. Check disk space and folder permissions, then try again.",
  "errors.backup.database":
    "Backup failed while copying your data. Your current workspace was not changed. Try again, or save somewhere else.",
  "errors.backup.databaseUnavailable":
    "Backup is unavailable because the local database is not ready. Restart OPALUS and try again.",

  "errors.restore.validation":
    "Restore could not start. The selected file is not a valid or compatible OPALUS backup.",
  "errors.restore.aborted":
    "Restore did not finish. Your original database was not replaced and should still be usable.",
  "errors.restore.rolledBack":
    "Restore failed partway, but OPALUS rolled back to your original database. You should be able to keep working, and your workspace should be usable again.",
  "errors.restore.databaseUnavailable":
    "Restore failed and the database could not be recovered automatically. Do not close or repeatedly retry OPALUS. Keep your backup files and contact support for help. Do not assume your data was restored safely.",
  "errors.restore.io":
    "Restore failed because of a file system error. If OPALUS still opens normally, your original data was likely kept; otherwise keep your backups and contact support.",
  "errors.restore.database":
    "Restore failed because of a database error. If OPALUS still opens normally, your original data was likely kept; otherwise keep your backups and contact support.",

  "errors.encryptedBackup.validation":
    "Encrypted backup could not start. Choose a new .opbackup file name that does not already exist, and use a password of at least 8 characters.",
  "errors.encryptedBackup.io":
    "Encrypted backup failed because the destination could not be written. Check disk space and folder permissions, then try again.",
  "errors.encryptedBackup.database":
    "Encrypted backup failed while copying your data. Your current workspace was not changed. Try again, or save somewhere else.",
  "errors.encryptedBackup.databaseUnavailable":
    "Encrypted backup is unavailable because the local database is not ready. Restart OPALUS and try again.",
  "errors.encryptedBackup.packageInvalid":
    "That file is not a valid or supported OPALUS encrypted backup. Your current data was not changed.",
  "errors.encryptedBackup.decryptFailed":
    "The backup password is incorrect or the file is damaged. Your current data was not changed.",

  "errors.askAi.generic":
    "Something went wrong while asking AI. Please try again.",
  "errors.askAi.timeout":
    "The AI service timed out. Please try again later.",
  "errors.askAi.http":
    "The AI service could not process the request. Check the service status or provider settings.",
  "errors.askAi.protocol":
    "The AI service returned a response that could not be understood.",
  "errors.askAi.responseTooLarge":
    "The AI service response exceeded the allowed size.",
  "errors.askAi.credentialUnavailable":
    "The system credential store is unavailable. Check Windows Credential Manager access, then try again.",
  "errors.askAi.credentialInvalid":
    "The saved API key is invalid. Enter a new one in Settings → AI Provider.",
  "errors.askAi.credentialFailed":
    "Could not read the API key from the system credential store. Try again from Settings.",
  "errors.askAi.notFound":
    "That project could not be found. It may have been removed.",
  "errors.askAi.databaseUnavailable":
    "The database is temporarily unavailable. Try again after restore finishes.",
  "errors.askAi.io":
    "Could not reach the AI service. Check the network or local provider address.",
  "errors.askAi.validation.noProvider":
    "No AI provider is enabled. Enable one in Settings → AI Provider.",
  "errors.askAi.validation.noApiKey":
    "No API key is saved for the enabled provider. Set a key in Settings → AI Provider.",
  "errors.askAi.validation.questionRequired":
    "Enter a question before asking.",
  "errors.askAi.validation.questionTooLong":
    "That question is too long. Shorten it and try again.",
  "errors.askAi.validation.invalidProject":
    "The current project is invalid. Re-open the project and try again.",
  "errors.askAi.validation.apiKeyRequired":
    "No API key is available for this request. Set a key in Settings → AI Provider.",
  "errors.askAi.validation.modelOrUrl":
    "The provider rejected the request. Check the model ID and base URL (for DeepSeek use deepseek-chat or deepseek-flash, not just deepseek).",
  "errors.askAi.validation.rateLimit":
    "The provider rate-limited the request. Try again shortly.",
  "errors.askAi.validation.generic":
    "The request could not be validated. Check your question and AI provider settings.",
  "errors.askAi.nav.chapter":
    "Could not open this chapter. If you have unsaved edits, save or discard them and try again.",
  "errors.askAi.nav.knowledgeEntry":
    "Could not open this knowledge entry. If you have unsaved edits, save or discard them and try again.",
  "errors.askAi.nav.unknownSource":
    "This source type cannot be opened.",
  "errors.askAi.nav.openFailed":
    "Could not open this source.",

  "errors.search.generic":
    "Something went wrong while searching. Please try again.",
  "errors.search.notFound":
    "That project could not be found. It may have been removed.",
  "errors.search.validation":
    "The search request could not be validated. Check filters and try again.",
  "errors.search.databaseUnavailable":
    "The database is temporarily unavailable. Try again after restore finishes.",
  "errors.search.database":
    "Search failed due to a database error. Please try again.",
  "errors.search.io":
    "Search failed due to a file system error. Please try again.",

  "errors.aiProvider.credentialUnavailable":
    "System credential store is unavailable. Check Windows Credential Manager access, then retry.",
  "errors.aiProvider.credentialInvalid":
    "The API key was rejected (empty, too long, or invalid for the system store).",
  "errors.aiProvider.credentialFailed":
    "Credential operation failed. Try again; if it persists, check system credential store status.",
  "errors.aiProvider.notFound":
    "That provider configuration no longer exists. Refresh the list.",
  "errors.aiProvider.databaseUnavailable":
    "Database is currently unavailable. Try again after restore finishes.",
  "errors.aiProvider.validation.generic":
    "Check the provider settings and try again.",

  "errors.auth.notConfigured":
    "Account sign-in is not configured in this build. Local writing still works without an account.",
  "errors.auth.invalidCredentials":
    "That email or password is incorrect.",
  "errors.auth.emailNotConfirmed":
    "Confirm your email before signing in. Check your inbox for the verification link.",
  "errors.auth.emailAlreadyRegistered":
    "An account with this email already exists. Sign in, or use a different email.",
  "errors.auth.rateLimited":
    "Too many attempts. Wait a moment and try again.",
  "errors.auth.networkError":
    "Could not reach the account service. Check your network and try again.",
  "errors.auth.serverError":
    "The account service returned an error. Try again later.",
  "errors.auth.keyringUnavailable":
    "This computer’s credential store is unavailable, so account sessions cannot be saved securely.",
  "errors.auth.sessionPersistFailed":
    "Signed in for this session, but the login could not be saved on this computer.",
  "errors.auth.sessionInvalid":
    "Your account session is no longer valid. Sign in again.",
  "errors.auth.weakPassword":
    "Choose a stronger password: at least 8 characters with both letters and numbers.",
  "errors.auth.invalidOtp":
    "That verification code is invalid or expired. Request a new one and try again.",

  "settings.data.restoreConfirm":
    "Restore will replace your current local database with the selected backup. OPALUS creates a safety copy of the current database before switching. Back up your current data first if you are unsure. Continue?",
  "settings.data.restoreSuccess": "Restore succeeded.",
  "settings.data.backupSuccess": "Backup succeeded.",
  "settings.data.title": "Data",
  "settings.data.description": "Back up writing and knowledge data on this computer.",
  "settings.data.local.title": "Local backup",
  "settings.data.local.hint":
    "Save a copy to a file, or restore from a previous copy. Theme and language settings are not included.",
  "settings.data.files.title": "Data folder",
  "settings.data.files.hint": "Open the folder where OPALUS stores your local data.",
  "settings.data.backup": "Backup",
  "settings.data.restore": "Restore",
  "settings.data.idle": "No backup or restore yet.",
  "settings.data.backingUp": "Backing up…",
  "settings.data.restoring": "Restoring…",
  "settings.data.backupDialogTitle": "Backup database",
  "settings.data.restoreDialogTitle": "Restore database",
  "settings.data.sqliteFilter": "SQLite database",
  "settings.data.openFolder": "Open folder",
  "settings.data.openFolderBusy": "Opening…",
  "settings.data.openFolderError": "Could not open the data folder.",
  "settings.data.encrypted.sectionTitle": "Encrypted backup",
  "settings.data.encrypted.sectionNote":
    "Password-protected backup file. If you lose the password, the backup cannot be recovered.",
  "settings.data.encrypted.export": "Export",
  "settings.data.encrypted.import": "Restore",
  "settings.data.encrypted.filter": "OPALUS encrypted backup",
  "settings.data.encrypted.exportDialogTitle": "Export encrypted backup",
  "settings.data.encrypted.importDialogTitle": "Restore encrypted backup",
  "settings.data.encrypted.exportPasswordTitle": "Set backup password",
  "settings.data.encrypted.importPasswordTitle": "Enter backup password",
  "settings.data.encrypted.exportPasswordNote":
    "Choose a password for this backup file. You will need the same password to restore it on any computer.",
  "settings.data.encrypted.importPasswordNote":
    "Enter the password used when this encrypted backup was created.",
  "settings.data.encrypted.passwordLossWarning":
    "If you lose this password, the encrypted backup cannot be recovered. OPALUS does not keep a copy of the password.",
  "settings.data.encrypted.password": "Backup password",
  "settings.data.encrypted.passwordConfirm": "Confirm password",
  "settings.data.encrypted.passwordTooShort":
    "Use at least 8 characters for the backup password.",
  "settings.data.encrypted.passwordMismatch":
    "The password and confirmation do not match.",
  "settings.data.encrypted.exportConfirm": "Create backup",
  "settings.data.encrypted.continue": "Continue",
  "settings.data.encrypted.importConfirm": "Restore",
  "settings.data.encrypted.exporting": "Encrypting backup…",
  "settings.data.encrypted.verifying": "Verifying password…",
  "settings.data.encrypted.importing": "Decrypting and restoring…",
  "settings.data.encrypted.exportSuccess":
    "Encrypted backup saved ({sizeMb} MB).",
  "settings.data.encrypted.restoreConfirm":
    "Restore will decrypt the selected .opbackup and replace your current local database. OPALUS creates a safety copy before switching. Back up your current data first if you are unsure. Continue?",

  "errors.cloudBackup.accountRequired":
    "Sign in to your OPALUS account to use cloud backup. Local backups still work without signing in.",
  "errors.cloudBackup.googleNotConfigured":
    "Google Drive cloud backup is not available in this build.",
  "errors.cloudBackup.googleAuthRequired":
    "Connect Google Drive before using cloud backup.",
  "errors.cloudBackup.googleAuthExpired":
    "Google Drive authorization expired. Reconnect Google Drive.",
  "errors.cloudBackup.googleAuthRevoked":
    "Google Drive authorization was revoked. Reconnect Google Drive.",
  "errors.cloudBackup.googleOauthCancelled":
    "Google Drive authorization was cancelled.",
  "errors.cloudBackup.permissionDenied":
    "Google Drive denied permission for this operation.",
  "errors.cloudBackup.quotaExceeded":
    "Google Drive storage quota was exceeded.",
  "errors.cloudBackup.notFound":
    "That cloud backup was not found. It may have been deleted outside OPALUS.",
  "errors.cloudBackup.network":
    "Could not reach Google Drive. Check your network and try again.",
  "errors.cloudBackup.uploadFailed":
    "Cloud backup upload failed. Your local data was not changed.",
  "errors.cloudBackup.downloadFailed":
    "Cloud backup download failed. Your local data was not changed.",
  "errors.cloudBackup.invalid":
    "The cloud backup file is invalid or could not be verified. Your local data was not changed.",
  "errors.cloudBackup.keyringUnavailable":
    "The system credential store is unavailable, so Google Drive cannot be connected securely.",
  "errors.cloudBackup.validation":
    "The cloud backup request could not be validated. Check your input and try again.",

  "settings.data.cloud.sectionTitle": "Cloud backup",
  "settings.data.cloud.rowLabel": "Google Drive",
  "settings.data.cloud.sectionNote":
    "Upload encrypted backups to your own Drive. Requires an OPALUS account and Google authorization.",
  "settings.data.cloud.loading": "Loading cloud backup status…",
  "settings.data.cloud.signInRequired":
    "Sign in under Settings → Account first. Local backups still work without signing in.",
  "settings.data.cloud.notConfigured":
    "Google Drive cloud backup is not available in this build.",
  "settings.data.cloud.notConnected": "Not connected.",
  "settings.data.cloud.connected": "Connected as {email}.",
  "settings.data.cloud.connectedChip": "Connected",
  "settings.data.cloud.connect": "Connect",
  "settings.data.cloud.connecting": "Waiting for Google…",
  "settings.data.cloud.cancel": "Cancel",
  "settings.data.cloud.disconnect": "Disconnect",
  "settings.data.cloud.disconnectConfirm":
    "Disconnect Google Drive on this computer? Existing cloud backups stay in your Drive. You can reconnect later.",
  "settings.data.cloud.connectSuccess": "Google Drive connected.",
  "settings.data.cloud.disconnectSuccess": "Google Drive disconnected.",
  "settings.data.cloud.create": "Create cloud backup",
  "settings.data.cloud.createSuccess":
    "Cloud backup uploaded ({sizeMb} MB).",
  "settings.data.cloud.backupsLabel": "Cloud backups",
  "settings.data.cloud.backupMeta": "{sizeMb} MB · Encrypted package",
  "settings.data.cloud.emptyList": "No cloud backups yet.",
  "settings.data.cloud.restore": "Restore",
  "settings.data.cloud.restoreConfirm":
    "Download and restore this encrypted cloud backup? It will replace your current local database. OPALUS creates a safety copy before switching.",
  "settings.data.cloud.delete": "Delete",
  "settings.data.cloud.deleteTitle": "Delete cloud backup",
  "settings.data.cloud.deleteConfirm":
    "Delete this backup from Google Drive? This cannot be undone from OPALUS.",
  "settings.data.cloud.deleteSuccess": "Cloud backup deleted.",

  "settings.appearance.title": "Appearance",
  "settings.appearance.description":
    "Choose light, dark, or follow the system.",
  "settings.appearance.note":
    "The theme only affects this computer. System follows your OS light/dark setting.",
  "settings.appearance.theme": "Theme",
  "settings.appearance.theme.light": "Light",
  "settings.appearance.theme.dark": "Dark",
  "settings.appearance.theme.system": "System",

  "settings.language.title": "Language",
  "settings.language.description": "Interface language preferences.",
  "settings.language.note":
    "The interface updates right away, and your choice is remembered on this computer.",
  "settings.language.label": "Language",
  "settings.language.aria": "Interface language",

  "settings.editor.title": "Editor",
  "settings.editor.description": "Autosave, type size, and find defaults.",
  "settings.editor.note":
    "Preferences stay on this computer and are not included in database backups.",
  "settings.editor.autosaveEnabled": "Autosave",
  "settings.editor.autosaveHint":
    "Saves shortly after you pause typing. Manual Save still works when off.",
  "settings.editor.autosaveDelay": "Autosave delay",
  "settings.editor.autosaveDelayHint": "Wait after you pause before autosaving.",
  "settings.editor.autosaveDelay.1s": "1 second",
  "settings.editor.autosaveDelay.2s": "2 seconds",
  "settings.editor.autosaveDelay.5s": "5 seconds",
  "settings.editor.autosaveDelay.10s": "10 seconds",
  "settings.editor.fontScale": "Chapter body size",
  "settings.editor.fontScale.sm": "Small",
  "settings.editor.fontScale.md": "Medium",
  "settings.editor.fontScale.lg": "Large",
  "settings.editor.lineHeight": "Line spacing",
  "settings.editor.lineHeight.compact": "Compact",
  "settings.editor.lineHeight.comfortable": "Comfortable",
  "settings.editor.findCaseSensitive": "Match case in Find",
  "settings.editor.findCaseSensitiveHint":
    "Default for the chapter find bar; still toggleable while searching.",

  "settings.nav.aria": "Settings sections",
  "settings.nav.general": "General",
  "settings.nav.editor": "Editor",
  "settings.nav.workspace": "Workspace",
  "settings.nav.ai": "AI & Agent",
  "settings.nav.account": "Account",
  "settings.nav.data": "Data",
  "settings.nav.about": "About",

  "settings.account.title": "Account",
  "settings.account.description":
    "Optional identity. Local writing does not require an account.",
  "settings.account.loading": "Loading account…",
  "settings.account.retry": "Retry",
  "settings.account.working": "Working…",
  "settings.account.notConfigured":
    "Account sign-in is unavailable in this build. Local writing still works as usual.",
  "settings.account.access.label": "OPALUS account",
  "settings.account.signedOut.note":
    "Sign in to use optional features such as cloud backup. Projects and knowledge stay on this computer.",
  "settings.account.profile.label": "Profile",
  "settings.account.security.label": "Security",
  "settings.account.danger.label": "Delete account",
  "settings.account.danger.hint":
    "Removes this account. Local writing and knowledge stay on this computer.",
  "settings.account.status.label": "Status",
  "settings.account.status.signedOut": "Not signed in",
  "settings.account.status.signedIn": "Signed in",
  "settings.account.email": "Email",
  "settings.account.emailUnknown": "Unknown",
  "settings.account.password": "Password",
  "settings.account.confirmPassword": "Confirm password",
  "settings.account.keyringUnavailableHint":
    "Sign-in cannot be saved securely on this device right now.",
  "settings.account.session.label": "Sign-in status",
  "settings.account.session.attention": "Needs attention",
  "settings.account.session.signedOut": "Signed out",
  "settings.account.session.valid": "Active",
  "settings.account.session.expiring": "Expiring soon — stay online to renew",
  "settings.account.session.refreshing": "Renewing…",
  "settings.account.session.networkError":
    "Could not confirm sign-in status. Local data was not changed.",
  "settings.account.session.invalid": "Sign-in expired",
  "settings.account.session.keyringUnavailable":
    "Cannot save sign-in on this device",
  "settings.account.session.persistFailed":
    "Could not save sign-in on this device",
  "settings.account.signIn.action": "Sign in",
  "settings.account.signIn.title": "Sign in",
  "settings.account.signIn.submit": "Sign in",
  "settings.account.signIn.success": "Signed in.",
  "settings.account.signUp.action": "Create account",
  "settings.account.signUp.title": "Create account",
  "settings.account.signUp.submit": "Create account",
  "settings.account.signUp.successSignedIn": "Account created and signed in.",
  "settings.account.pending.title": "Verify your email",
  "settings.account.pending.body":
    "We sent a confirmation link to {email}. Open it in your browser to finish. When you return to OPALUS, you can sign in.",
  "settings.account.pending.smtpNote":
    "If the email does not arrive, try resending.",
  "settings.account.pending.resend": "Resend email",
  "settings.account.pending.resendOk":
    "If the address can receive mail, a verification message was sent.",
  "settings.account.pending.backToSignIn": "Back to sign in",
  "settings.account.pending.readyToSignIn":
    "If you already confirmed your email, sign in here.",
  "settings.account.forgot.action": "Forgot password?",
  "settings.account.forgot.title": "Reset password",
  "settings.account.forgot.body":
    "Enter your email. We will send a verification code you can enter in OPALUS.",
  "settings.account.forgot.submit": "Send code",
  "settings.account.forgot.sent":
    "If that address can receive mail, a reset code was sent. Enter it in the verification code field.",
  "settings.account.forgot.otpHint":
    "Enter the numeric code from the reset email.",
  "settings.account.reset.title": "Set a new password",
  "settings.account.reset.otp": "Verification code",
  "settings.account.reset.submit": "Update password and sign in",
  "settings.account.reset.success": "Password updated. You are signed in.",
  "settings.account.reset.backToForgot": "Resend code",
  "settings.account.changePassword.action": "Change password",
  "settings.account.changePassword.hint": "Update the password for this account.",
  "settings.account.changePassword.title": "Change password",
  "settings.account.changePassword.current": "Current password",
  "settings.account.changePassword.next": "New password",
  "settings.account.changePassword.submit": "Save new password",
  "settings.account.changePassword.success": "Password updated.",
  "settings.account.persistRetry.action": "Retry save",
  "settings.account.persistRetry.success": "Sign-in saved on this device.",
  "settings.account.persistRetry.failed":
    "Still could not save sign-in on this device. You can keep working for now, then try again or sign out.",
  "settings.account.signOut.action": "Sign out",
  "settings.account.signOut.hint": "Ends this session on this device.",
  "settings.account.signOut.success": "Signed out.",
  "settings.account.signOut.remoteFailedLocalOk":
    "Signed out on this device.",
  "settings.account.signOut.localClearFailed":
    "Signed out here, but this device may still keep a leftover sign-in. Try reopening the app.",
  "settings.account.delete.action": "Delete account",
  "settings.account.delete.title": "Delete account?",
  "settings.account.delete.message":
    "You will no longer be able to sign in with this account. Writing and knowledge on this computer stay. If Google Drive cloud backup was connected, that authorization will be cleared.",
  "settings.account.delete.confirm": "Delete account",
  "settings.account.delete.success": "Account deleted.",
  "settings.account.delete.localClearFailed":
    "Account deleted, but this device may still show a leftover sign-in. Try reopening the app.",
  "settings.account.validation.emailInvalid": "Enter a valid email address.",
  "settings.account.validation.passwordRequired": "Enter a password.",
  "settings.account.validation.passwordTooShort":
    "Password must be at least 8 characters.",
  "settings.account.validation.passwordNeedsLetterAndDigit":
    "Password must include both letters and numbers.",
  "settings.account.validation.passwordMismatch": "Passwords do not match.",
  "settings.account.validation.passwordUnchanged":
    "New password must be different from the current password.",
  "settings.account.validation.otpRequired": "Enter the verification code.",

  "settings.general.title": "General",
  "settings.general.description": "Theme and interface language.",

  "settings.workspace.title": "Workspace",
  "settings.workspace.description":
    "Default panes when you open Writing, Knowledge, or Simulation.",
  "settings.workspace.note":
    "Stored on this computer only. Reset also clears remembered split widths.",
  "settings.workspace.writingGroup": "Writing",
  "settings.workspace.knowledgeGroup": "Knowledge",
  "settings.workspace.simulationGroup": "Story Simulation",
  "settings.workspace.writingOutline": "Outline",
  "settings.workspace.writingProperties": "Properties",
  "settings.workspace.focusRing": "Focus ring",
  "settings.workspace.focusIdle": "Focus session idle",
  "settings.workspace.focusIdleHint":
    "A gap longer than this ends the current editing session and starts a new one. Switching between Writing and Knowledge does not clear the focus ring immediately.",
  "settings.workspace.focusIdle.1m": "1 minute",
  "settings.workspace.focusIdle.2m": "2 minutes",
  "settings.workspace.focusIdle.5m": "5 minutes",
  "settings.workspace.focusIdle.10m": "10 minutes",
  "settings.workspace.knowledgeFilters": "Filters",
  "settings.workspace.knowledgeEntries": "Entry list",
  "settings.workspace.knowledgeDetail": "Entry detail",
  "settings.workspace.knowledgeGraph": "Relationship graph",
  "settings.workspace.simulationSessions": "Sessions",
  "settings.workspace.simulationThread": "Thread",
  "settings.workspace.simulationSettings": "Settings",
  "settings.workspace.reset": "Reset layout",
  "settings.workspace.resetDone": "Workspace layout reset to defaults.",

  "settings.ai.sectionTitle": "Providers",
  "settings.ai.sectionDescription": "Agent sidebar defaults and model providers.",
  "settings.ai.agentGroup": "Agent",
  "settings.ai.providersGroup": "Providers",
  "settings.ai.agentPanelExpanded": "Expand Agent sidebar by default",
  "settings.ai.agentPanelExpandedHint":
    "Applies at startup. You can still collapse it from the toolbar.",
  "settings.ai.allowRelationshipWrites": "Allow Agent to create relationships",
  "settings.ai.allowRelationshipWritesHint":
    "When on, Agent may propose creating or deleting links. Changes still need review and can be undone.",
  "settings.ai.sceneMemoryMode": "Scene Simulation memory default",
  "settings.ai.sceneMemoryModeHint":
    "Used when a Scene session is set to Inherit. Does not affect Roleplay. Auto and Hybrid run an extra model call after eligible Scene turns, which may add cost.",
  "settings.ai.sceneMemoryMode.auto": "Auto",
  "settings.ai.sceneMemoryMode.hybrid": "Hybrid",
  "settings.ai.note":
    "Add a model provider for Agent. Keys stay in the system credential store.",
  "settings.ai.addProvider": "Add",
  "settings.ai.refresh": "Refresh",
  "settings.ai.loading": "Loading providers…",
  "settings.ai.empty.title": "No providers yet",
  "settings.ai.empty.description": "Add one, then set the model and API key.",
  "settings.ai.actionsIdle": "Provider actions idle.",
  "settings.ai.working": "Working…",
  "settings.ai.setApiKey": "Set API key",
  "settings.ai.clearKey": "Clear key",
  "settings.ai.enable": "Enable",
  "settings.ai.disable": "Disable",
  "settings.ai.enableWithoutKeyTitle": "Enable without API key",
  "settings.ai.enableWithoutKeyMessage":
    "This provider has no saved API key. Enable it anyway? AI requests will fail until a key is set.",
  "settings.ai.clearKeyTitle": "Clear API key",
  "settings.ai.deleteTitle": "Delete AI provider",
  "settings.ai.createTitle": "Add AI provider",
  "settings.ai.editTitle": "Edit AI provider",
  "settings.ai.displayName": "Display name",
  "settings.ai.baseUrl": "Base URL",
  "settings.ai.baseUrlPlaceholder": "https://api.openai.com",
  "settings.ai.baseUrlNote":
    "Enter just the service root URL (no /v1 or /chat/completions). Use HTTPS except for local addresses.",
  "settings.ai.model": "Model",
  "settings.ai.modelPlaceholder": "e.g. deepseek-chat",
  "settings.ai.modelNote": "Use the exact model ID from the provider docs.",
  "settings.ai.supportsTools": "Enable Agent tool calling",
  "settings.ai.supportsToolsNote": "Only enable this when the service truly supports tool calling. Off by default.",
  "settings.ai.toolsBadge": "Agent tools",
  "settings.ai.editMetaNote": "Editing these details won't change or reveal the saved key.",
  "settings.ai.createMetaNote": "New services start disabled — set a key after creating.",
  "settings.ai.fieldsRequired":
    "Display name, base URL, and model are required.",
  "settings.ai.setApiKeyTitle": "Set API key — {name}",
  "settings.ai.apiKey": "API key",
  "settings.ai.apiKeyNote":
    "The key is sent to the backend once and stored in the system credential store. It is never shown again in this app.",
  "settings.ai.apiKeyRequired": "API key is required.",
  "settings.ai.saveKey": "Save key",
  "settings.ai.created": "Provider created.",
  "settings.ai.updated": "Provider updated.",
  "settings.ai.keySaved": "API key saved.",
  "settings.ai.keyCleared": "API key cleared.",
  "settings.ai.enabledNamed": "Enabled “{name}”.",
  "settings.ai.disabledNamed": "Disabled “{name}”.",
  "settings.ai.deletedNamed": "Deleted “{name}”.",
  "settings.ai.credentialSaved": "API key saved",
  "settings.ai.credentialMissing": "No API key",
  "settings.ai.enabled": "Enabled",
  "settings.ai.disabled": "Disabled",
  "settings.ai.deleteProviderConfirm":
    "Delete this AI provider configuration? OPALUS will also try to remove its API key from the system credential store. This cannot be undone.",
  "settings.ai.clearApiKeyConfirm":
    "Clear the saved API key for this provider? The configuration will remain, but AI requests will fail until you set a new key.",

  "settings.about.title": "About",
  "settings.about.description": "App version and how to send feedback.",
  "settings.about.name": "Name",
  "settings.about.version": "Version",
  "settings.about.focus": "Focus",
  "settings.about.focusValue":
    "Novel writing and knowledge workspace",
  "settings.about.feedback.title": "Feedback",
  "settings.about.feedback.hint":
    "Report Early Access bugs via OPALUS-Releases. Do not paste API keys or private manuscript text.",
  "settings.about.feedback.action": "Open feedback",
  "settings.about.feedback.error":
    "Could not open the browser. Visit github.com/fforpretty/OPALUS-Releases/issues manually.",
  "nav.home": "Home",
  "nav.home.description": "Workspace overview",
  "nav.writing": "Writing",
  "nav.writing.description": "Projects, volumes, and chapters",
  "writing.split.resizeVolumes": "Resize volumes pane",
  "writing.split.resizeProperties": "Resize properties pane",
  "nav.knowledge": "Knowledge",
  "nav.knowledge.description": "Characters, places, and lore",
  "nav.simulation": "Simulation",
  "nav.simulation.description": "Character and multi-character roleplay",
  "nav.statistics": "Statistics",
  "nav.statistics.description":
    "Review writing progress, knowledge scale, and recent edits.",
  "nav.settings": "Settings",
  "nav.settings.description": "Appearance, editor, and data",

  "statistics.scope.aria": "Statistics scope",
  "statistics.scope.workspace": "Workspace",
  "statistics.scope.project": "Project",
  "statistics.workspace.bannerTitle": "All projects",
  "statistics.workspace.bannerLede":
    "Totals and writing activity across every project.",
  "statistics.project.bannerLede":
    "Writing, knowledge, and activity for the selected project only.",
  "statistics.project.untitled": "Project",
  "statistics.project.emptyTitle": "Choose a project",
  "statistics.project.emptyDescription":
    "Select a project above to see its writing and knowledge statistics.",
  "statistics.projectFilter": "Project",
  "statistics.projectFilter.none": "No projects",
  "statistics.refresh": "Refresh",
  "statistics.loading": "Loading statistics…",
  "statistics.empty.title": "No projects yet",
  "statistics.empty.description":
    "Create a writing project to see structure, word counts, and knowledge totals here.",

  "statistics.overview.title": "Library snapshot",
  "statistics.overview.description":
    "Stock counts for the whole workspace, not daily writing activity.",
  "statistics.overview.projects": "Projects",
  "statistics.overview.projectsByStatusTitle": "Projects by status",
  "statistics.overview.chapters": "Chapters",
  "statistics.overview.words": "Stock characters",
  "statistics.overview.entries": "Knowledge entries",
  "statistics.overview.relationships": "Relationships",
  "statistics.overview.projectsTable": "Projects",
  "statistics.overview.projectsTableHint":
    "Open a row to switch into that project’s statistics.",
  "statistics.overview.noProjects": "No projects to summarize.",

  "statistics.writingOverview.title": "Writing overview",
  "statistics.writingOverview.description":
    "Workspace stock total and characters added since tracking began.",
  "statistics.writingOverview.descriptionProject":
    "This project’s stock total and characters added since tracking began.",
  "statistics.writingOverview.stock": "Current total",
  "statistics.writingOverview.stockHint": "Saved chapter characters (Markdown)",
  "statistics.writingOverview.todayAdded": "Added today",
  "statistics.writingOverview.weekAdded": "Added this week",
  "statistics.writingOverview.monthAdded": "Added this month",
  "statistics.writingOverview.netLine":
    "Net {net} · removed {removed}",
  "statistics.writingOverview.activeDays": "Active writing days",
  "statistics.writingOverview.activeDaysHint": "Days with length changes",

  "statistics.activityChart.title": "Daily writing activity",
  "statistics.activityChart.hint":
    "Area shows characters added each day. Days with no record stay flat, including before tracking began.",
  "statistics.activityChart.empty":
    "No writing activity recorded yet. Counts start after you save chapter changes.",
  "statistics.activityChart.range7": "7 days",
  "statistics.activityChart.range30": "30 days",
  "statistics.activityChart.range90": "90 days",
  "statistics.activityChart.dayTooltip":
    "{day}: added {added}, net {net}",
  "statistics.activityChart.span": "{start} → {end}",

  "statistics.focusOverview.title": "Effective editing time",
  "statistics.focusOverview.description":
    "Writing, knowledge, and Agent typing count; idle time does not.",
  "statistics.focusOverview.today": "Today",
  "statistics.focusOverview.week": "This week",
  "statistics.focusOverview.month": "This month",
  "statistics.focusOverview.sessionsLine": "{count} session(s)",
  "statistics.focusOverview.avgSession": "Avg session (week)",
  "statistics.focusOverview.avgSessionHint": "Average effective length this week.",
  "statistics.focusOverview.longestSession": "Longest session (week)",
  "statistics.focusOverview.longestSessionHint": "Longest session this week.",
  "statistics.focusOverview.activeDays": "Active editing days",
  "statistics.focusOverview.activeDaysHint": "Days with recorded effective time.",

  "statistics.focusChart.title": "Daily effective editing time",
  "statistics.focusChart.hint":
    "Cell intensity is effective time that day; empty days stay blank.",
  "statistics.focusChart.empty":
    "Nothing recorded yet. Counts start after you edit or chat with Agent.",

  "statistics.donut.total": "Total",
  "statistics.donut.empty": "Nothing to chart yet.",
  "statistics.sparkline.activity7": "Added chars · last 7 days",
  "statistics.sparkline.focus7": "Focus time · last 7 days",
  "statistics.focusChart.range7": "7 days",
  "statistics.focusChart.range30": "30 days",
  "statistics.focusChart.range90": "90 days",
  "statistics.focusChart.dayTooltip":
    "{day}: {duration} · {sessions} session(s)",
  "statistics.focusChart.span": "{start} → {end}",

  "statistics.focusSessions.title": "Recent editing sessions",
  "statistics.focusSessions.description":
    "Latest 5 sessions; idle longer than the Settings threshold starts a new one.",
  "statistics.focusSessions.empty": "No sessions yet.",
  "statistics.focusSessions.kindChapter": "Writing",
  "statistics.focusSessions.kindKnowledge": "Knowledge",
  "statistics.focusSessions.kindAgent": "Agent",
  "statistics.focusSessions.statusCompleted": "Completed",
  "statistics.focusSessions.statusInterrupted": "Interrupted",

  "statistics.col.project": "Project",
  "statistics.col.status": "Status",
  "statistics.col.chapters": "Chapters",
  "statistics.col.words": "Characters",
  "statistics.col.entries": "Entries",

  "statistics.writing.title": "Writing structure",
  "statistics.writing.description":
    "Volumes, chapters, and length distribution for this project.",
  "statistics.writing.words": "Total characters",
  "statistics.writing.volumes": "Volumes",
  "statistics.writing.chapters": "Chapters",
  "statistics.writing.byStatus": "By status",
  "statistics.writing.statusBreakdown":
    "Draft {draft} · In progress {inProgress} · Completed {completed}",
  "statistics.writing.extremes": "Longest & shortest chapters",
  "statistics.writing.longest": "Longest",
  "statistics.writing.shortest": "Shortest",
  "statistics.writing.extremeMeta": "{words} characters",
  "statistics.writing.distribution": "Chapter length distribution",
  "statistics.writing.byVolume": "By volume",
  "statistics.writing.volumeMeta": "{words} characters · {chapters} chapters",
  "statistics.writing.noVolumes": "No volumes in this project.",
  "statistics.writing.recent": "Recently updated chapters",
  "statistics.writing.recentMeta": "{words} characters · {status}",
  "statistics.writing.noRecent": "No chapters yet.",

  "statistics.knowledge.title": "Knowledge",
  "statistics.knowledge.entries": "Entries",
  "statistics.knowledge.tags": "Tags",
  "statistics.knowledge.taggedEntries": "{count} entries have at least one tag",
  "statistics.knowledge.relationships": "Relationships",
  "statistics.knowledge.pendingSuggestions": "{count} pending suggestions",
  "statistics.knowledge.chapterEntryLinks": "Chapter ↔ entry links",
  "statistics.knowledge.chapterEntryLinksHint":
    "Formal relationships between chapters and knowledge entries.",
  "statistics.knowledge.entryChars": "Entry body characters",
  "statistics.knowledge.entryCharsHint":
    "Secondary total. Not counted toward writing characters.",
  "statistics.knowledge.byType": "By type",
  "statistics.knowledge.noTypes": "No knowledge types to show.",

  "statistics.activity.title": "Recent edits",
  "statistics.activity.description":
    "Latest chapter and knowledge edits. Not daily writing totals.",
  "statistics.activity.empty": "Nothing edited recently.",
  "nav.aria.primary": "Primary",
  "nav.resize": "Resize navigation",
  "nav.collapse": "Hide navigation",
  "nav.expand": "Show navigation",
  "shell.panels.aria": "Panel visibility",

  "header.search": "Search",
  "header.askAi": "Ask AI",
  "header.agent.expand": "Show Agent",
  "agent.workspace.title": "Agent",
  "agent.workspace.aria": "Agent workspace",
  "agent.workspace.resize": "Resize Agent panel",
  "agent.workspace.collapse": "Hide Agent",
  "agent.workspace.projectLoading": "Loading project…",
  "agent.workspace.noProject": "Global",
  "agent.workspace.returnToGlobal": "Back to global",
  "agent.workspace.hint":
    "Type to search this project, then send to ask the AI.",
  "agent.workspace.placeholder": "Search or ask about this project…",
  "agent.workspace.placeholderUnbound": "Ask the Agent about any project…",
  "agent.workspace.toolsUnsupportedUnbound":
    "The current AI service doesn't support tool calling. Turn on tool calling in Settings.",
  "agent.workspace.journalTools": "Tools used: {count}",
  "agent.workspace.submit": "Submit",
  "agent.workspace.submitting": "Working",
  "agent.workspace.cancel": "Stop",
  "agent.workspace.cancelAria": "Stop the current Agent task",
  "agent.import.attachFile": "Attach file",
  "agent.import.clear": "Remove",
  "agent.import.chipPreview": "Import · {label} · {chars} chars",
  "agent.import.ariaChip": "Attached import: {label}",
  "agent.import.stagedHint":
    "Staged import \"{label}\" with staged_import_id={id} (~{chars} chars). Use get_staged_import_summary / apply_staged_import.",
  "agent.selection.addToChat": "Add to chat",
  "agent.selection.addToChatAria": "Add selected text to Agent chat",
  "agent.selection.title": "Selected excerpts",
  "agent.selection.chipPreview": "{label} · {chars} chars",
  "agent.selection.ariaChip": "Selected excerpt from {label}",
  "agent.selection.remove": "Remove",
  "agent.selection.max": "You can attach up to {max} excerpts.",
  "agent.selection.duplicate": "That excerpt is already attached.",
  "agent.selection.empty": "Select some text first.",
  "agent.attach.title": "Attached context",
  "agent.chapterAttach.title": "Context chapters",
  "agent.chapterAttach.addCurrent": "Add current chapter",
  "agent.chapterAttach.open": "Open",
  "agent.chapterAttach.remove": "Remove",
  "agent.chapterAttach.max": "You can attach up to {max} chapters.",
  "agent.chapterAttach.duplicate": "That chapter is already attached.",
  "agent.chapterAttach.ariaChip": "Attached chapter: {title}",
  "agent.knowledgeAttach.addCurrent": "Add current knowledge entry",
  "agent.knowledgeAttach.open": "Open",
  "agent.knowledgeAttach.remove": "Remove",
  "agent.knowledgeAttach.max": "You can attach up to {max} knowledge entries.",
  "agent.knowledgeAttach.duplicate": "That knowledge entry is already attached.",
  "agent.knowledgeAttach.ariaChip": "Attached knowledge entry: {title}",
  "agent.workspace.clearTranscript": "Delete chat",
  "agent.workspace.clearTranscriptTitle": "Delete this chat?",
  "agent.workspace.clearTranscriptMessage":
    "This deletes the current chat session and its history. This cannot be undone.",
  "agent.sessions.title": "Chats",
  "agent.sessions.new": "New chat",
  "agent.sessions.delete": "Delete chat",
  "agent.transcript.title": "Conversation",
  "agent.transcript.aria": "Agent global conversation",
  "agent.transcript.empty": "No messages yet. Send something to start.",
  "agent.transcript.you": "You",
  "agent.transcript.assistant": "Agent",
  "agent.transcript.scopeGlobal": "Global",
  "agent.transcript.scopeProject": "Project: {name}",
  "agent.transcript.operation": "Operation",
  "agent.transcript.toolOk": "Tool done: {tool}",
  "agent.transcript.toolErr": "Tool failed: {tool} ({code})",
  "agent.transcript.toolFallback": "{tool}",
  "agent.transcript.opPending": "Awaiting confirm — {summary}",
  "agent.transcript.opResolved": "{status} — {summary}",
  "agent.transcript.opDone": "Done — {summary}",
  "agent.transcript.opFailed": "Failed — {summary}",
  "agent.transcript.opGroupDone": "{count} operations completed",
  "agent.transcript.proposal": "Awaiting confirm: {summary}",
  "agent.transcript.proposalResolved": "Proposal: {status}",
  "agent.transcript.proposalStatus.pending": "Awaiting confirm",
  "agent.transcript.proposalStatus.accepted": "Accepted",
  "agent.transcript.proposalStatus.rejected": "Cancelled",
  "agent.transcript.proposalStatus.expired": "Expired",
  "agent.transcript.proposalStatus.executed": "Done",
  "agent.transcript.proposalStatus.failed": "Failed",
  "agent.transcript.proposalStatus.conflict": "Conflict",
  "agent.transcript.cancelled": "Stopped.",
  "agent.transcript.failed": "Couldn’t finish that request. Try again.",
  "agent.transcript.budgetExceeded":
    "This request used too many steps. Try a shorter ask.",
  "agent.transcript.toolsUnsupported":
    "The active AI provider doesn’t support Agent tools.",
  "agent.transcript.protocolToolCalls":
    "The model returned an incomplete or unreadable tool call (common when extracting too much at once). Earlier writes are kept; try a smaller ask—e.g. characters only.",
  "agent.transcript.edit": "Edit & resend",
  "agent.transcript.editAria": "Edit this message",
  "agent.transcript.editCancel": "Cancel",
  "agent.transcript.editSubmit": "Send",
  "agent.transcript.restore": "Restore to here",
  "agent.transcript.restoreTitle":
    "Restore chat to this message and undo later Agent content changes",
  "agent.transcript.rewindConfirmTitle": "Restore to this message?",
  "agent.transcript.rewindConfirmMessage":
    "Later messages will be removed, and later Agent content changes will be undone. This only runs after you confirm.",
  "agent.transcript.rewindConfirm": "Restore",
  "agent.transcript.rewindEditConfirmTitle": "Edit and resend?",
  "agent.transcript.rewindEditConfirmMessage":
    "This restores the chat to this message (removing later messages and undoing later Agent content changes), then resends your edited text.",
  "agent.transcript.rewindEditConfirm": "Restore and send",
  "agent.transcript.rewindUndone": "Undid {count} content change(s).",
  "agent.transcript.rewindUndoneWithConflicts":
    "Undid {count} content change(s); {conflicts} could not be undone (for example the target was deleted).",
  "agent.transcript.rewindConflictsOnly":
    "Chat restored, but {conflicts} content change(s) could not be undone (for example the target was deleted).",
  "agent.transcript.rewindChatOnly":
    "Chat restored. No Agent content changes were left to undo.",
  "agent.transcript.rewindFailed": "Couldn’t restore to that message.",
  "agent.proposal.aria": "Pending change",
  "agent.proposal.riskWrite": "Suggested change",
  "agent.proposal.riskDanger": "Destructive change",
  "agent.proposal.confirm": "Confirm",
  "agent.proposal.reject": "Reject",
  "agent.proposal.working": "Applying…",
  "agent.proposal.strongConfirm":
    "I understand this is destructive and cannot be undone.",
  "agent.proposal.approveRemaining":
    "Also approve remaining destructive actions in this turn",
  "agent.proposal.diffStats": "{added} line(s) added, {removed} line(s) removed",
  "agent.proposal.before": "Before",
  "agent.proposal.after": "After",
  "agent.proposal.failed": "Could not apply the change. Try again.",
  "agent.review.aria": "Applied changes review",
  "agent.review.appliedCount": "{count} change(s) applied this turn",
  "agent.review.undoAll": "Undo all",
  "agent.review.undoOne": "Undo",
  "agent.review.dismiss": "Keep",
  "agent.review.working": "Undoing…",
  "agent.review.showMore": "Show {count} more",
  "agent.review.showLess": "Show less",
  "agent.review.failed": "Could not undo. The content may have changed.",
  "agent.picker.title": "Bind project",
  "agent.picker.search": "Search projects",
  "agent.picker.loading": "Loading projects…",
  "agent.picker.loadFailed": "Could not load projects. Try again.",
  "agent.picker.noResults": "No projects match your search.",
  "agent.picker.clear": "Back to global",
  "agent.picker.globalHint": "Stay unbound and use the global chat",
  "agent.picker.archived": "Archived",

  "home.greeting": "Welcome back",
  "home.lede": "Keep your story and notes in one place, ready whenever you are.",
  "home.recentProjects": "Recent projects",
  "home.recentProjects.open": "Open",
  "home.recentProjects.opening": "Opening…",
  "home.loading": "Loading…",
  "home.empty.title": "No projects yet",
  "home.empty.description":
    "Head to Writing and create your first project — everything stays on your own computer.",
  "home.recentlyEdited": "Recently edited",
  "home.recentlyEdited.description":
    "Chapters and notes you've worked on lately show up here.",
  "home.recentlyEdited.kindChapter": "Chapter",
  "home.recentlyEdited.kindKnowledge": "Knowledge",
  "home.recentlyEdited.open": "Open",
  "home.recentlyEdited.opening": "Opening…",
  "home.nothingEdited": "Nothing edited recently.",

  "common.cancel": "Cancel",
  "common.close": "Close",
  "common.create": "Create",
  "common.save": "Save",
  "common.saving": "Saving…",
  "common.edit": "Edit",
  "common.delete": "Delete",
  "common.retry": "Retry",
  "common.open": "Open",
  "common.cut": "Cut",
  "common.copy": "Copy",
  "common.paste": "Paste",
  "common.selectAll": "Select all",
  "common.undo": "Undo",
  "common.redo": "Redo",
  "common.editMenu": "Edit menu",
  "common.name": "Name",
  "common.title": "Title",
  "common.description": "Description",
  "common.status": "Status",

  "project.status.active": "Active",
  "project.status.on_hold": "On hold",
  "project.status.completed": "Completed",
  "project.status.archived": "Archived",

  "chapter.status.draft": "Draft",
  "chapter.status.in_progress": "In progress",
  "chapter.status.completed": "Completed",

  "writing.page.note": "Open a project to write volumes and chapters.",
  "writing.projects.new": "New project",
  "writing.projects.showArchived": "Show archived projects",
  "writing.projects.loading": "Loading projects…",
  "writing.projects.empty.title": "No projects yet",
  "writing.projects.empty.description":
    "Create a project to start writing by volume and chapter. Archived projects stay hidden until you tick the filter above.",
  "writing.projects.emptyFiltered.title": "No projects found",
  "writing.projects.emptyFiltered.description":
    "Nothing matches the current filter.",
  "writing.projects.noDescription": "No description yet",
  "writing.projects.meta.created": "Created",
  "writing.projects.meta.updated": "Updated",
  "writing.projects.archive": "Archive",
  "writing.projects.archived": "Archived",
  "writing.projects.archiveTitle": "Archive project",
  "writing.projects.archiveConfirm":
    "Archive “{name}”? It will leave the active list but will not be deleted.",
  "writing.projects.delete": "Delete",
  "writing.projects.deleteTitle": "Delete project",
  "writing.projects.deleteConfirm":
    "Permanently delete “{name}”? Volumes, chapters, knowledge entries, and relationships under this project will be removed and cannot be recovered.",
  "writing.projects.opening": "Opening project…",
  "writing.projects.create": "Create project",
  "writing.projects.edit": "Edit project",
  "writing.projects.nameRequired": "Project name is required.",

  "writing.workspace.back": "Back to projects",
  "writing.workspace.chapterNotFound": "Chapter not found in this project.",
  "writing.workspace.properties": "Properties",
  "writing.workspace.propertiesStatus": "Status: {status}",
  "writing.workspace.archivedNotice":
    "This project is archived. Editing is disabled.",
  "writing.workspace.aria.properties": "Chapter properties",
  "writing.workspace.showProperties": "Show properties",
  "writing.workspace.hideProperties": "Hide properties",
  "writing.workspace.showOutline": "Show outline",
  "writing.workspace.hideOutline": "Hide outline",
  "writing.workspace.defaultVolume": "Drafts",
  "writing.workspace.defaultDocument": "Untitled",
  "writing.workspace.startWritingFailed":
    "Could not start a draft. Try again.",

  "writing.tree.title": "Outline",
  "writing.tree.aria": "Writing outline",
  "writing.tree.newDocument": "New document",
  "writing.tree.newVolume": "New volume",
  "writing.import.action": "Import",
  "writing.import.title": "Import text",
  "writing.import.description":
    "Create chapters from one or more files, or pasted text. Supports .txt, .md, .docx, and .pdf (Word/PDF become plain text). Each file is imported in selection order into the same volume.",
  "writing.import.tabFile": "File",
  "writing.import.tabPaste": "Paste",
  "writing.import.fileFilter": "Text, Word, and PDF",
  "writing.export.action": "Export",
  "writing.export.project": "Export project as PDF",
  "writing.export.chapter": "Export chapter as PDF",
  "writing.export.dialogTitle": "Export PDF",
  "writing.export.fileFilter": "PDF",
  "writing.export.defaultName": "opalus-export",
  "writing.export.failed":
    "Could not export PDF. Check the destination path and try again.",
  "writing.import.chooseFile": "Choose files…",
  "writing.import.filesSelected": "{count} file(s) selected",
  "writing.import.pasteLabel": "Paste body",
  "writing.import.pastePlaceholder": "Paste your draft here…",
  "writing.import.pasteAsMarkdown": "Treat as Markdown (enable heading split)",
  "writing.import.stagePaste": "Build preview",
  "writing.import.pastedLabel": "Pasted text",
  "writing.import.targetVolume": "Import into volume",
  "writing.import.splitHeadings": "Split into chapters by Markdown # / ## headings",
  "writing.import.previewCount": "Will create {count} chapter(s)",
  "writing.import.chars": "chars",
  "writing.import.apply": "Import",
  "writing.import.applying": "Importing…",
  "writing.import.parseFailed":
    "Could not parse the import. Check format, encoding, and file size.",
  "writing.import.partialParseFailed":
    "Prepared {ok} file(s); {failed} could not be parsed (format, encoding, or size).",
  "writing.import.applyFailed":
    "Import failed. Make sure the project is writable and the volume still exists.",
  "writing.import.pasteRequired": "Paste some text first.",
  "writing.import.needPreview": "Choose a file or build a paste preview first.",
  "writing.tree.loading": "Loading structure…",
  "writing.tree.empty.title": "No documents yet",
  "writing.tree.empty.description":
    "Start writing right away, or add a volume if you prefer a longer structured work.",
  "writing.tree.startWriting": "Start writing",
  "writing.tree.noChapters": "No chapters in this volume.",
  "writing.tree.expand": "Expand",
  "writing.tree.collapse": "Collapse",
  "writing.tree.moveUp": "Move up",
  "writing.tree.moveDown": "Move down",
  "writing.tree.dragReorder": "Drag to reorder or move to another volume",
  "writing.tree.addChild": "Add child",
  "writing.tree.addChapter": "Add chapter",
  "writing.tree.rename": "Rename",
  "writing.tree.childOf": "Child of “{title}”",
  "writing.tree.rootIn": "Root chapter in “{title}”",
  "writing.tree.editing": "Editing “{title}”",
  "writing.volume.create": "Create volume",
  "writing.volume.edit": "Edit volume",
  "writing.volume.titleRequired": "Volume title is required.",
  "writing.volume.deleteTitle": "Delete volume",
  "writing.volume.deleteConfirm":
    "Delete volume “{title}”? This will permanently remove {count} chapter(s) in this volume.",
  "writing.volume.deleteConfirmUnsaved":
    "\n\nThe current chapter has unsaved Markdown. Confirming will discard that draft (already-saved content in SQLite for other chapters is unaffected; this volume’s chapters will be deleted).",
  "writing.chapter.create": "Create chapter",
  "writing.chapter.rename": "Rename chapter",
  "writing.chapter.titleRequired": "Chapter title is required.",
  "writing.chapter.deleteTitle": "Delete chapter",
  "writing.chapter.deleteConfirm":
    "Delete chapter “{title}”? This will permanently remove {count} chapter(s) including nested children.",
  "writing.chapter.deleteConfirmUnsaved":
    "\n\nThe current chapter has unsaved Markdown. Confirming will discard that draft (content already saved in SQLite for chapters outside this delete is unaffected).",

  "writing.focusRing.aria": "Focus score {score}",

  "writing.editor.aria": "Editor",
  "writing.editor.title": "Editor",
  "writing.editor.selectHint": "Select a chapter from the tree to edit.",
  "writing.editor.empty.title": "Ready when you are",
  "writing.editor.empty.description":
    "Open the outline or start a new document to begin writing.",
  "writing.editor.startWriting": "Start writing",
  "writing.editor.loading": "Loading chapter…",
  "writing.editor.archivedNotice":
    "This project is archived. Editing is disabled.",
  "writing.editor.noChapter": "No chapter",
  "writing.editor.status.saved": "Saved",
  "writing.editor.status.unsaved": "Unsaved",
  "writing.editor.status.saving": "Saving…",
  "writing.editor.status.failed": "Save failed",
  "writing.editor.archivedError": "Archived projects cannot be edited.",
  "writing.editor.chapterMismatch": "Chapter does not belong to this project.",
  "writing.editor.openInKnowledge": "Open in Knowledge",
  "writing.editor.charCount": "{count} characters",

  "writing.find.aria": "Find and replace",
  "writing.find.query": "Find",
  "writing.find.replaceWith": "Replace with",
  "writing.find.find": "Find",
  "writing.find.replace": "Replace",
  "writing.find.replaceAll": "Replace all",
  "writing.find.next": "Next match",
  "writing.find.prev": "Previous match",
  "writing.find.showReplace": "Replace",
  "writing.find.caseSensitive": "Match case",
  "writing.find.typeToSearch": "Type to search",
  "writing.find.noMatches": "No matches",
  "writing.find.matchStatus": "{current} of {total}",

  "writing.toolbar.aria": "Formatting",
  "writing.toolbar.bold": "Bold",
  "writing.toolbar.italic": "Italic",
  "writing.toolbar.strike": "Strike",
  "writing.toolbar.bullets": "Bullets",
  "writing.toolbar.numbers": "Numbers",
  "writing.toolbar.quote": "Quote",
  "writing.toolbar.code": "Code",
  "writing.toolbar.link": "Link",
  "writing.toolbar.table": "Table",
  "writing.toolbar.linkPrompt": "Link URL",

  "writing.leave.title": "Unsaved changes",
  "writing.leave.description":
    "You have unsaved edits. Save before leaving, discard the draft, or stay.",
  "writing.leave.descriptionQuit":
    "You have unsaved edits. Save before quitting, discard the draft, or stay in the app.",
  "writing.leave.saveLeave": "Save and leave",
  "writing.leave.discardLeave": "Discard and leave",
  "writing.leave.saveQuit": "Save and quit",
  "writing.leave.discardQuit": "Discard and quit",
  "writing.leave.stay": "Stay",
  "writing.leave.busy": "Saving…",

  "writing.related.title": "Related Knowledge",
  "writing.related.aria": "Related knowledge",
  "writing.related.selectChapter":
    "Select a chapter to manage related knowledge.",
  "writing.related.loading": "Loading relationships…",
  "writing.related.empty": "No related knowledge entries.",
  "writing.related.add": "Add related entry…",
  "writing.related.outgoing": "Chapter →",
  "writing.related.incoming": "→ Chapter",
  "writing.related.unknownType": "Unknown type",
  "writing.related.deleteTitle": "Delete relationship",
  "writing.related.deleteConfirm":
    "Delete {direction} relationship “{type}” with entry “{name}”?",
  "writing.related.suggestionsTitle": "Possible links",
  "writing.related.suggestionsAria": "Suggested related knowledge",
  "writing.related.suggestionsLoading": "Finding related items…",
  "writing.related.suggestionsEmpty": "No suggestions yet.",

  "writing.relationship.createFromChapter": "Add related knowledge",
  "writing.relationship.edit": "Edit relationship",
  "writing.relationship.createEntry": "Add entry relationship",
  "writing.relationship.createChapter": "Add chapter relationship",
  "writing.relationship.entry": "Knowledge entry",
  "writing.relationship.relatedEntry": "Related entry",
  "writing.relationship.chapter": "Chapter",
  "writing.relationship.direction": "Direction",
  "writing.relationship.type": "Relationship type",
  "writing.relationship.typePlaceholder": "e.g. related_to, mentions",
  "writing.relationship.typeRequired": "Relationship type is required.",
  "writing.relationship.selectEntry": "Select a knowledge entry.",
  "writing.relationship.selectChapter": "Select a chapter.",
  "writing.relationship.loadingEntries": "Loading entries…",
  "writing.relationship.noEntries": "No entries in this project",
  "writing.relationship.noOtherEntries": "No other entries",
  "writing.relationship.loadingChapters": "Loading chapters…",
  "writing.relationship.noChapters": "No chapters in this project",
  "writing.relationship.dir.chapterToEntry": "Chapter → entry",
  "writing.relationship.dir.entryToChapter": "Entry → chapter",
  "writing.relationship.dir.entryToEntry": "This entry → related entry",
  "writing.relationship.dir.entryFromEntry": "Related entry → this entry",
  "writing.relationship.dir.entryToChapterAlt": "This entry → chapter",
  "writing.relationship.dir.chapterToEntryAlt": "Chapter → this entry",

  "knowledge.builtin.character": "Character",
  "knowledge.builtin.location": "Location",
  "knowledge.builtin.event": "Event",
  "knowledge.builtin.object": "Object",
  "knowledge.builtin.organization": "Organization",
  "knowledge.builtin.worldRule": "World Rule",

  "knowledge.builtinField.aliases": "Aliases",
  "knowledge.builtinField.age": "Age",
  "knowledge.builtinField.occupation": "Occupation",
  "knowledge.builtinField.affiliation": "Affiliation",
  "knowledge.builtinField.appearance": "Appearance",
  "knowledge.builtinField.personality": "Personality",
  "knowledge.builtinField.region": "Region",
  "knowledge.builtinField.climate": "Climate",
  "knowledge.builtinField.scale": "Scale",
  "knowledge.builtinField.landmarks": "Landmarks",
  "knowledge.builtinField.atmosphere": "Atmosphere",
  "knowledge.builtinField.when": "When",
  "knowledge.builtinField.where": "Where",
  "knowledge.builtinField.participants": "Participants",
  "knowledge.builtinField.outcome": "Outcome",
  "knowledge.builtinField.ongoing": "Ongoing",
  "knowledge.builtinField.owner": "Owner",
  "knowledge.builtinField.origin": "Origin",
  "knowledge.builtinField.material": "Material",
  "knowledge.builtinField.powers": "Powers / use",
  "knowledge.builtinField.status": "Status",
  "knowledge.builtinField.leader": "Leader",
  "knowledge.builtinField.headquarters": "Headquarters",
  "knowledge.builtinField.purpose": "Purpose",
  "knowledge.builtinField.membersNote": "Members",
  "knowledge.builtinField.domain": "Domain",
  "knowledge.builtinField.severity": "Severity",
  "knowledge.builtinField.exceptions": "Exceptions",
  "knowledge.builtinField.consequences": "Consequences",
  "knowledge.builtinField.publiclyKnown": "Publicly known",

  "knowledge.page.note": "Open a project to manage its types and entries.",
  "knowledge.mode.aria": "Knowledge entrance",
  "knowledge.mode.projects": "Projects",
  "knowledge.mode.library": "Library",
  "knowledge.library.page.note":
    "Browse entries from every project. Open one to edit it in Knowledge.",
  "knowledge.library.filters.project": "Project",
  "knowledge.library.filters.projectAll": "All projects",
  "knowledge.library.filters.type": "Type",
  "knowledge.library.filters.typeAll": "All types",
  "knowledge.library.filters.search": "Search name or summary",
  "knowledge.library.empty": "No knowledge entries match these filters.",
  "knowledge.library.loading": "Loading library…",
  "knowledge.library.openInKnowledge": "Open",
  "knowledge.library.column.project": "Project",
  "knowledge.library.column.type": "Type",
  "knowledge.library.column.updated": "Updated",

  "knowledge.workspace.back": "Back to projects",
  "knowledge.workspace.aria.types": "Knowledge types",
  "knowledge.workspace.aria.tags": "Knowledge tags",
  "knowledge.workspace.aria.entries": "Knowledge entries",
  "knowledge.workspace.aria.detail": "Entry detail",
  "knowledge.workspace.aria.graph": "Relationship graph",
  "knowledge.workspace.showFilters": "Show filters",
  "knowledge.workspace.hideFilters": "Hide filters",
  "knowledge.workspace.showEntries": "Show entries",
  "knowledge.workspace.hideEntries": "Hide entries",
  "knowledge.workspace.showDetail": "Show detail",
  "knowledge.workspace.hideDetail": "Hide detail",
  "knowledge.workspace.showGraph": "Show relationship graph",
  "knowledge.workspace.hideGraph": "Hide relationship graph",
  "knowledge.workspace.archivedNotice":
    "This project is archived. Editing is disabled.",
  "knowledge.graph.open": "Relationship graph",
  "knowledge.graph.title": "Relationship graph",
  "knowledge.graph.aria": "Project relationship network",
  "knowledge.graph.loading": "Loading graph…",
  "knowledge.graph.empty": "No relationships to show yet.",
  "knowledge.graph.includeSuggestions": "Show suggestions",
  "knowledge.graph.relayout": "Relayout",
  "knowledge.graph.pinHint": "Double-click to pin",
  "knowledge.graph.pinnedHint": "Pinned — double-click to release",
  "knowledge.graph.pin": "Pin position",
  "knowledge.graph.unpin": "Unpin",
  "knowledge.graph.kind.entry": "Entry",
  "knowledge.graph.kind.chapter": "Chapter",
  "knowledge.graph.edge.formal": "Linked",
  "knowledge.graph.edge.suggested": "Suggested",
  "knowledge.graph.listTitle": "Connections",
  "knowledge.graph.listAria": "Relationship adjacency list",
  "knowledge.split.resizeFilters": "Resize filters pane",
  "knowledge.split.resizeDetail": "Resize detail pane",
  "knowledge.split.resizeGraph": "Resize relationship graph pane",
  "knowledge.split.resizeBodyTags": "Resize body and tags panels",
  "knowledge.split.resizeTagsRelationships":
    "Resize tags and relationships panels",

  "knowledge.types.title": "Types",
  "knowledge.types.new": "New type",
  "knowledge.types.loading": "Loading types…",
  "knowledge.types.all": "All types",
  "knowledge.types.list": "Types",
  "knowledge.types.empty":
    "No knowledge types yet. New projects start with defaults, or add your own.",
  "knowledge.types.selected": "Selected type",
  "knowledge.types.create": "Create type",
  "knowledge.types.edit": "Edit type",
  "knowledge.types.nameRequired": "Type name is required.",
  "knowledge.types.schemaBlocked":
    "This type’s field schema cannot be edited until the stored JSON is fixed. Saving is disabled so the schema is not overwritten.",
  "knowledge.types.schemaInvalidPrefix":
    "Stored schema is invalid and cannot be edited safely:",
  "knowledge.types.schemaInvalid":
    "Stored schema is invalid and cannot be edited safely: {reason}",
  "knowledge.types.deleteTitle": "Delete type",
  "knowledge.types.deleteConfirm": "Delete type “{name}”?",
  "knowledge.types.deleteConfirmWithEntries":
    "Delete type “{name}”? It has {count} entries. Entries using this type will also be deleted.",

  "knowledge.fields.title": "Fields",
  "knowledge.fields.aria": "Fields",
  "knowledge.section.fieldCount": "{count} fields",
  "knowledge.section.tagCount": "{count}",
  "knowledge.section.relationshipCount": "{count}",
  "knowledge.fields.add": "Add field",
  "knowledge.fields.note":
    "Only entries of this type use these fields. Deleting a field here does not erase existing entry values.",
  "knowledge.fields.empty": "No fields yet.",
  "knowledge.fields.key": "Key",
  "knowledge.fields.label": "Display name",
  "knowledge.fields.type": "Type",
  "knowledge.fields.keyLocked": "Existing field keys cannot be changed",
  "knowledge.fields.moveUp": "Move up",
  "knowledge.fields.moveDown": "Move down",
  "knowledge.fields.remove": "Remove",
  "knowledge.fields.removeTitle": "Remove field",
  "knowledge.fields.type.text": "Text",
  "knowledge.fields.type.textarea": "Long text",
  "knowledge.fields.type.number": "Number",
  "knowledge.fields.type.boolean": "Boolean",
  "knowledge.fields.keyRequired": "Field {index}: key is required.",
  "knowledge.fields.labelRequired":
    "Field {index}: display name is required.",
  "knowledge.fields.duplicateKey": "Duplicate field key: {key}",

  "knowledge.entries.title": "Entries",
  "knowledge.entries.new": "New entry",
  "knowledge.entries.loading": "Loading entries…",
  "knowledge.entries.empty.title": "No entries",
  "knowledge.entries.empty.description":
    "Create a knowledge entry for this project.",
  "knowledge.entries.create": "Create knowledge entry",
  "knowledge.entries.nameRequired": "Entry name is required.",
  "knowledge.entries.selectType": "Select a knowledge type.",
  "knowledge.entries.deleteConfirm":
    "Delete entry “{name}”? This cannot be undone.",
  "knowledge.entries.deleteConfirmWithRelationships":
    "Delete entry “{name}”? It has {count} relationships, which will also be removed.",
  "knowledge.entries.deleteTitle": "Delete entry",
  "knowledge.entries.deleting": "Deleting…",
  "knowledge.entries.mismatch": "Entry does not belong to this project.",
  "knowledge.entries.loadingOne": "Loading entry…",
  "knowledge.entries.nothing.title": "Nothing selected",
  "knowledge.entries.nothing.description":
    "Select an entry to inspect and edit.",
  "knowledge.entries.detail": "Detail",
  "knowledge.entries.unsaved": "Unsaved changes",
  "knowledge.entries.saved": "Saved",
  "knowledge.entries.summary": "Summary",
  "knowledge.entries.content": "Content",
  "knowledge.entries.charCount": "{count} characters",
  "knowledge.entries.customFieldsBlocked":
    "Custom fields cannot be saved safely: {reason} Saving is disabled so the stored JSON is not overwritten.",
  "knowledge.entries.unsafeSave":
    "Cannot save while custom fields data is unsafe: {reason}",
  "knowledge.entries.customFields.typeNotFound":
    "The knowledge type for this entry could not be found.",
  "knowledge.entries.customFields.invalidSchema":
    "The knowledge type schema is invalid ({reason}).",
  "knowledge.entries.customFields.invalidData":
    "Stored custom fields data is invalid ({reason}).",

  "knowledge.schema.invalidJson": "Schema is not valid JSON.",
  "knowledge.schema.rootNotObject": "Schema root must be a JSON object.",
  "knowledge.schema.missingFields": "Schema must include a fields array.",
  "knowledge.schema.unsupportedProperty":
    "Schema contains an unsupported property.",
  "knowledge.schema.fieldsNotArray": "Schema fields must be an array.",
  "knowledge.schema.fieldNotObject": "Each schema field must be a JSON object.",
  "knowledge.schema.fieldMissingProperty":
    "A schema field is missing a required property.",
  "knowledge.schema.fieldPropertyNotString":
    "A schema field property must be a string.",
  "knowledge.schema.fieldPropertyEmpty":
    "A schema field property must not be empty.",
  "knowledge.schema.unsupportedType": "A schema field has an unsupported type.",
  "knowledge.schema.duplicateKey": "Schema has a duplicate field key.",
  "knowledge.schema.keyEmpty": "A schema field key must not be empty.",
  "knowledge.schema.labelEmpty": "A schema field display name must not be empty.",
  "knowledge.schema.generic": "Schema is invalid.",
  "knowledge.customFields.invalidJson": "Custom fields are not valid JSON.",
  "knowledge.customFields.rootNotObject":
    "Custom fields root must be a JSON object.",
  "knowledge.customFields.generic": "Custom fields data is invalid.",

  "knowledge.tags.title": "Tags",
  "knowledge.tags.new": "New tag",
  "knowledge.tags.loading": "Loading tags…",
  "knowledge.tags.all": "All tags",
  "knowledge.tags.empty": "No tags yet.",
  "knowledge.tags.selected": "Selected tag",
  "knowledge.tags.create": "Create tag",
  "knowledge.tags.rename": "Rename tag",
  "knowledge.tags.renameTitle": "Rename",
  "knowledge.tags.nameRequired": "Tag name is required.",
  "knowledge.tags.deleteTitle": "Delete tag",
  "knowledge.tags.deleteConfirm": "Delete tag “{name}”?",
  "knowledge.tags.deleteConfirmUsed":
    "Delete tag “{name}”? It is used by {entries}. Those entries will keep their content; only the tag link will be removed.",
  "knowledge.tags.entryCountOne": "1 entry",
  "knowledge.tags.entryCountMany": "{count} entries",
  "knowledge.tags.onEntry.empty": "No tags on this entry.",
  "knowledge.tags.onEntry.aria": "Entry tags",
  "knowledge.tags.add": "Add tag",
  "knowledge.tags.addPlaceholder": "Add tag…",
  "knowledge.tags.noMore": "No more tags to add",
  "knowledge.tags.remove": "Remove {name}",

  "knowledge.relationships.title": "Relationships",
  "knowledge.relationships.aria": "Entry relationships",
  "knowledge.relationships.loading": "Loading relationships…",
  "knowledge.relationships.empty": "No relationships on this entry.",
  "knowledge.relationships.addEntry": "Add entry relationship…",
  "knowledge.relationships.addChapter": "Add chapter relationship…",
  "knowledge.relationships.outgoing": "Points to",
  "knowledge.relationships.incoming": "From",
  "knowledge.relationships.mutual": "Mutual",
  "knowledge.relationships.kind.entry": "Entry",
  "knowledge.relationships.kind.chapter": "Chapter",
  "knowledge.relationships.type.mentions": "Mentions",
  "knowledge.relationships.type.relatedTo": "Related",
  "knowledge.relationships.typePair": "{outgoing} ↔ {incoming}",
  "knowledge.relationships.acceptedSuggestion": "From suggestion: {reason}",
  "knowledge.relationships.reasonShort.chapterMentions": "chapter mentions name",
  "knowledge.relationships.reasonShort.otherMentions": "other mentions this entry",
  "knowledge.relationships.reasonShort.focusMentions": "this entry mentions other",
  "knowledge.relationships.reasonShort.sameType": "same type",
  "knowledge.relationships.reasonShort.sharedTags": "shared tags",
  "knowledge.relationships.deleteTitle": "Delete relationship",
  "knowledge.relationships.deleteConfirm":
    "Delete {direction} relationship “{type}” with {kind} “{name}”?",
  "knowledge.relationships.deleteConfirmMutual":
    "Delete the mutual “{type}” relationship with {kind} “{name}” (both directions)?",

  "knowledge.suggestions.title": "Possible links",
  "knowledge.suggestions.aria": "Suggested relationships",
  "knowledge.suggestions.loading": "Finding related items…",
  "knowledge.suggestions.empty": "No suggestions yet.",
  "knowledge.suggestions.accept": "Link",
  "knowledge.suggestions.dismiss": "Dismiss",
  "knowledge.suggestions.kind.entry": "Entry",
  "knowledge.suggestions.kind.chapter": "Chapter",
  "knowledge.suggestions.reason.chapterMentionsName":
    "Chapter “{chapter_title}” mentions “{name}”",
  "knowledge.suggestions.reason.otherMentionsName":
    "“{other_name}” mentions “{name}”",
  "knowledge.suggestions.reason.focusMentionsName":
    "This entry mentions “{name}”",
  "knowledge.suggestions.reason.sameType":
    "Same knowledge type as “{other_name}”",
  "knowledge.suggestions.reason.sharedTags":
    "Shares {count} tag(s) with “{other_name}”",
  "knowledge.suggestions.reason.fallback": "Suggested link ({code})",

  "search.title": "Search project",
  "search.keyword": "Keyword",
  "search.placeholder": "Search chapters and knowledge…",
  "search.aria.keyword": "Search keyword",
  "search.loading": "Searching…",
  "search.hint": "Type a keyword to search this project.",
  "search.empty": "No results.",
  "search.kind.chapter": "Chapter",
  "search.kind.knowledge": "Knowledge",
  "search.field.title": "Title",
  "search.field.content": "Content",
  "search.field.name": "Name",
  "search.field.summary": "Summary",

  "askAi.title": "Ask AI",
  "askAi.subtitle": "Ask about this project",
  "askAi.question": "Question",
  "askAi.placeholder": "Ask about characters, plot, or notes…",
  "askAi.aria.question": "Question for AI",
  "askAi.ask": "Ask",
  "askAi.asking": "Asking…",
  "askAi.hint": "Ask about this project's saved chapters and notes.",
  "askAi.noAnswer": "No answer came back.",
  "askAi.disclaimer": "AI answers can be wrong — check them against the sources below.",
  "askAi.aria.answer": "AI answer",
  "askAi.sources.title": "Sources",
  "askAi.sources.empty": "No sources were used for this answer.",
  "askAi.sources.opening": "Opening…",
  "askAi.sources.kind.chapter": "Chapter",
  "askAi.sources.kind.knowledge": "Knowledge",

  "simulation.page.note":
    "Story Simulation uses characters from this project's knowledge base.",
  "simulation.workspace.back": "Back to projects",
  "simulation.workspace.title": "Story Simulation",
  "simulation.split.resizeSessions": "Resize sessions pane",
  "simulation.split.resizeSide": "Resize side pane",
  "simulation.workspace.showSessions": "Show sessions",
  "simulation.workspace.hideSessions": "Hide sessions",
  "simulation.workspace.showThread": "Show thread",
  "simulation.workspace.hideThread": "Hide thread",
  "simulation.workspace.showSettings": "Show settings",
  "simulation.workspace.hideSettings": "Hide settings",
  "simulation.settings.title": "Settings",
  "simulation.settings.aria": "Session settings",
  "simulation.settings.emptySession.description":
    "Select or create a session to edit director notes, scene settings, and memory.",
  "simulation.sessions.title": "Sessions",
  "simulation.sessions.empty": "No sessions yet. Create one to begin.",
  "simulation.sessions.new": "New session",
  "simulation.sessions.showArchived": "Show archived sessions",
  "simulation.sessions.rename": "Rename",
  "simulation.sessions.archive": "Archive session",
  "simulation.sessions.unarchive": "Unarchive session",
  "simulation.sessions.archived": "Archived",
  "simulation.sessions.delete": "Delete session",
  "simulation.sessions.deleteConfirmTitle": "Delete this session?",
  "simulation.sessions.deleteConfirmMessage":
    "This permanently removes the session, cast, and message history. This cannot be undone.",
  "simulation.sessions.untitled": "Untitled session",
  "simulation.sessions.updated": "Updated {time}",
  "simulation.sessions.archivedNotice":
    "This session is archived. You can view history, but sending new turns is disabled.",
  "simulation.create.title": "New simulation session",
  "simulation.create.name": "Title",
  "simulation.create.mode": "Mode",
  "simulation.create.sceneBrief": "Scene brief",
  "simulation.create.sceneBriefPlaceholder": "Setting, mood, or starting situation…",
  "simulation.sessionInstructions.title": "Session director notes",
  "simulation.sessionInstructions.hint":
    "Ongoing guidance for the AI. Not spoken dialogue. Separate from the scene brief.",
  "simulation.sessionInstructions.placeholder":
    "e.g. Keep the cast restrained; do not casually change personalities…",
  "simulation.sessionInstructions.save": "Save director notes",
  "simulation.create.submit": "Create",
  "simulation.create.modesComingSoon":
    "Scene Simulation and Interactive Story are not available yet.",
  "simulation.create.interactiveComingSoon":
    "Interactive Story is not available yet.",
  "simulation.mode.roleplay": "Roleplay",
  "simulation.mode.character_rp": "Roleplay",
  "simulation.mode.multi_rp": "Roleplay",
  "simulation.mode.scene": "Scene Simulation",
  "simulation.mode.interactive": "Interactive story (coming soon)",
  "simulation.mode.hint.roleplay":
    "Add one or more characters. With one cast member the AI plays that role; with several it can play the whole cast.",
  "simulation.mode.hint.character_rp":
    "Add one or more characters. With one cast member the AI plays that role; with several it can play the whole cast.",
  "simulation.mode.hint.multi_rp":
    "Add one or more characters. With one cast member the AI plays that role; with several it can play the whole cast.",
  "simulation.mode.hint.scene":
    "Set a scene and cast. The AI narrates the environment and plays all cast members; you intervene as director or observer.",
  "simulation.sceneConfig.title": "Scene settings",
  "simulation.sceneConfig.createHint":
    "Fields may be left blank. Location and background are recommended.",
  "simulation.sceneConfig.editHint":
    "Changes apply to later turns only. Existing messages and cast snapshots are not rewritten.",
  "simulation.sceneConfig.castRequired":
    "Choose at least one character before sending.",
  "simulation.sceneConfig.castOptionalAtCreate":
    "You can create the session first and add cast later. At least one character is required before sending.",
  "simulation.sceneConfig.save": "Save scene settings",
  "simulation.sceneConfig.location": "Location",
  "simulation.sceneConfig.locationPlaceholder": "Where does this happen?",
  "simulation.sceneConfig.time": "Time",
  "simulation.sceneConfig.timePlaceholder": "When / what time of day?",
  "simulation.sceneConfig.atmosphere": "Atmosphere",
  "simulation.sceneConfig.atmospherePlaceholder": "Mood, weather, tone…",
  "simulation.sceneConfig.background": "Background",
  "simulation.sceneConfig.backgroundPlaceholder": "What happened before this beat?",
  "simulation.sceneConfig.objective": "Objective",
  "simulation.sceneConfig.objectivePlaceholder": "What should this scene move toward?",
  "simulation.sceneConfig.conflict": "Conflict",
  "simulation.sceneConfig.conflictPlaceholder": "Main tension or obstacle…",
  "simulation.sceneConfig.constraints": "Constraints",
  "simulation.sceneConfig.constraintsPlaceholder":
    "Hard limits for this scene (tone, facts, taboo moves)…",
  "simulation.cast.title": "Cast",
  "simulation.cast.empty": "No characters yet.",
  "simulation.cast.add": "Add character",
  "simulation.cast.remove": "Remove",
  "simulation.cast.refresh": "Refresh snapshot",
  "simulation.cast.refreshFailed": "Could not refresh this character snapshot.",
  "simulation.cast.needAtLeastOne": "Add at least one character before sending.",
  "simulation.cast.needOne": "Add at least one character before sending.",
  "simulation.cast.needTwo": "Add at least one character before sending.",
  "simulation.cast.pickerTitle": "Choose a character",
  "simulation.cast.scope": "Source",
  "simulation.cast.scopeProject": "This project",
  "simulation.cast.scopeLibrary": "Library",
  "simulation.cast.search": "Search by name",
  "simulation.cast.type": "Knowledge type",
  "simulation.cast.noCandidates": "No matching characters.",
  "simulation.cast.snapshotSummary": "Snapshot",
  "simulation.cast.fromProject": "From {project}",
  "simulation.messages.empty": "No messages yet. Choose a cast, then send the first line.",
  "simulation.thread.empty.title": "Ready when you are",
  "simulation.thread.empty.description":
    "Pick a session on the left, or create one to begin.",
  "simulation.cast.emptySession.title": "No session selected",
  "simulation.cast.emptySession.description":
    "Select or create a session to manage the cast here.",
  "simulation.messages.you": "You",
  "simulation.messages.director": "Director",
  "simulation.messages.generating": "Generating…",
  "simulation.messages.cancelled": "Cancelled",
  "simulation.messages.error": "Generation failed",
  "simulation.messages.interrupted": "Interrupted",
  "simulation.input.userLine": "Your line",
  "simulation.input.placeholder": "Write the next line…",
  "simulation.input.writerIntervention": "Your intervention",
  "simulation.input.writerInterventionPlaceholder":
    "What should happen this beat — or send with director notes alone…",
  "simulation.input.sceneAdvanceCue": "(Advance per turn director notes)",
  "simulation.input.turnInstructions": "Turn director notes",
  "simulation.input.turnInstructionsPlaceholder":
    "e.g. Have A challenge B; do not reveal the secret this beat…",
  "simulation.input.turnInstructionsHint":
    "Applies only to this send. Not spoken as dialogue. In Scene Simulation you can send with this field alone.",
  "simulation.input.send": "Send",
  "simulation.input.sending": "Sending…",
  "simulation.input.cancel": "Stop",
  "simulation.input.cancelHint": "Stops using the reply after it returns (network may finish).",
  "simulation.versions.regenerate": "Regenerate",
  "simulation.versions.regenerating": "Regenerating…",
  "simulation.versions.continue": "Continue",
  "simulation.versions.continuing": "Continuing…",
  "simulation.versions.editResend": "Edit & Resend",
  "simulation.versions.editResending": "Resending…",
  "simulation.versions.editTitle": "Edit latest input",
  "simulation.versions.editCancel": "Cancel edit",
  "simulation.versions.editSubmit": "Resend",
  "simulation.versions.label": "Version {current} of {total}",
  "simulation.versions.prev": "Previous version",
  "simulation.versions.next": "Next version",
  "simulation.error.regenerate": "Could not regenerate this reply.",
  "simulation.error.continue": "Could not continue this reply.",
  "simulation.error.editResend": "Could not resend the edited turn.",
  "simulation.context.summaryOk": "Context: within budget",
  "simulation.context.summaryTrimmed": "Context: trimmed or omitted this turn",
  "simulation.context.note":
    "Shows what this turn’s model request used. Not saved after refresh.",
  "simulation.context.system": "System rules",
  "simulation.context.sessionInstructions": "Session director notes",
  "simulation.context.turnInstructions": "Turn director notes",
  "simulation.context.sceneBrief": "Scene brief",
  "simulation.context.sceneConfig": "Scene settings",
  "simulation.context.userText": "Your line",
  "simulation.context.cards": "Character cards",
  "simulation.context.perCardBudget": "(per card ≤ {n})",
  "simulation.context.history": "History",
  "simulation.context.messagesInjected": "messages injected",
  "simulation.context.dropped": "{n} dropped (oldest)",
  "simulation.context.singleMessageTruncated": "some lines truncated",
  "simulation.context.truncated": "truncated",
  "simulation.context.memory": "Scene memory",
  "simulation.context.memoryCount": "{n} memories",
  "simulation.context.cardDetail": "Cast injection",
  "simulation.context.cardsAllFull": "Every cast card was injected in full.",
  "simulation.context.card.full": "full",
  "simulation.context.card.truncatedDetail": "detail truncated",
  "simulation.context.card.identityOnly": "identity only",
  "simulation.context.card.omitted": "omitted",
  "simulation.context.card.identityIncomplete": "identity incomplete",
  "simulation.storyLength": "Story length",
  "simulation.storyLength.hint":
    "Expected scale for this Scene. It guides future memory strategy; it does not end the story.",
  "simulation.storyLength.sessionHint":
    "Affects later memory-management strategy only. Changing it does not end the story or delete existing memories.",
  "simulation.storyLength.save": "Save story length",
  "simulation.storyLength.short": "Short",
  "simulation.storyLength.medium": "Medium",
  "simulation.storyLength.long": "Long",
  "simulation.storyLength.short.detail":
    "Best for short pieces, single scenes, or simple events.",
  "simulation.storyLength.medium.detail":
    "Best for a standard plot with a clear arc of development.",
  "simulation.storyLength.long.detail":
    "Best for multi-stage, ongoing long-form scenes.",
  "simulation.memory.title": "Scene memories",
  "simulation.memory.mode": "Memory mode",
  "simulation.memory.modeHint":
    "Inherit uses the Settings default. Off skips extraction and injection. Auto/Hybrid add an extra model call after eligible Scene turns (possible extra cost).",
  "simulation.memory.mode.inherit": "Inherit",
  "simulation.memory.mode.auto": "Auto",
  "simulation.memory.mode.hybrid": "Hybrid",
  "simulation.memory.mode.off": "Off",
  "simulation.memory.saveMode": "Save memory mode",
  "simulation.memory.showInactive": "Show other timeline memories",
  "simulation.memory.empty": "No memories yet.",
  "simulation.memory.confirmedTitle": "Confirmed memories",
  "simulation.memory.candidatesTitle": "Pending candidates",
  "simulation.memory.candidatesEmpty": "No pending candidates.",
  "simulation.memory.candidatesCount": "{n} pending",
  "simulation.memory.confirm": "Confirm",
  "simulation.memory.confirmEdit": "Save & confirm",
  "simulation.memory.dismiss": "Dismiss",
  "simulation.memory.candidateHint":
    "Candidates stay out of Scene context until confirmed.",
  "simulation.memory.extract.running": "Extracting memories…",
  "simulation.memory.extract.completed":
    "Extraction finished ({n} new).",
  "simulation.memory.extract.failed": "Memory extraction failed.",
  "simulation.memory.extract.retry": "Retry extraction",
  "simulation.memory.extract.loadError":
    "Could not load extraction status.",
  "simulation.memory.origin.ai_auto": "AI auto",
  "simulation.memory.origin.ai_confirmed": "AI confirmed",
  "simulation.memory.origin.user_confirmed": "Edited & confirmed",
  "simulation.memory.origin.user_created": "Manual",
  "simulation.memory.origin.user_edited": "Edited",
  "simulation.memory.kind": "Kind",
  "simulation.memory.kind.event": "Event",
  "simulation.memory.kind.fact": "Fact",
  "simulation.memory.kind.object": "Object",
  "simulation.memory.kind.decision": "Decision",
  "simulation.memory.content": "Content",
  "simulation.memory.subject": "Subject",
  "simulation.memory.subjectOptional": "Subject",
  "simulation.memory.sourceVersion": "Source v{n}",
  "simulation.memory.sourceUnknown": "Source version unknown",
  "simulation.memory.onTimeline": "On active timeline",
  "simulation.memory.offTimeline": "Other timeline",
  "simulation.memory.create": "Add memory",
  "simulation.memory.showCreate": "Add memory manually",
  "simulation.memory.hideCreate": "Hide add form",
  "simulation.memory.createHint":
    "Needs a complete active assistant reply to attach as source.",
  "simulation.memory.edit": "Edit",
  "simulation.memory.save": "Save memory",
  "simulation.memory.cancelEdit": "Cancel",
  "simulation.memory.delete": "Delete",
  "simulation.memory.deleteConfirmTitle": "Delete this memory?",
  "simulation.memory.deleteConfirmMessage":
    "The memory will be removed from injection. This can be undone only by creating it again.",
  "simulation.memory.loadError": "Could not load scene memories.",
  "simulation.memory.saveError": "Could not save this memory.",
  "simulation.memory.candidateError": "Could not update this candidate.",
  "simulation.error.noProject": "Open a project to use Story Simulation.",
  "simulation.error.loadSessions": "Could not load sessions.",
  "simulation.error.loadMessages": "Could not load messages.",
  "simulation.error.send": "Could not send this turn.",
  "simulation.error.provider":
    "AI provider is not ready. Enable a provider and save an API key in Settings.",
  "simulation.error.busy": "This session is already generating a reply.",
  "simulation.error.sessionGone": "This session no longer exists.",
  "simulation.error.archived":
    "This session is archived and cannot accept new turns.",
  "simulation.rename.title": "Rename session",
} as const;

export type MessageKey = keyof typeof enUS;
