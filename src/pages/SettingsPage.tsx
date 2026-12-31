import { useEffect, useId, useRef, useState, type ReactNode } from "react";
import { open, save } from "@tauri-apps/plugin-dialog";
import { BackupPasswordDialog } from "../components/BackupPasswordDialog";
import { CloudBackupSection } from "../components/CloudBackupSection";
import { ConfirmDialog } from "../components/ConfirmDialog";
import { Icon, type IconName } from "../components/Icon";
import { Switch } from "../components/Switch";
import {
  getAgentPanelExpanded,
  setAndPersistAgentPanelExpanded,
  subscribeAgentPanelExpanded,
} from "../features/agent/agentPanelStore";
import { useLocale, useT, type MessageKey } from "../i18n";
import {
  getAgentAllowRelationshipWrites,
  setAndPersistAgentAllowRelationshipWrites,
  subscribeAgentAllowRelationshipWrites,
} from "../preferences/agentRelationshipsStore";
import {
  AUTOSAVE_DELAY_PRESETS_MS,
  getAutosaveDelayMs,
  isAutosaveDelayMs,
  setAndPersistAutosaveDelayMs,
  subscribeAutosaveDelayMs,
  type AutosaveDelayMs,
} from "../preferences/autosaveDelayStore";
import {
  getAutosaveEnabled,
  setAndPersistAutosaveEnabled,
  subscribeAutosaveEnabled,
} from "../preferences/autosaveStore";
import {
  getCustomEditorFontDisplayName,
  importAndApplyCustomEditorFont,
  removeCustomEditorFont,
  subscribeCustomEditorFontDisplayName,
} from "../preferences/customEditorFont";
import {
  EDITOR_FONT_FAMILIES,
  getEditorFontFamily,
  getEditorFontScale,
  getEditorLineHeight,
  isEditorFontFamily,
  isEditorFontScale,
  isEditorLineHeight,
  setAndPersistEditorFontFamily,
  setAndPersistEditorFontScale,
  setAndPersistEditorLineHeight,
  subscribeEditorFontFamily,
  subscribeEditorFontScale,
  subscribeEditorLineHeight,
  type EditorFontFamily,
  type EditorFontScale,
  type EditorLineHeight,
} from "../preferences/editorTypographyStore";
import {
  getFindCaseSensitive,
  setAndPersistFindCaseSensitive,
  subscribeFindCaseSensitive,
} from "../preferences/findCaseSensitiveStore";
import {
  FOCUS_IDLE_THRESHOLD_PRESETS_MS,
  getFocusIdleThresholdMs,
  isFocusIdleThresholdMs,
  setAndPersistFocusIdleThresholdMs,
  subscribeFocusIdleThresholdMs,
  type FocusIdleThresholdMs,
} from "../preferences/focusIdleThresholdStore";
import {
  getFocusRingVisible,
  setAndPersistFocusRingVisible,
  subscribeFocusRingVisible,
} from "../preferences/focusRingVisibleStore";
import {
  getSimulationGlobalMemoryMode,
  isSimulationGlobalMemoryMode,
  setAndPersistSimulationGlobalMemoryMode,
  subscribeSimulationGlobalMemoryMode,
} from "../preferences/simulationMemoryModeStore";
import {
  getThemePreference,
  setAndPersistThemePreference,
  subscribeThemePreference,
  type ThemePreference,
} from "../preferences/themeStore";
import {
  getUiFontSize,
  isUiFontSize,
  setAndPersistUiFontSize,
  subscribeUiFontSize,
  type UiFontSize,
} from "../preferences/uiFontSizeStore";
import {
  getMinimizeOnClose,
  setAndPersistMinimizeOnClose,
  subscribeMinimizeOnClose,
} from "../preferences/minimizeOnCloseStore";
import {
  getUpdateCheckOnStartup,
  setAndPersistUpdateCheckOnStartup,
  subscribeUpdateCheckOnStartup,
} from "../preferences/updateCheckStore";
import { requestManualUpdateCheck } from "../features/update/updateHostBridge";
import {
  KNOWLEDGE_DETAIL_OPEN_KEY,
  KNOWLEDGE_ENTRIES_OPEN_KEY,
  KNOWLEDGE_FILTERS_OPEN_KEY,
  KNOWLEDGE_GRAPH_OPEN_KEY,
  SIMULATION_SESSIONS_OPEN_KEY,
  SIMULATION_SETTINGS_OPEN_KEY,
  SIMULATION_THREAD_OPEN_KEY,
  WRITING_OUTLINE_OPEN_KEY,
  WRITING_PROPERTIES_OPEN_KEY,
  readWorkspacePaneDefaults,
  resetWorkspaceLayout,
  setAndPersistWorkspacePaneFlag,
  subscribeWorkspaceLayoutChanged,
  type WorkspacePaneDefaults,
} from "../preferences/workspaceLayoutStore";
import { backupDatabase } from "../services/backup";
import { openAppDataDir, openFeedbackUrl } from "../services/appData";
import {
  exportEncryptedBackup,
  importEncryptedBackup,
  verifyEncryptedBackupPassword,
} from "../services/encryptedBackup";
import { restoreDatabase } from "../services/restore";
import type {
  EncryptedBackupExportReport,
  RestoreReport,
} from "../types/commands";
import type { SimulationGlobalMemoryMode } from "../types/simulation";
import { AccountSettingsSection } from "./AccountSettingsSection";
import { AiProviderSettingsSection } from "./AiProviderSettingsSection";
import {
  defaultBackupFileName,
  defaultEncryptedBackupFileName,
  encryptedRestoreConfirmMessage,
  formatDataOpError,
  formatEncryptedBackupSuccess,
  formatRestoreSuccess,
  restoreConfirmMessage,
  type DataOpKind,
} from "./settingsDataOps";
import {
  applyLanguageSelection,
  LANGUAGE_OPTIONS,
} from "./settingsLanguage";
import {
  filterSettingsSearchCatalog,
  matchingSettingsSections,
  normalizeSettingsQuery,
  type SettingsSearchEntry,
  type SettingsSectionId,
} from "./settingsSearch";
import packageJson from "../../package.json";

const APP_VERSION = packageJson.version;

type DataOpStatus =
  | { kind: "idle" }
  | {
      kind: "loading";
      action: "backup" | "restore" | "encryptedBackup" | "encryptedRestore";
    }
  | { kind: "ok"; action: "backup" }
  | { kind: "ok"; action: "restore"; report: RestoreReport }
  | {
      kind: "ok";
      action: "encryptedBackup";
      report: EncryptedBackupExportReport;
    }
  | { kind: "error"; op: DataOpKind; error: unknown };

type EncryptedPasswordPrompt =
  | { mode: "export"; path: string }
  | { mode: "import"; path: string };

const AUTOSAVE_DELAY_LABEL_KEYS: Record<AutosaveDelayMs, MessageKey> = {
  1000: "settings.editor.autosaveDelay.1s",
  2000: "settings.editor.autosaveDelay.2s",
  5000: "settings.editor.autosaveDelay.5s",
  10000: "settings.editor.autosaveDelay.10s",
};

const FOCUS_IDLE_THRESHOLD_LABEL_KEYS: Record<
  FocusIdleThresholdMs,
  MessageKey
> = {
  60000: "settings.workspace.focusIdle.1m",
  120000: "settings.workspace.focusIdle.2m",
  300000: "settings.workspace.focusIdle.5m",
  600000: "settings.workspace.focusIdle.10m",
};

const SECTION_NAV_LABEL_KEYS: Record<SettingsSectionId, MessageKey> = {
  general: "settings.nav.general",
  editor: "settings.nav.editor",
  workspace: "settings.nav.workspace",
  ai: "settings.nav.ai",
  account: "settings.nav.account",
  data: "settings.nav.data",
  about: "settings.nav.about",
};

export type SettingsPageProps = {
  onRestoreSucceeded: () => void;
  onRestoreBusyChange: (busy: boolean) => void;
};

export function SettingsPage({
  onRestoreSucceeded,
  onRestoreBusyChange,
}: SettingsPageProps) {
  const t = useT();
  const { locale, setLocale } = useLocale();
  const [section, setSection] = useState<SettingsSectionId>("general");
  const [searchQuery, setSearchQuery] = useState("");
  const searchInputId = useId();
  const [theme, setTheme] = useState<ThemePreference>(() => getThemePreference());
  const [uiFontSize, setUiFontSize] = useState<UiFontSize>(() =>
    getUiFontSize(),
  );
  const [minimizeOnClose, setMinimizeOnClose] = useState(() =>
    getMinimizeOnClose(),
  );
  const [updateCheckOnStartup, setUpdateCheckOnStartup] = useState(() =>
    getUpdateCheckOnStartup(),
  );
  const [updateCheckBusy, setUpdateCheckBusy] = useState(false);
  const [updateCheckStatus, setUpdateCheckStatus] = useState<string | null>(
    null,
  );
  const [autosaveEnabled, setAutosaveEnabled] = useState(() =>
    getAutosaveEnabled(),
  );
  const [autosaveDelayMs, setAutosaveDelayMs] = useState(() =>
    getAutosaveDelayMs(),
  );
  const [fontFamily, setFontFamily] = useState<EditorFontFamily>(() =>
    getEditorFontFamily(),
  );
  const [customFontName, setCustomFontName] = useState<string | null>(() =>
    getCustomEditorFontDisplayName(),
  );
  const [fontImportBusy, setFontImportBusy] = useState(false);
  const [fontImportError, setFontImportError] = useState(false);
  const [fontScale, setFontScale] = useState<EditorFontScale>(() =>
    getEditorFontScale(),
  );
  const [lineHeight, setLineHeight] = useState<EditorLineHeight>(() =>
    getEditorLineHeight(),
  );
  const [findCaseSensitive, setFindCaseSensitive] = useState(() =>
    getFindCaseSensitive(),
  );
  const [paneDefaults, setPaneDefaults] = useState<WorkspacePaneDefaults>(() =>
    readWorkspacePaneDefaults(),
  );
  const [focusRingVisible, setFocusRingVisible] = useState(() =>
    getFocusRingVisible(),
  );
  const [focusIdleThresholdMs, setFocusIdleThresholdMs] = useState(() =>
    getFocusIdleThresholdMs(),
  );
  const [layoutResetFlash, setLayoutResetFlash] = useState(false);
  const [agentPanelExpanded, setAgentPanelExpanded] = useState(() =>
    getAgentPanelExpanded(),
  );
  const [allowRelationshipWrites, setAllowRelationshipWrites] = useState(() =>
    getAgentAllowRelationshipWrites(),
  );
  const [sceneMemoryMode, setSceneMemoryMode] =
    useState<SimulationGlobalMemoryMode>(() =>
      getSimulationGlobalMemoryMode(),
    );
  const [dataOp, setDataOp] = useState<DataOpStatus>({ kind: "idle" });
  const [restoreConfirmPath, setRestoreConfirmPath] = useState<string | null>(
    null,
  );
  const [encryptedPasswordPrompt, setEncryptedPasswordPrompt] =
    useState<EncryptedPasswordPrompt | null>(null);
  const [encryptedPasswordError, setEncryptedPasswordError] = useState<
    string | null
  >(null);
  const [encryptedRestoreConfirm, setEncryptedRestoreConfirm] = useState<{
    path: string;
    password: string;
  } | null>(null);
  const [openFolderBusy, setOpenFolderBusy] = useState(false);
  const [openFolderError, setOpenFolderError] = useState(false);
  const [feedbackBusy, setFeedbackBusy] = useState(false);
  const [feedbackError, setFeedbackError] = useState(false);
  const [cloudBusy, setCloudBusy] = useState(false);
  const dataBusyRef = useRef(false);
  const autosaveSwitchId = useId();
  const autosaveHintId = useId();
  const findCaseSwitchId = useId();
  const findCaseHintId = useId();
  const agentPanelSwitchId = useId();
  const agentPanelHintId = useId();
  const relWritesSwitchId = useId();
  const relWritesHintId = useId();

  useEffect(() => {
    return subscribeThemePreference(setTheme);
  }, []);

  useEffect(() => {
    return subscribeUiFontSize(setUiFontSize);
  }, []);

  useEffect(() => {
    return subscribeUpdateCheckOnStartup(setUpdateCheckOnStartup);
  }, []);

  useEffect(() => {
    return subscribeMinimizeOnClose(setMinimizeOnClose);
  }, []);

  useEffect(() => {
    return subscribeSimulationGlobalMemoryMode(setSceneMemoryMode);
  }, []);

  useEffect(() => {
    return subscribeAutosaveEnabled(setAutosaveEnabled);
  }, []);

  useEffect(() => {
    return subscribeAutosaveDelayMs(setAutosaveDelayMs);
  }, []);

  useEffect(() => {
    return subscribeEditorFontFamily(setFontFamily);
  }, []);

  useEffect(() => {
    return subscribeCustomEditorFontDisplayName(setCustomFontName);
  }, []);

  useEffect(() => {
    return subscribeEditorFontScale(setFontScale);
  }, []);

  useEffect(() => {
    return subscribeEditorLineHeight(setLineHeight);
  }, []);

  useEffect(() => {
    return subscribeFindCaseSensitive(setFindCaseSensitive);
  }, []);

  useEffect(() => {
    return subscribeFocusRingVisible(setFocusRingVisible);
  }, []);

  useEffect(() => {
    return subscribeFocusIdleThresholdMs(setFocusIdleThresholdMs);
  }, []);

  useEffect(() => {
    return subscribeAgentPanelExpanded(setAgentPanelExpanded);
  }, []);

  useEffect(() => {
    return subscribeAgentAllowRelationshipWrites(setAllowRelationshipWrites);
  }, []);

  useEffect(() => {
    return subscribeWorkspaceLayoutChanged(() => {
      setPaneDefaults(readWorkspacePaneDefaults());
    });
  }, []);

  function sqliteFilter() {
    return {
      name: t("settings.data.sqliteFilter"),
      extensions: ["sqlite", "db"],
    };
  }

  function opbackupFilter() {
    return {
      name: t("settings.data.encrypted.filter"),
      extensions: ["opbackup"],
    };
  }

  const dataBusy = dataOp.kind === "loading";
  const dialogBusy =
    dataBusy ||
    cloudBusy ||
    encryptedPasswordPrompt != null ||
    encryptedRestoreConfirm != null ||
    restoreConfirmPath != null;

  async function runBackup() {
    if (dataBusyRef.current || dialogBusy) {
      return;
    }
    dataBusyRef.current = true;
    setDataOp({ kind: "loading", action: "backup" });
    try {
      const path = await save({
        title: t("settings.data.backupDialogTitle"),
        filters: [sqliteFilter()],
        defaultPath: defaultBackupFileName(),
      });
      if (path === null) {
        setDataOp({ kind: "idle" });
        return;
      }
      await backupDatabase(path);
      setDataOp({ kind: "ok", action: "backup" });
    } catch (error) {
      setDataOp({ kind: "error", op: "backup", error });
    } finally {
      dataBusyRef.current = false;
    }
  }

  async function runRestore() {
    if (dataBusyRef.current || dialogBusy) {
      return;
    }
    try {
      const selected = await open({
        title: t("settings.data.restoreDialogTitle"),
        multiple: false,
        directory: false,
        filters: [sqliteFilter()],
      });
      if (selected === null) {
        return;
      }
      const path =
        typeof selected === "string" ? selected : (selected[0] ?? null);
      if (path === null) {
        return;
      }
      setRestoreConfirmPath(path);
    } catch (error) {
      setDataOp({ kind: "error", op: "restore", error });
    }
  }

  async function confirmRestore() {
    if (restoreConfirmPath == null || dataBusyRef.current) {
      return;
    }
    const path = restoreConfirmPath;
    dataBusyRef.current = true;
    setDataOp({ kind: "loading", action: "restore" });
    onRestoreBusyChange(true);
    try {
      const report = await restoreDatabase(path);
      setRestoreConfirmPath(null);
      onRestoreSucceeded();
      setDataOp({ kind: "ok", action: "restore", report });
    } catch (error) {
      setDataOp({ kind: "error", op: "restore", error });
    } finally {
      dataBusyRef.current = false;
      onRestoreBusyChange(false);
    }
  }

  async function runEncryptedExport() {
    if (dataBusyRef.current || dialogBusy) {
      return;
    }
    try {
      const path = await save({
        title: t("settings.data.encrypted.exportDialogTitle"),
        filters: [opbackupFilter()],
        defaultPath: defaultEncryptedBackupFileName(),
      });
      if (path === null) {
        return;
      }
      setEncryptedPasswordError(null);
      setEncryptedPasswordPrompt({ mode: "export", path });
    } catch (error) {
      setDataOp({ kind: "error", op: "encryptedBackup", error });
    }
  }

  async function runEncryptedImport() {
    if (dataBusyRef.current || dialogBusy) {
      return;
    }
    try {
      const selected = await open({
        title: t("settings.data.encrypted.importDialogTitle"),
        multiple: false,
        directory: false,
        filters: [opbackupFilter()],
      });
      if (selected === null) {
        return;
      }
      const path =
        typeof selected === "string" ? selected : (selected[0] ?? null);
      if (path === null) {
        return;
      }
      setEncryptedPasswordError(null);
      setEncryptedPasswordPrompt({ mode: "import", path });
    } catch (error) {
      setDataOp({ kind: "error", op: "encryptedRestore", error });
    }
  }

  async function submitEncryptedPassword(password: string) {
    if (encryptedPasswordPrompt == null || dataBusyRef.current) {
      return;
    }
    const prompt = encryptedPasswordPrompt;
    if (prompt.mode === "import") {
      dataBusyRef.current = true;
      setEncryptedPasswordError(null);
      setDataOp({ kind: "loading", action: "encryptedRestore" });
      try {
        await verifyEncryptedBackupPassword(prompt.path, password);
        setEncryptedPasswordPrompt(null);
        setEncryptedPasswordError(null);
        setDataOp({ kind: "idle" });
        setEncryptedRestoreConfirm({ path: prompt.path, password });
      } catch (error) {
        setEncryptedPasswordError(
          formatDataOpError(error, "encryptedRestore", locale),
        );
        setDataOp({ kind: "idle" });
      } finally {
        dataBusyRef.current = false;
      }
      return;
    }

    dataBusyRef.current = true;
    setEncryptedPasswordError(null);
    setDataOp({ kind: "loading", action: "encryptedBackup" });
    try {
      const report = await exportEncryptedBackup(prompt.path, password);
      setEncryptedPasswordPrompt(null);
      setDataOp({ kind: "ok", action: "encryptedBackup", report });
    } catch (error) {
      setEncryptedPasswordError(
        formatDataOpError(error, "encryptedBackup", locale),
      );
      setDataOp({ kind: "idle" });
    } finally {
      dataBusyRef.current = false;
    }
  }

  async function confirmEncryptedRestore() {
    if (encryptedRestoreConfirm == null || dataBusyRef.current) {
      return;
    }
    const { path, password } = encryptedRestoreConfirm;
    dataBusyRef.current = true;
    setDataOp({ kind: "loading", action: "encryptedRestore" });
    onRestoreBusyChange(true);
    try {
      const report = await importEncryptedBackup(path, password);
      setEncryptedRestoreConfirm(null);
      onRestoreSucceeded();
      setDataOp({
        kind: "ok",
        action: "restore",
        report: report.restore,
      });
    } catch (error) {
      setDataOp({ kind: "error", op: "encryptedRestore", error });
    } finally {
      dataBusyRef.current = false;
      onRestoreBusyChange(false);
    }
  }

  async function handleOpenDataFolder() {
    if (openFolderBusy) {
      return;
    }
    setOpenFolderBusy(true);
    setOpenFolderError(false);
    try {
      await openAppDataDir();
    } catch {
      setOpenFolderError(true);
    } finally {
      setOpenFolderBusy(false);
    }
  }

  async function handleCheckForUpdate() {
    if (updateCheckBusy) {
      return;
    }
    setUpdateCheckBusy(true);
    setUpdateCheckStatus(null);
    try {
      const result = await requestManualUpdateCheck();
      switch (result) {
        case "available":
          setUpdateCheckStatus(t("settings.about.update.found"));
          break;
        case "none":
          setUpdateCheckStatus(t("settings.about.update.upToDate"));
          break;
        case "busy":
          setUpdateCheckStatus(t("settings.about.update.busy"));
          break;
        case "unavailable":
        case "error":
        default:
          setUpdateCheckStatus(t("settings.about.update.failed"));
          break;
      }
    } catch {
      setUpdateCheckStatus(t("settings.about.update.failed"));
    } finally {
      setUpdateCheckBusy(false);
    }
  }

  async function handleOpenFeedback() {
    if (feedbackBusy) {
      return;
    }
    setFeedbackBusy(true);
    setFeedbackError(false);
    try {
      await openFeedbackUrl();
    } catch {
      setFeedbackError(true);
    } finally {
      setFeedbackBusy(false);
    }
  }

  function handleLanguageChange(next: string) {
    applyLanguageSelection(locale, next, setLocale);
  }

  function updatePaneDefault(
    key: string,
    field: keyof WorkspacePaneDefaults,
    value: boolean,
  ) {
    setAndPersistWorkspacePaneFlag(key, value);
    setPaneDefaults((prev) => ({ ...prev, [field]: value }));
  }

  function handleResetWorkspaceLayout() {
    const next = resetWorkspaceLayout();
    setPaneDefaults(next);
    setLayoutResetFlash(true);
    window.setTimeout(() => setLayoutResetFlash(false), 2500);
  }

  const navItems: {
    id: SettingsSectionId;
    icon: IconName;
    labelKey: MessageKey;
  }[] = [
    { id: "general", icon: "appearance", labelKey: "settings.nav.general" },
    { id: "editor", icon: "editor", labelKey: "settings.nav.editor" },
    { id: "workspace", icon: "panel", labelKey: "settings.nav.workspace" },
    { id: "ai", icon: "sparkles", labelKey: "settings.nav.ai" },
    { id: "account", icon: "user", labelKey: "settings.nav.account" },
    { id: "data", icon: "database", labelKey: "settings.nav.data" },
    { id: "about", icon: "info", labelKey: "settings.nav.about" },
  ];

  const normalizedSearch = normalizeSettingsQuery(searchQuery);
  const searchActive = normalizedSearch.length > 0;
  const searchHits = searchActive
    ? filterSettingsSearchCatalog(searchQuery, t)
    : [];
  const matchedSections = searchActive
    ? matchingSettingsSections(searchQuery, t)
    : null;
  const visibleNavItems =
    matchedSections === null
      ? navItems
      : navItems.filter((item) => matchedSections.has(item.id));

  function openSearchHit(entry: SettingsSearchEntry) {
    setSection(entry.section);
    setSearchQuery("");
  }

  return (
    <div className="page-stack settings-page">
      <div className="settings-shell">
        <nav className="settings-nav" aria-label={t("settings.nav.aria")}>
          <div className="settings-search">
            <label className="visually-hidden" htmlFor={searchInputId}>
              {t("settings.search.label")}
            </label>
            <div className="settings-search__field">
              <Icon name="search" size={14} className="settings-search__icon" />
              <input
                id={searchInputId}
                type="search"
                className="settings-search__input"
                value={searchQuery}
                placeholder={t("settings.search.placeholder")}
                autoComplete="off"
                spellCheck={false}
                onChange={(event) => setSearchQuery(event.target.value)}
              />
              {searchQuery ? (
                <button
                  type="button"
                  className="settings-search__clear"
                  aria-label={t("settings.search.clear")}
                  onClick={() => setSearchQuery("")}
                >
                  <Icon name="close" size={14} />
                </button>
              ) : null}
            </div>
          </div>
          {visibleNavItems.map((item) => (
            <button
              key={item.id}
              type="button"
              className={
                !searchActive && section === item.id
                  ? "settings-nav__item is-active"
                  : "settings-nav__item"
              }
              aria-current={
                !searchActive && section === item.id ? "page" : undefined
              }
              onClick={() => {
                setSection(item.id);
                setSearchQuery("");
              }}
            >
              <Icon name={item.icon} size={16} />
              <span>{t(item.labelKey)}</span>
            </button>
          ))}
        </nav>

        <div className="settings-main">
          {searchActive ? (
            <SettingsPanel
              title={t("settings.search.results")}
              description={
                searchHits.length === 0
                  ? t("settings.search.noResults", { query: searchQuery.trim() })
                  : t("settings.search.resultsHint")
              }
            >
              {searchHits.length > 0 ? (
                <ul className="settings-search-results">
                  {searchHits.map((entry) => (
                    <li key={entry.id}>
                      <button
                        type="button"
                        className="settings-search-results__item"
                        onClick={() => openSearchHit(entry)}
                      >
                        <span className="settings-search-results__label">
                          {t(entry.labelKey)}
                        </span>
                        <span className="settings-search-results__section">
                          {t(SECTION_NAV_LABEL_KEYS[entry.section])}
                        </span>
                      </button>
                    </li>
                  ))}
                </ul>
              ) : null}
            </SettingsPanel>
          ) : null}

          {!searchActive && section === "general" ? (
            <SettingsPanel
              title={t("settings.general.title")}
              description={t("settings.general.description")}
            >
              <div className="settings-stack">
                <SettingsSelectRow label={t("settings.appearance.theme")}>
                  <select
                    value={theme}
                    aria-label={t("settings.appearance.theme")}
                    onChange={(event) => {
                      const next = event.target.value;
                      if (
                        next === "light" ||
                        next === "dark" ||
                        next === "system"
                      ) {
                        setAndPersistThemePreference(next);
                      }
                    }}
                  >
                    <option value="light">
                      {t("settings.appearance.theme.light")}
                    </option>
                    <option value="dark">
                      {t("settings.appearance.theme.dark")}
                    </option>
                    <option value="system">
                      {t("settings.appearance.theme.system")}
                    </option>
                  </select>
                </SettingsSelectRow>
                <SettingsSelectRow
                  label={t("settings.appearance.uiFontSize")}
                  hint={t("settings.appearance.uiFontSizeHint")}
                  hintId="settings-ui-font-size-hint"
                >
                  <select
                    value={uiFontSize}
                    aria-label={t("settings.appearance.uiFontSize")}
                    aria-describedby="settings-ui-font-size-hint"
                    onChange={(event) => {
                      const next = event.target.value;
                      if (isUiFontSize(next)) {
                        setAndPersistUiFontSize(next);
                      }
                    }}
                  >
                    <option value="sm">
                      {t("settings.appearance.uiFontSize.sm")}
                    </option>
                    <option value="md">
                      {t("settings.appearance.uiFontSize.md")}
                    </option>
                    <option value="lg">
                      {t("settings.appearance.uiFontSize.lg")}
                    </option>
                    <option value="xl">
                      {t("settings.appearance.uiFontSize.xl")}
                    </option>
                  </select>
                </SettingsSelectRow>
                <SettingsSelectRow label={t("settings.language.label")}>
                  <select
                    value={locale}
                    aria-label={t("settings.language.aria")}
                    onChange={(event) =>
                      handleLanguageChange(event.target.value)
                    }
                  >
                    {LANGUAGE_OPTIONS.map((option) => (
                      <option key={option.value} value={option.value}>
                        {option.label}
                      </option>
                    ))}
                  </select>
                </SettingsSelectRow>
                <SettingsToggleRow
                  id="settings-minimize-on-close"
                  label={t("settings.window.minimizeOnClose")}
                  hint={t("settings.window.minimizeOnCloseHint")}
                  hintId="settings-minimize-on-close-hint"
                  checked={minimizeOnClose}
                  onCheckedChange={(value) => {
                    setAndPersistMinimizeOnClose(value);
                    setMinimizeOnClose(value);
                    void (async () => {
                      const {
                        ensureAppTray,
                        hideAppTray,
                        restoreMainWindowFromTray,
                      } = await import("../features/tray/appTray");
                      if (value) {
                        await ensureAppTray();
                      } else {
                        // Restore first so turning the option off cannot strand a hidden window.
                        await restoreMainWindowFromTray();
                        await hideAppTray();
                      }
                    })();
                  }}
                />
              </div>
            </SettingsPanel>
          ) : null}

          {!searchActive && section === "editor" ? (
            <SettingsPanel
              title={t("settings.editor.title")}
              description={t("settings.editor.description")}
            >
              <p className="settings-note">{t("settings.editor.note")}</p>
              <div className="settings-stack">
                <SettingsToggleRow
                  id={autosaveSwitchId}
                  label={t("settings.editor.autosaveEnabled")}
                  hint={t("settings.editor.autosaveHint")}
                  hintId={autosaveHintId}
                  checked={autosaveEnabled}
                  onCheckedChange={setAndPersistAutosaveEnabled}
                />
                <SettingsSelectRow
                  label={t("settings.editor.autosaveDelay")}
                  hint={t("settings.editor.autosaveDelayHint")}
                >
                  <select
                    value={String(autosaveDelayMs)}
                    disabled={!autosaveEnabled}
                    aria-label={t("settings.editor.autosaveDelay")}
                    onChange={(event) => {
                      const parsed = Number(event.target.value);
                      if (isAutosaveDelayMs(parsed)) {
                        setAndPersistAutosaveDelayMs(parsed);
                      }
                    }}
                  >
                    {AUTOSAVE_DELAY_PRESETS_MS.map((ms) => (
                      <option key={ms} value={String(ms)}>
                        {t(AUTOSAVE_DELAY_LABEL_KEYS[ms])}
                      </option>
                    ))}
                  </select>
                </SettingsSelectRow>
                <SettingsSelectRow label={t("settings.editor.fontFamily")}>
                  <select
                    value={
                      fontFamily === "custom" && !customFontName
                        ? "serif"
                        : fontFamily
                    }
                    aria-label={t("settings.editor.fontFamily")}
                    onChange={(event) => {
                      const next = event.target.value;
                      if (isEditorFontFamily(next)) {
                        setAndPersistEditorFontFamily(next);
                      }
                    }}
                  >
                    {EDITOR_FONT_FAMILIES.map((family) => (
                      <option key={family} value={family}>
                        {t(`settings.editor.fontFamily.${family}`)}
                      </option>
                    ))}
                    {customFontName ? (
                      <option value="custom">
                        {t("settings.editor.fontFamily.custom", {
                          name: customFontName,
                        })}
                      </option>
                    ) : null}
                  </select>
                </SettingsSelectRow>
                <div className="settings-row">
                  <div className="settings-row__copy">
                    <p className="settings-row__label">
                      {t("settings.editor.fontImport")}
                    </p>
                    <p className="settings-row__hint">
                      {t("settings.editor.fontImport.hint")}
                    </p>
                    {fontImportError ? (
                      <p className="settings-row__hint settings-row__hint--error">
                        {t("settings.editor.fontImport.failed")}
                      </p>
                    ) : null}
                  </div>
                  <div className="settings-row__control settings-row__control--actions">
                    <button
                      type="button"
                      className="button--secondary button--sm"
                      disabled={fontImportBusy}
                      onClick={() => {
                        void (async () => {
                          setFontImportError(false);
                          setFontImportBusy(true);
                          try {
                            const selected = await open({
                              multiple: false,
                              filters: [
                                {
                                  name: "Fonts",
                                  extensions: ["ttf", "otf", "woff", "woff2"],
                                },
                              ],
                            });
                            if (typeof selected !== "string" || !selected) {
                              return;
                            }
                            await importAndApplyCustomEditorFont(selected);
                          } catch {
                            setFontImportError(true);
                          } finally {
                            setFontImportBusy(false);
                          }
                        })();
                      }}
                    >
                      {t("settings.editor.fontImport")}
                    </button>
                    {customFontName ? (
                      <button
                        type="button"
                        className="button--secondary button--sm"
                        disabled={fontImportBusy}
                        onClick={() => {
                          void (async () => {
                            setFontImportError(false);
                            setFontImportBusy(true);
                            try {
                              await removeCustomEditorFont();
                            } catch {
                              setFontImportError(true);
                            } finally {
                              setFontImportBusy(false);
                            }
                          })();
                        }}
                      >
                        {t("settings.editor.fontRemove")}
                      </button>
                    ) : null}
                  </div>
                </div>
                <SettingsSelectRow label={t("settings.editor.fontScale")}>
                  <select
                    value={fontScale}
                    aria-label={t("settings.editor.fontScale")}
                    onChange={(event) => {
                      const next = event.target.value;
                      if (isEditorFontScale(next)) {
                        setAndPersistEditorFontScale(next);
                      }
                    }}
                  >
                    <option value="sm">
                      {t("settings.editor.fontScale.sm")}
                    </option>
                    <option value="md">
                      {t("settings.editor.fontScale.md")}
                    </option>
                    <option value="lg">
                      {t("settings.editor.fontScale.lg")}
                    </option>
                  </select>
                </SettingsSelectRow>
                <SettingsSelectRow label={t("settings.editor.lineHeight")}>
                  <select
                    value={lineHeight}
                    aria-label={t("settings.editor.lineHeight")}
                    onChange={(event) => {
                      const next = event.target.value;
                      if (isEditorLineHeight(next)) {
                        setAndPersistEditorLineHeight(next);
                      }
                    }}
                  >
                    <option value="compact">
                      {t("settings.editor.lineHeight.compact")}
                    </option>
                    <option value="comfortable">
                      {t("settings.editor.lineHeight.comfortable")}
                    </option>
                  </select>
                </SettingsSelectRow>
                <SettingsToggleRow
                  id={findCaseSwitchId}
                  label={t("settings.editor.findCaseSensitive")}
                  hint={t("settings.editor.findCaseSensitiveHint")}
                  hintId={findCaseHintId}
                  checked={findCaseSensitive}
                  onCheckedChange={setAndPersistFindCaseSensitive}
                />
              </div>
            </SettingsPanel>
          ) : null}

          {!searchActive && section === "workspace" ? (
            <SettingsPanel
              title={t("settings.workspace.title")}
              description={t("settings.workspace.description")}
            >
              <p className="settings-note">{t("settings.workspace.note")}</p>
              <div className="settings-subsection">
                <h3 className="settings-subsection__title">
                  {t("settings.workspace.writingGroup")}
                </h3>
                <div className="settings-stack">
                  <SettingsToggleRow
                    label={t("settings.workspace.writingOutline")}
                    checked={paneDefaults.writingOutlineOpen}
                    onCheckedChange={(value) =>
                      updatePaneDefault(
                        WRITING_OUTLINE_OPEN_KEY,
                        "writingOutlineOpen",
                        value,
                      )
                    }
                  />
                  <SettingsToggleRow
                    label={t("settings.workspace.writingProperties")}
                    checked={paneDefaults.writingPropertiesOpen}
                    onCheckedChange={(value) =>
                      updatePaneDefault(
                        WRITING_PROPERTIES_OPEN_KEY,
                        "writingPropertiesOpen",
                        value,
                      )
                    }
                  />
                  <SettingsToggleRow
                    label={t("settings.workspace.focusRing")}
                    checked={focusRingVisible}
                    onCheckedChange={(value) =>
                      setAndPersistFocusRingVisible(value)
                    }
                  />
                  <SettingsSelectRow
                    label={t("settings.workspace.focusIdle")}
                    hint={t("settings.workspace.focusIdleHint")}
                  >
                    <select
                      value={String(focusIdleThresholdMs)}
                      aria-label={t("settings.workspace.focusIdle")}
                      onChange={(event) => {
                        const parsed = Number(event.target.value);
                        if (isFocusIdleThresholdMs(parsed)) {
                          setAndPersistFocusIdleThresholdMs(parsed);
                        }
                      }}
                    >
                      {FOCUS_IDLE_THRESHOLD_PRESETS_MS.map((ms) => (
                        <option key={ms} value={String(ms)}>
                          {t(FOCUS_IDLE_THRESHOLD_LABEL_KEYS[ms])}
                        </option>
                      ))}
                    </select>
                  </SettingsSelectRow>
                </div>
              </div>
              <div className="settings-subsection">
                <h3 className="settings-subsection__title">
                  {t("settings.workspace.knowledgeGroup")}
                </h3>
                <div className="settings-stack">
                  <SettingsToggleRow
                    label={t("settings.workspace.knowledgeFilters")}
                    checked={paneDefaults.knowledgeFiltersOpen}
                    onCheckedChange={(value) =>
                      updatePaneDefault(
                        KNOWLEDGE_FILTERS_OPEN_KEY,
                        "knowledgeFiltersOpen",
                        value,
                      )
                    }
                  />
                  <SettingsToggleRow
                    label={t("settings.workspace.knowledgeEntries")}
                    checked={paneDefaults.knowledgeEntriesOpen}
                    onCheckedChange={(value) =>
                      updatePaneDefault(
                        KNOWLEDGE_ENTRIES_OPEN_KEY,
                        "knowledgeEntriesOpen",
                        value,
                      )
                    }
                  />
                  <SettingsToggleRow
                    label={t("settings.workspace.knowledgeDetail")}
                    checked={paneDefaults.knowledgeDetailOpen}
                    onCheckedChange={(value) =>
                      updatePaneDefault(
                        KNOWLEDGE_DETAIL_OPEN_KEY,
                        "knowledgeDetailOpen",
                        value,
                      )
                    }
                  />
                  <SettingsToggleRow
                    label={t("settings.workspace.knowledgeGraph")}
                    checked={paneDefaults.knowledgeGraphOpen}
                    onCheckedChange={(value) =>
                      updatePaneDefault(
                        KNOWLEDGE_GRAPH_OPEN_KEY,
                        "knowledgeGraphOpen",
                        value,
                      )
                    }
                  />
                </div>
              </div>
              <div className="settings-subsection">
                <h3 className="settings-subsection__title">
                  {t("settings.workspace.simulationGroup")}
                </h3>
                <div className="settings-stack">
                  <SettingsToggleRow
                    label={t("settings.workspace.simulationSessions")}
                    checked={paneDefaults.simulationSessionsOpen}
                    onCheckedChange={(value) =>
                      updatePaneDefault(
                        SIMULATION_SESSIONS_OPEN_KEY,
                        "simulationSessionsOpen",
                        value,
                      )
                    }
                  />
                  <SettingsToggleRow
                    label={t("settings.workspace.simulationThread")}
                    checked={paneDefaults.simulationThreadOpen}
                    onCheckedChange={(value) =>
                      updatePaneDefault(
                        SIMULATION_THREAD_OPEN_KEY,
                        "simulationThreadOpen",
                        value,
                      )
                    }
                  />
                  <SettingsToggleRow
                    label={t("settings.workspace.simulationSettings")}
                    checked={paneDefaults.simulationSettingsOpen}
                    onCheckedChange={(value) =>
                      updatePaneDefault(
                        SIMULATION_SETTINGS_OPEN_KEY,
                        "simulationSettingsOpen",
                        value,
                      )
                    }
                  />
                </div>
              </div>
              <div className="settings-actions">
                <button
                  type="button"
                  className="button--ghost"
                  onClick={handleResetWorkspaceLayout}
                >
                  {t("settings.workspace.reset")}
                </button>
              </div>
              {layoutResetFlash ? (
                <p className="status status--ok">
                  {t("settings.workspace.resetDone")}
                </p>
              ) : null}
            </SettingsPanel>
          ) : null}

          {!searchActive && section === "ai" ? (
            <SettingsPanel
              title={t("settings.nav.ai")}
              description={t("settings.ai.sectionDescription")}
            >
              <div className="settings-subsection">
                <h3 className="settings-subsection__title">
                  {t("settings.ai.agentGroup")}
                </h3>
                <div className="settings-stack">
                  <SettingsToggleRow
                    id={agentPanelSwitchId}
                    label={t("settings.ai.agentPanelExpanded")}
                    hint={t("settings.ai.agentPanelExpandedHint")}
                    hintId={agentPanelHintId}
                    checked={agentPanelExpanded}
                    onCheckedChange={setAndPersistAgentPanelExpanded}
                  />
                  <SettingsToggleRow
                    id={relWritesSwitchId}
                    label={t("settings.ai.allowRelationshipWrites")}
                    hint={t("settings.ai.allowRelationshipWritesHint")}
                    hintId={relWritesHintId}
                    checked={allowRelationshipWrites}
                    onCheckedChange={setAndPersistAgentAllowRelationshipWrites}
                  />
                  <SettingsSelectRow
                    label={t("settings.ai.sceneMemoryMode")}
                    hint={t("settings.ai.sceneMemoryModeHint")}
                  >
                    <select
                      value={sceneMemoryMode}
                      aria-label={t("settings.ai.sceneMemoryMode")}
                      onChange={(event) => {
                        const next = event.target.value;
                        if (isSimulationGlobalMemoryMode(next)) {
                          setAndPersistSimulationGlobalMemoryMode(next);
                        }
                      }}
                    >
                      <option value="auto">
                        {t("settings.ai.sceneMemoryMode.auto")}
                      </option>
                      <option value="hybrid">
                        {t("settings.ai.sceneMemoryMode.hybrid")}
                      </option>
                    </select>
                  </SettingsSelectRow>
                </div>
              </div>
              <AiProviderSettingsSection />
            </SettingsPanel>
          ) : null}

          {!searchActive && section === "account" ? (
            <SettingsPanel
              title={t("settings.account.title")}
              description={t("settings.account.description")}
            >
              <AccountSettingsSection />
            </SettingsPanel>
          ) : null}

          {!searchActive && section === "data" ? (
            <SettingsPanel
              title={t("settings.data.title")}
              description={t("settings.data.description")}
            >
              <div className="settings-stack">
                <div className="settings-row">
                  <div className="settings-row__copy">
                    <p className="settings-row__label">
                      {t("settings.data.local.title")}
                    </p>
                    <p className="settings-row__hint">
                      {t("settings.data.local.hint")}
                    </p>
                  </div>
                  <div className="settings-row__control settings-row__control--actions">
                    <button
                      type="button"
                      className="button--secondary button--sm"
                      disabled={dialogBusy}
                      onClick={() => void runBackup()}
                    >
                      {t("settings.data.backup")}
                    </button>
                    <button
                      type="button"
                      className="button--secondary button--sm"
                      disabled={dialogBusy}
                      onClick={() => void runRestore()}
                    >
                      {t("settings.data.restore")}
                    </button>
                  </div>
                </div>
                <div className="settings-row">
                  <div className="settings-row__copy">
                    <p className="settings-row__label">
                      {t("settings.data.encrypted.sectionTitle")}
                    </p>
                    <p className="settings-row__hint">
                      {t("settings.data.encrypted.sectionNote")}
                    </p>
                  </div>
                  <div className="settings-row__control settings-row__control--actions">
                    <button
                      type="button"
                      className="button--secondary button--sm"
                      disabled={dialogBusy}
                      onClick={() => void runEncryptedExport()}
                    >
                      {t("settings.data.encrypted.export")}
                    </button>
                    <button
                      type="button"
                      className="button--secondary button--sm"
                      disabled={dialogBusy}
                      onClick={() => void runEncryptedImport()}
                    >
                      {t("settings.data.encrypted.import")}
                    </button>
                  </div>
                </div>
                <div className="settings-row">
                  <div className="settings-row__copy">
                    <p className="settings-row__label">
                      {t("settings.data.files.title")}
                    </p>
                    <p className="settings-row__hint">
                      {t("settings.data.files.hint")}
                    </p>
                  </div>
                  <div className="settings-row__control settings-row__control--actions">
                    <button
                      type="button"
                      className="button--ghost button--sm"
                      disabled={openFolderBusy}
                      onClick={() => void handleOpenDataFolder()}
                    >
                      {openFolderBusy
                        ? t("settings.data.openFolderBusy")
                        : t("settings.data.openFolder")}
                    </button>
                  </div>
                </div>
              </div>
              {openFolderError ? (
                <p className="status status--error">
                  {t("settings.data.openFolderError")}
                </p>
              ) : null}
              <DataOpView status={dataOp} />
              <CloudBackupSection
                busy={dialogBusy}
                onBusyChange={setCloudBusy}
                onRestoreSucceeded={onRestoreSucceeded}
              />
            </SettingsPanel>
          ) : null}

          {!searchActive && section === "about" ? (
            <SettingsPanel
              title={t("settings.about.title")}
              description={t("settings.about.description")}
            >
              <div className="settings-about">
                <div className="settings-about__identity">
                  <div className="settings-about__brand">
                    <p className="settings-about__name">Virelai</p>
                    <span
                      className="settings-about__version"
                      title={t("settings.about.version")}
                    >
                      {t("settings.about.version")} {APP_VERSION}
                    </span>
                  </div>
                  <p className="settings-about__tagline">
                    {t("settings.about.focusValue")}
                  </p>
                </div>

                <div className="settings-about__legal">
                  <p className="settings-about__legal-title">
                    {t("settings.about.legal.title")}
                  </p>
                  <p className="settings-about__legal-body">
                    {t("settings.about.legal.body")}
                  </p>
                </div>

                <div className="settings-stack">
                  <SettingsToggleRow
                    id="settings-update-check-startup"
                    label={t("settings.about.update.checkOnStartup")}
                    hint={t("settings.about.update.checkOnStartupHint")}
                    hintId="settings-update-check-startup-hint"
                    checked={updateCheckOnStartup}
                    onCheckedChange={(value) => {
                      setAndPersistUpdateCheckOnStartup(value);
                      setUpdateCheckOnStartup(value);
                    }}
                  />
                  <div className="settings-row settings-row--about-feedback">
                    <div className="settings-row__copy">
                      <p className="settings-row__label">
                        {t("settings.about.update.title")}
                      </p>
                      <p className="settings-row__hint">
                        {t("settings.about.update.hint")}
                      </p>
                    </div>
                    <div className="settings-row__control settings-row__control--actions">
                      <button
                        type="button"
                        className="button--secondary button--sm"
                        disabled={updateCheckBusy || dialogBusy}
                        onClick={() => void handleCheckForUpdate()}
                      >
                        {updateCheckBusy
                          ? t("settings.about.update.checking")
                          : t("settings.about.update.check")}
                      </button>
                    </div>
                  </div>
                  {updateCheckStatus ? (
                    <p className="settings-note" role="status">
                      {updateCheckStatus}
                    </p>
                  ) : null}
                  <div className="settings-row settings-row--about-feedback">
                    <div className="settings-row__copy">
                      <p className="settings-row__label">
                        {t("settings.about.feedback.title")}
                      </p>
                      <p className="settings-row__hint">
                        {t("settings.about.feedback.hint")}
                      </p>
                    </div>
                    <div className="settings-row__control settings-row__control--actions">
                      <button
                        type="button"
                        className="button--secondary button--sm"
                        disabled={feedbackBusy}
                        onClick={() => void handleOpenFeedback()}
                      >
                        {t("settings.about.feedback.action")}
                      </button>
                    </div>
                  </div>
                </div>
                {feedbackError ? (
                  <p className="status status--error">
                    {t("settings.about.feedback.error")}
                  </p>
                ) : null}
              </div>
            </SettingsPanel>
          ) : null}
        </div>
      </div>

      {restoreConfirmPath != null ? (
        <ConfirmDialog
          title={t("settings.data.restoreDialogTitle")}
          message={restoreConfirmMessage(locale)}
          confirmLabel={
            dataBusy && dataOp.kind === "loading" && dataOp.action === "restore"
              ? t("settings.data.restoring")
              : t("settings.data.restore")
          }
          busy={dataBusy}
          danger
          onCancel={() => {
            if (!dataBusy) {
              setRestoreConfirmPath(null);
            }
          }}
          onConfirm={() => void confirmRestore()}
        />
      ) : null}

      {encryptedPasswordPrompt != null ? (
        <BackupPasswordDialog
          mode={encryptedPasswordPrompt.mode}
          busy={
            dataBusy &&
            dataOp.kind === "loading" &&
            (dataOp.action === "encryptedBackup" ||
              dataOp.action === "encryptedRestore")
          }
          errorMessage={encryptedPasswordError}
          onCancel={() => {
            if (!dataBusy) {
              setEncryptedPasswordPrompt(null);
              setEncryptedPasswordError(null);
            }
          }}
          onSubmit={(password) => void submitEncryptedPassword(password)}
        />
      ) : null}

      {encryptedRestoreConfirm != null ? (
        <ConfirmDialog
          title={t("settings.data.encrypted.importDialogTitle")}
          message={encryptedRestoreConfirmMessage(locale)}
          confirmLabel={
            dataBusy &&
            dataOp.kind === "loading" &&
            dataOp.action === "encryptedRestore"
              ? t("settings.data.encrypted.importing")
              : t("settings.data.encrypted.importConfirm")
          }
          busy={dataBusy}
          danger
          onCancel={() => {
            if (!dataBusy) {
              setEncryptedRestoreConfirm(null);
            }
          }}
          onConfirm={() => void confirmEncryptedRestore()}
        />
      ) : null}
    </div>
  );
}

function SettingsPanel({
  title,
  description,
  children,
}: {
  title: string;
  description: string;
  children: ReactNode;
}) {
  return (
    <section className="settings-panel">
      <header className="settings-panel__head">
        <h2 className="settings-panel__title">{title}</h2>
        <p className="settings-panel__description">{description}</p>
      </header>
      <div className="settings-panel__body">{children}</div>
    </section>
  );
}

function SettingsToggleRow({
  id,
  label,
  hint,
  hintId,
  checked,
  onCheckedChange,
}: {
  id?: string;
  label: string;
  hint?: string;
  hintId?: string;
  checked: boolean;
  onCheckedChange: (value: boolean) => void;
}) {
  const generatedId = useId();
  const switchId = id ?? generatedId;
  return (
    <div className="settings-row">
      <div className="settings-row__copy">
        <label className="settings-row__label" htmlFor={switchId}>
          {label}
        </label>
        {hint ? (
          <p className="settings-row__hint" id={hintId}>
            {hint}
          </p>
        ) : null}
      </div>
      <Switch
        id={switchId}
        checked={checked}
        aria-describedby={hintId}
        onCheckedChange={onCheckedChange}
      />
    </div>
  );
}

function SettingsSelectRow({
  label,
  hint,
  hintId,
  children,
}: {
  label: string;
  hint?: string;
  hintId?: string;
  children: ReactNode;
}) {
  return (
    <div className="settings-row settings-row--select">
      <div className="settings-row__copy">
        <span className="settings-row__label">{label}</span>
        {hint ? (
          <p className="settings-row__hint" id={hintId}>
            {hint}
          </p>
        ) : null}
      </div>
      <div className="settings-row__control">{children}</div>
    </div>
  );
}

function DataOpView({ status }: { status: DataOpStatus }) {
  const t = useT();
  const { locale } = useLocale();

  if (status.kind === "idle") {
    return <p className="status">{t("settings.data.idle")}</p>;
  }
  if (status.kind === "loading") {
    const loadingCopy =
      status.action === "backup"
        ? t("settings.data.backingUp")
        : status.action === "encryptedBackup"
          ? t("settings.data.encrypted.exporting")
          : status.action === "encryptedRestore"
            ? t("settings.data.encrypted.importing")
            : t("settings.data.restoring");
    return <p className="status">{loadingCopy}</p>;
  }
  if (status.kind === "error") {
    return (
      <p className="status status--error">
        {formatDataOpError(status.error, status.op, locale)}
      </p>
    );
  }
  if (status.action === "backup") {
    return (
      <p className="status status--ok">{t("settings.data.backupSuccess")}</p>
    );
  }
  if (status.action === "encryptedBackup") {
    return (
      <p className="status status--ok">
        {formatEncryptedBackupSuccess(status.report, locale)}
      </p>
    );
  }
  return (
    <p className="status status--ok">
      {formatRestoreSuccess(status.report, locale)}
    </p>
  );
}
