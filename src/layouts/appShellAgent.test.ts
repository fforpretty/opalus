import { describe, expect, it } from "vitest";
import type { AppPage } from "../navigation/types";
import {
  agentColumnClassName,
  appShellRootClass,
  isGlobalAgentPage,
  scratchColumnClassName,
} from "./appShellAgent";

describe("appShellAgent (collapsible Global Agent + sidebar + scratch)", () => {
  it("mounts Agent for Home, Writing, Knowledge, Simulation, Statistics, and Settings", () => {
    const pages: AppPage[] = [
      "home",
      "writing",
      "knowledge",
      "simulation",
      "statistics",
      "settings",
    ];
    for (const page of pages) {
      expect(isGlobalAgentPage(page)).toBe(true);
    }
  });

  it("builds shell classes from expand flags", () => {
    expect(
      appShellRootClass({
        agentExpanded: true,
        sidebarExpanded: true,
        scratchExpanded: false,
      }),
    ).toBe(
      "app-shell app-shell--agent-expanded app-shell--scratch-collapsed",
    );
    expect(
      appShellRootClass({
        agentExpanded: false,
        sidebarExpanded: true,
        scratchExpanded: true,
      }),
    ).toBe(
      "app-shell app-shell--agent-collapsed app-shell--scratch-expanded",
    );
    expect(
      appShellRootClass({
        agentExpanded: true,
        sidebarExpanded: false,
        scratchExpanded: true,
      }),
    ).toBe(
      "app-shell app-shell--agent-expanded app-shell--sidebar-collapsed app-shell--scratch-expanded",
    );
  });

  it("marks collapsed agent and scratch columns", () => {
    expect(agentColumnClassName(true)).toBe("app-shell__agent");
    expect(agentColumnClassName(false)).toBe(
      "app-shell__agent app-shell__agent--collapsed",
    );
    expect(scratchColumnClassName(true)).toBe("app-shell__scratch");
    expect(scratchColumnClassName(false)).toBe(
      "app-shell__scratch app-shell__scratch--collapsed",
    );
  });
});
