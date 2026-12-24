import { t, type Locale, type MessageKey } from "../i18n";
import type { AppPage, NavItem } from "./types";

type NavItemDef = {
  id: AppPage;
  labelKey: MessageKey;
  descriptionKey: MessageKey;
  badgeKey?: MessageKey;
};

export const NAV_ITEM_DEFS: readonly NavItemDef[] = [
  {
    id: "home",
    labelKey: "nav.home",
    descriptionKey: "nav.home.description",
  },
  {
    id: "writing",
    labelKey: "nav.writing",
    descriptionKey: "nav.writing.description",
  },
  {
    id: "knowledge",
    labelKey: "nav.knowledge",
    descriptionKey: "nav.knowledge.description",
  },
  {
    id: "simulation",
    labelKey: "nav.simulation",
    descriptionKey: "nav.simulation.description",
    badgeKey: "nav.badge.beta",
  },
  {
    id: "statistics",
    labelKey: "nav.statistics",
    descriptionKey: "nav.statistics.description",
  },
  {
    id: "settings",
    labelKey: "nav.settings",
    descriptionKey: "nav.settings.description",
  },
] as const;

function toNavItem(def: NavItemDef, locale: Locale): NavItem {
  return {
    id: def.id,
    label: t(def.labelKey, locale),
    description: t(def.descriptionKey, locale),
    ...(def.badgeKey ? { badge: t(def.badgeKey, locale) } : {}),
  };
}

export function localizedNavItems(locale: Locale): NavItem[] {
  return NAV_ITEM_DEFS.map((def) => toNavItem(def, locale));
}

export function getNavItem(page: AppPage, locale: Locale): NavItem {
  const def = NAV_ITEM_DEFS.find((entry) => entry.id === page);
  if (!def) {
    throw new Error(`Unknown page: ${page}`);
  }
  return toNavItem(def, locale);
}
