import React from "react";
import ReactDOM from "react-dom/client";
import { App } from "./App";
import { LocaleProvider } from "./i18n";
import { bootstrapAgentPanelPreference } from "./features/agent/agentPanelStore";
import { bootstrapScratchBriefPanelPreference } from "./features/scratchBrief/scratchBriefPanelStore";
import { bootstrapAgentRelationshipsPreference } from "./preferences/agentRelationshipsStore";
import { bootstrapAutosaveDelayPreference } from "./preferences/autosaveDelayStore";
import { bootstrapAutosavePreference } from "./preferences/autosaveStore";
import { bootstrapCustomEditorFont } from "./preferences/customEditorFont";
import { bootstrapEditorTypography } from "./preferences/editorTypographyStore";
import { bootstrapEntityHighlightPreference } from "./preferences/entityHighlightStore";
import { bootstrapInlineCompletionPreference } from "./preferences/inlineCompletionStore";
import { bootstrapFindCaseSensitivePreference } from "./preferences/findCaseSensitiveStore";
import { bootstrapFocusIdleThresholdPreference } from "./preferences/focusIdleThresholdStore";
import { bootstrapFocusRingVisiblePreference } from "./preferences/focusRingVisibleStore";
import { bootstrapSidebarExpandedPreference } from "./preferences/sidebarExpandedStore";
import { bootstrapSimulationGlobalMemoryModePreference } from "./preferences/simulationMemoryModeStore";
import { bootstrapMinimizeOnClosePreference } from "./preferences/minimizeOnCloseStore";
import { bootstrapUpdateCheckPreference } from "./preferences/updateCheckStore";
import { bootstrapDictationBackend } from "./preferences/dictationBackendStore";
import { bootstrapUiFontSize } from "./preferences/uiFontSizeStore";
import {
  applyResolvedTheme,
  bootstrapTheme,
  getThemePreference,
  resolveTheme,
  subscribeThemePreference,
} from "./preferences/themeStore";
import { scheduleRevealMainWindow } from "./window/revealMainWindow";
import "@milkdown/kit/prose/view/style/prosemirror.css";
import "@milkdown/kit/prose/tables/style/tables.css";
import "./styles.css";

const root = document.getElementById("root");

if (!root) {
  throw new Error("Root element #root was not found.");
}

bootstrapTheme();
bootstrapUiFontSize();
bootstrapDictationBackend();
bootstrapAutosavePreference();
bootstrapAutosaveDelayPreference();
bootstrapEditorTypography();
void bootstrapCustomEditorFont();
bootstrapFindCaseSensitivePreference();
bootstrapEntityHighlightPreference();
bootstrapInlineCompletionPreference();
bootstrapFocusRingVisiblePreference();
bootstrapFocusIdleThresholdPreference();
bootstrapAgentRelationshipsPreference();
bootstrapSidebarExpandedPreference();
bootstrapAgentPanelPreference();
bootstrapScratchBriefPanelPreference();
bootstrapSimulationGlobalMemoryModePreference();
bootstrapUpdateCheckPreference();
const minimizeOnCloseEnabled = bootstrapMinimizeOnClosePreference();
if (minimizeOnCloseEnabled) {
  void import("./features/tray/appTray").then(({ ensureAppTray }) =>
    ensureAppTray(),
  );
}

const media =
  typeof window !== "undefined"
    ? window.matchMedia("(prefers-color-scheme: dark)")
    : null;

function syncSystemTheme(): void {
  if (getThemePreference() !== "system") {
    return;
  }
  applyResolvedTheme(resolveTheme("system", media));
}

if (media) {
  const onChange = () => syncSystemTheme();
  if (typeof media.addEventListener === "function") {
    media.addEventListener("change", onChange);
  } else if (typeof media.addListener === "function") {
    media.addListener(onChange);
  }
}

subscribeThemePreference((preference) => {
  applyResolvedTheme(resolveTheme(preference, media));
});

ReactDOM.createRoot(root).render(
  <React.StrictMode>
    <LocaleProvider>
      <App />
    </LocaleProvider>
  </React.StrictMode>,
);

scheduleRevealMainWindow();
