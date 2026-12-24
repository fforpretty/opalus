import { describe, expect, it } from "vitest";
import {
  identityFieldDefinitions,
  parseSnapshotCustomFields,
  schemaFieldsFromTypeSchema,
  serializeCustomFieldsDraft,
  summaryPreviewFromContent,
} from "./playerIdentityFields";
import type { ParticipantSnapshot } from "../../types/simulation";

describe("playerIdentityFields", () => {
  it("derives summary preview from content like Knowledge", () => {
    expect(summaryPreviewFromContent("  hello   world  ")).toBe("hello world");
    expect(summaryPreviewFromContent("x".repeat(130)).endsWith("…")).toBe(true);
  });

  it("parses and serializes custom fields", () => {
    const snapshot = {
      custom_fields: '{"age":"17","role":"mage"}',
    } as ParticipantSnapshot;
    expect(parseSnapshotCustomFields(snapshot)).toEqual({
      age: "17",
      role: "mage",
    });
    expect(
      serializeCustomFieldsDraft({ age: "18", note: undefined }),
    ).toBe('{"age":"18"}');
  });

  it("builds schema fields and keeps orphans", () => {
    const schema = schemaFieldsFromTypeSchema(
      JSON.stringify({
        fields: [
          { key: "age", label: "Age", type: "number" },
          { key: "bio", label: "Bio", type: "textarea" },
        ],
      }),
    );
    expect(schema.map((field) => field.key)).toEqual(["age", "bio"]);
    const defs = identityFieldDefinitions(schema, {
      age: 17,
      orphan: "x",
    });
    expect(defs.map((field) => field.key)).toEqual(["age", "bio", "orphan"]);
    expect(defs[2]?.type).toBe("text");
  });
});
