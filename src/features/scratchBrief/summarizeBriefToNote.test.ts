import { describe, expect, it } from "vitest";
import { summarizeBriefToNote } from "./summarizeBriefToNote";

const labels = {
  desire: "1. Desire",
  event: "2. Event",
  midpoint: "3. Midpoint",
  ending: "4. Ending",
};

describe("summarizeBriefToNote", () => {
  it("builds markdown from filled cores and skips empty ones", () => {
    const result = summarizeBriefToNote(
      {
        title: "River City",
        core_desire: "Want a home",
        core_event: "",
        core_midpoint: "  Flip  ",
        core_ending: "Pay the cost",
      },
      labels,
      "Untitled",
    );

    expect(result.title).toBe("River City");
    expect(result.body).toBe(
      [
        "## 1. Desire\n\nWant a home",
        "## 3. Midpoint\n\nFlip",
        "## 4. Ending\n\nPay the cost",
      ].join("\n\n"),
    );
  });

  it("falls back to untitled when title is blank", () => {
    const result = summarizeBriefToNote(
      {
        title: "   ",
        core_desire: "",
        core_event: "",
        core_midpoint: "",
        core_ending: "",
      },
      labels,
      "Untitled brief",
    );

    expect(result.title).toBe("Untitled brief");
    expect(result.body).toBe("");
  });
});
