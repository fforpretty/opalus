import { describe, expect, it } from "vitest";
import {
  buildInlineCompletionFingerprint,
  INLINE_COMPLETION_PREFIX_CHARS,
} from "./inlineCompletionContext";

describe("inlineCompletionContext", () => {
  it("builds a stable fingerprint from caret + surrounding text", () => {
    expect(buildInlineCompletionFingerprint(12, "前", "后")).toBe("12\n前\n后");
  });

  it("keeps the documented caret window sizes", () => {
    expect(INLINE_COMPLETION_PREFIX_CHARS).toBe(1500);
  });
});
