import { describe, expect, it } from "vitest";
import {
  collectEntityHighlightRangesInText,
  normalizeEntityHighlightNames,
} from "./milkdownEntityHighlight";

describe("normalizeEntityHighlightNames", () => {
  it("trims, dedupes, drops short names, and sorts longest-first", () => {
    expect(
      normalizeEntityHighlightNames([
        " 青石镇 ",
        "青",
        "青石镇码头",
        "青石镇",
        "",
        "林川",
      ]),
    ).toEqual(["青石镇码头", "青石镇", "林川"]);
  });
});

describe("collectEntityHighlightRangesInText", () => {
  it("marks exact name spans with base offset", () => {
    const ranges = collectEntityHighlightRangesInText(
      "林川走进青石镇。",
      ["林川", "青石镇"],
      10,
    );
    expect(ranges).toEqual([
      { from: 10, to: 12 },
      { from: 14, to: 17 },
    ]);
  });

  it("prefers the longer name when ranges overlap", () => {
    const ranges = collectEntityHighlightRangesInText(
      "去青石镇码头看看",
      ["青石镇码头", "青石镇"],
      0,
    );
    expect(ranges).toEqual([{ from: 1, to: 6 }]);
  });

  it("is case-sensitive for Latin names", () => {
    const ranges = collectEntityHighlightRangesInText(
      "Meet Ada and ada.",
      ["Ada"],
      0,
    );
    expect(ranges).toEqual([{ from: 5, to: 8 }]);
  });
});
