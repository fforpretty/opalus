import { describe, expect, it } from "vitest";
import { enUS } from "../i18n/locales/en-US";
import { zhHans } from "../i18n/locales/zh-Hans";
import type { MessageKey } from "../i18n";
import {
  filterSettingsSearchCatalog,
  matchingSettingsSections,
  normalizeSettingsQuery,
  textMatchesSettingsQuery,
} from "./settingsSearch";

function resolveEn(key: MessageKey): string {
  return enUS[key];
}

function resolveZh(key: MessageKey): string {
  return zhHans[key];
}

describe("settingsSearch", () => {
  it("normalizes query whitespace and case", () => {
    expect(normalizeSettingsQuery("  Auto  Save ")).toBe("auto save");
  });

  it("matches substrings", () => {
    expect(textMatchesSettingsQuery("Autosave delay", "save")).toBe(true);
    expect(textMatchesSettingsQuery("Autosave delay", "font")).toBe(false);
  });

  it("finds english editor settings", () => {
    const hits = filterSettingsSearchCatalog("autosave", resolveEn);
    expect(hits.some((h) => h.id === "autosave")).toBe(true);
    expect(matchingSettingsSections("autosave", resolveEn).has("editor")).toBe(
      true,
    );
  });

  it("finds chinese font settings", () => {
    const hits = filterSettingsSearchCatalog("字体", resolveZh);
    expect(hits.some((h) => h.section === "editor")).toBe(true);
  });

  it("returns empty for blank query", () => {
    expect(filterSettingsSearchCatalog("   ", resolveEn)).toEqual([]);
  });
});
