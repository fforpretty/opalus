import { describe, expect, it } from "vitest";
import { ENTITY_HIGHLIGHT_CLASS } from "./milkdownEntityHighlight";
import { resolveEntityHighlightNavigateTarget } from "./entityHighlightNavigate";

type FakeNode = {
  textContent: string | null;
  closest: (selectors: string) => FakeNode | null;
};

function fakeHighlight(text: string): FakeNode {
  const node: FakeNode = {
    textContent: text,
    closest(selectors) {
      if (
        selectors.includes(ENTITY_HIGHLIGHT_CLASS) ||
        selectors.includes("data-virelai-entity")
      ) {
        return node;
      }
      return null;
    },
  };
  return node;
}

describe("resolveEntityHighlightNavigateTarget", () => {
  const entries = [
    { id: "1", name: "林川" },
    { id: "2", name: "青石镇" },
  ];

  it("matches a highlight host by its text", () => {
    expect(
      resolveEntityHighlightNavigateTarget(
        fakeHighlight("林川") as unknown as EventTarget,
        entries,
      )?.id,
    ).toBe("1");
  });

  it("walks up via closest from a nested target", () => {
    const highlight = fakeHighlight("青石镇");
    const nested: FakeNode = {
      textContent: "青石镇",
      closest: (selectors) => highlight.closest(selectors),
    };
    expect(
      resolveEntityHighlightNavigateTarget(
        nested as unknown as EventTarget,
        entries,
      )?.id,
    ).toBe("2");
  });

  it("returns null outside a highlight", () => {
    const plain: FakeNode = {
      textContent: "林川",
      closest: () => null,
    };
    expect(
      resolveEntityHighlightNavigateTarget(
        plain as unknown as EventTarget,
        entries,
      ),
    ).toBeNull();
  });
});
