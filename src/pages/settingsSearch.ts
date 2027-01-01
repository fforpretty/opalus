import type { MessageKey } from "../i18n";

export type SettingsSectionId =
  | "general"
  | "editor"
  | "workspace"
  | "ai"
  | "account"
  | "data"
  | "about";

export type SettingsSearchEntry = {
  id: string;
  section: SettingsSectionId;
  /** Primary label shown in results. */
  labelKey: MessageKey;
  /** Extra text included in matching (hints, descriptions, aliases). */
  termKeys?: readonly MessageKey[];
};

/**
 * Searchable settings index. Keep labels/hints in sync with Settings UI copy.
 * Section-level keys ensure the whole group matches even without a specific row.
 */
export const SETTINGS_SEARCH_CATALOG: readonly SettingsSearchEntry[] = [
  // General
  {
    id: "general",
    section: "general",
    labelKey: "settings.nav.general",
    termKeys: ["settings.general.title", "settings.general.description"],
  },
  {
    id: "theme",
    section: "general",
    labelKey: "settings.appearance.theme",
    termKeys: [
      "settings.appearance.theme.light",
      "settings.appearance.theme.dark",
      "settings.appearance.theme.system",
    ],
  },
  {
    id: "ui-font-size",
    section: "general",
    labelKey: "settings.appearance.uiFontSize",
    termKeys: ["settings.appearance.uiFontSizeHint"],
  },
  {
    id: "language",
    section: "general",
    labelKey: "settings.language.label",
  },
  {
    id: "minimize-on-close",
    section: "general",
    labelKey: "settings.window.minimizeOnClose",
    termKeys: ["settings.window.minimizeOnCloseHint"],
  },

  // Editor
  {
    id: "editor",
    section: "editor",
    labelKey: "settings.nav.editor",
    termKeys: ["settings.editor.title", "settings.editor.description"],
  },
  {
    id: "autosave",
    section: "editor",
    labelKey: "settings.editor.autosaveEnabled",
    termKeys: ["settings.editor.autosaveHint"],
  },
  {
    id: "autosave-delay",
    section: "editor",
    labelKey: "settings.editor.autosaveDelay",
    termKeys: ["settings.editor.autosaveDelayHint"],
  },
  {
    id: "font-family",
    section: "editor",
    labelKey: "settings.editor.fontFamily",
    termKeys: [
      "settings.editor.fontFamily.serif",
      "settings.editor.fontFamily.sans",
      "settings.editor.fontFamily.song",
      "settings.editor.fontFamily.kai",
      "settings.editor.fontFamily.hei",
      "settings.editor.fontImport",
      "settings.editor.fontImport.hint",
      "settings.editor.fontRemove",
    ],
  },
  {
    id: "font-scale",
    section: "editor",
    labelKey: "settings.editor.fontScale",
  },
  {
    id: "line-height",
    section: "editor",
    labelKey: "settings.editor.lineHeight",
  },
  {
    id: "find-case",
    section: "editor",
    labelKey: "settings.editor.findCaseSensitive",
    termKeys: ["settings.editor.findCaseSensitiveHint"],
  },

  // Workspace
  {
    id: "workspace",
    section: "workspace",
    labelKey: "settings.nav.workspace",
    termKeys: [
      "settings.workspace.title",
      "settings.workspace.description",
      "settings.workspace.note",
    ],
  },
  {
    id: "writing-outline",
    section: "workspace",
    labelKey: "settings.workspace.writingOutline",
    termKeys: ["settings.workspace.writingGroup"],
  },
  {
    id: "writing-properties",
    section: "workspace",
    labelKey: "settings.workspace.writingProperties",
    termKeys: ["settings.workspace.writingGroup"],
  },
  {
    id: "focus-ring",
    section: "workspace",
    labelKey: "settings.workspace.focusRing",
    termKeys: ["settings.workspace.writingGroup"],
  },
  {
    id: "focus-idle",
    section: "workspace",
    labelKey: "settings.workspace.focusIdle",
    termKeys: [
      "settings.workspace.focusIdleHint",
      "settings.workspace.writingGroup",
    ],
  },
  {
    id: "knowledge-filters",
    section: "workspace",
    labelKey: "settings.workspace.knowledgeFilters",
    termKeys: ["settings.workspace.knowledgeGroup"],
  },
  {
    id: "knowledge-entries",
    section: "workspace",
    labelKey: "settings.workspace.knowledgeEntries",
    termKeys: ["settings.workspace.knowledgeGroup"],
  },
  {
    id: "knowledge-detail",
    section: "workspace",
    labelKey: "settings.workspace.knowledgeDetail",
    termKeys: ["settings.workspace.knowledgeGroup"],
  },
  {
    id: "knowledge-graph",
    section: "workspace",
    labelKey: "settings.workspace.knowledgeGraph",
    termKeys: ["settings.workspace.knowledgeGroup"],
  },
  {
    id: "simulation-sessions",
    section: "workspace",
    labelKey: "settings.workspace.simulationSessions",
    termKeys: ["settings.workspace.simulationGroup"],
  },
  {
    id: "simulation-thread",
    section: "workspace",
    labelKey: "settings.workspace.simulationThread",
    termKeys: ["settings.workspace.simulationGroup"],
  },
  {
    id: "simulation-settings",
    section: "workspace",
    labelKey: "settings.workspace.simulationSettings",
    termKeys: ["settings.workspace.simulationGroup"],
  },
  {
    id: "workspace-reset",
    section: "workspace",
    labelKey: "settings.workspace.reset",
  },

  // AI
  {
    id: "ai",
    section: "ai",
    labelKey: "settings.nav.ai",
    termKeys: ["settings.ai.sectionDescription", "settings.ai.sectionTitle"],
  },
  {
    id: "agent-panel",
    section: "ai",
    labelKey: "settings.ai.agentPanelExpanded",
    termKeys: ["settings.ai.agentPanelExpandedHint", "settings.ai.agentGroup"],
  },
  {
    id: "agent-relationships",
    section: "ai",
    labelKey: "settings.ai.allowRelationshipWrites",
    termKeys: [
      "settings.ai.allowRelationshipWritesHint",
      "settings.ai.agentGroup",
    ],
  },
  {
    id: "scene-memory",
    section: "ai",
    labelKey: "settings.ai.sceneMemoryMode",
    termKeys: ["settings.ai.sceneMemoryModeHint", "settings.ai.agentGroup"],
  },
  {
    id: "voice-dictation",
    section: "ai",
    labelKey: "settings.voice.group",
    termKeys: [
      "settings.voice.backend",
      "settings.voice.backendHint",
      "settings.voice.backendCloud",
      "settings.voice.backendLocal",
      "settings.voice.localRuntime",
      "settings.voice.localDownload",
      "settings.voice.localDownloadNote",
      "voice.dictation.start",
    ],
  },
  {
    id: "ai-providers",
    section: "ai",
    labelKey: "settings.ai.providersGroup",
    termKeys: [
      "settings.ai.note",
      "settings.ai.addProvider",
      "settings.ai.setApiKey",
      "settings.ai.displayName",
      "settings.ai.baseUrl",
      "settings.ai.model",
      "settings.ai.supportsTools",
      "settings.ai.supportsTranscription",
      "settings.ai.transcriptionModel",
    ],
  },

  // Account
  {
    id: "account",
    section: "account",
    labelKey: "settings.nav.account",
    termKeys: [
      "settings.account.title",
      "settings.account.description",
      "settings.account.access.label",
    ],
  },
  {
    id: "account-sign-in",
    section: "account",
    labelKey: "settings.account.signIn.title",
    termKeys: [
      "settings.account.signIn.action",
      "settings.account.signUp.action",
      "settings.account.signUp.title",
      "settings.account.email",
      "settings.account.password",
      "settings.account.signOut.action",
    ],
  },
  {
    id: "account-password",
    section: "account",
    labelKey: "settings.account.changePassword.action",
    termKeys: [
      "settings.account.changePassword.hint",
      "settings.account.forgot.action",
      "settings.account.reset.title",
      "settings.account.delete.action",
      "settings.account.danger.label",
    ],
  },

  // Data
  {
    id: "data",
    section: "data",
    labelKey: "settings.nav.data",
    termKeys: ["settings.data.title", "settings.data.description"],
  },
  {
    id: "local-backup",
    section: "data",
    labelKey: "settings.data.local.title",
    termKeys: [
      "settings.data.local.hint",
      "settings.data.backup",
      "settings.data.restore",
      "settings.data.encryptOption",
      "settings.data.encrypted.sectionTitle",
      "settings.data.encrypted.sectionNote",
    ],
  },
  {
    id: "cloud-backup",
    section: "data",
    labelKey: "settings.data.cloud.sectionTitle",
    termKeys: [
      "settings.data.cloud.sectionNote",
      "settings.data.cloud.rowLabel",
      "settings.data.cloud.connect",
    ],
  },
  {
    id: "data-folder",
    section: "data",
    labelKey: "settings.data.files.title",
    termKeys: ["settings.data.files.hint", "settings.data.openFolder"],
  },

  // About
  {
    id: "about",
    section: "about",
    labelKey: "settings.nav.about",
    termKeys: ["settings.about.title", "settings.about.description"],
  },
  {
    id: "about-legal",
    section: "about",
    labelKey: "settings.about.legal.title",
    termKeys: ["settings.about.legal.body"],
  },
  {
    id: "updates",
    section: "about",
    labelKey: "settings.about.update.title",
    termKeys: [
      "settings.about.update.checkOnStartup",
      "settings.about.update.checkOnStartupHint",
      "settings.about.update.check",
      "settings.about.update.hint",
    ],
  },
  {
    id: "feedback",
    section: "about",
    labelKey: "settings.about.feedback.title",
    termKeys: [
      "settings.about.feedback.hint",
      "settings.about.feedback.action",
    ],
  },
];

export function normalizeSettingsQuery(query: string): string {
  return query.trim().toLocaleLowerCase().replace(/\s+/g, " ");
}

export function textMatchesSettingsQuery(
  text: string,
  normalizedQuery: string,
): boolean {
  if (!normalizedQuery) {
    return true;
  }
  return text.toLocaleLowerCase().includes(normalizedQuery);
}

export function entryMatchesSettingsQuery(
  entry: SettingsSearchEntry,
  normalizedQuery: string,
  resolve: (key: MessageKey) => string,
): boolean {
  if (!normalizedQuery) {
    return true;
  }
  if (textMatchesSettingsQuery(resolve(entry.labelKey), normalizedQuery)) {
    return true;
  }
  for (const key of entry.termKeys ?? []) {
    if (textMatchesSettingsQuery(resolve(key), normalizedQuery)) {
      return true;
    }
  }
  return false;
}

export function filterSettingsSearchCatalog(
  query: string,
  resolve: (key: MessageKey) => string,
): SettingsSearchEntry[] {
  const normalized = normalizeSettingsQuery(query);
  if (!normalized) {
    return [];
  }
  return SETTINGS_SEARCH_CATALOG.filter((entry) =>
    entryMatchesSettingsQuery(entry, normalized, resolve),
  );
}

export function matchingSettingsSections(
  query: string,
  resolve: (key: MessageKey) => string,
): Set<SettingsSectionId> {
  const matches = filterSettingsSearchCatalog(query, resolve);
  return new Set(matches.map((entry) => entry.section));
}
