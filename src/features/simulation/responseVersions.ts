import type { SimulationMessage } from "../../types/simulation";

export type AssistantVersionGroup = {
  responseGroupId: string;
  versions: SimulationMessage[];
  active: SimulationMessage | null;
  pending: SimulationMessage | null;
  completeCount: number;
};

/** Complete assistant versions in a group, sorted by version_index. */
export function completeAssistantVersions(
  messages: SimulationMessage[],
  responseGroupId: string,
): SimulationMessage[] {
  return messages
    .filter(
      (m) =>
        m.speaker === "assistant" &&
        m.response_group_id === responseGroupId &&
        m.status === "complete",
    )
    .sort((a, b) => a.version_index - b.version_index);
}

export function assistantVersionGroup(
  messages: SimulationMessage[],
  responseGroupId: string,
): AssistantVersionGroup {
  const versions = messages
    .filter(
      (m) =>
        m.speaker === "assistant" && m.response_group_id === responseGroupId,
    )
    .sort((a, b) => a.version_index - b.version_index);
  const complete = versions.filter((m) => m.status === "complete");
  const active =
    complete.find((m) => m.is_active_version) ?? complete[complete.length - 1] ?? null;
  const pending =
    versions.find((m) => m.status === "pending") ?? null;
  return {
    responseGroupId,
    versions,
    active,
    pending,
    completeCount: complete.length,
  };
}

/**
 * Timeline rows: one visible user/director/assistant per response group
 * (active complete, else pending). Inactive complete siblings are omitted.
 */
export function collapseMessagesForTimeline(
  messages: SimulationMessage[],
): SimulationMessage[] {
  const seenGroups = new Set<string>();
  const out: SimulationMessage[] = [];
  for (const message of messages) {
    if (message.speaker === "user" || message.speaker === "director") {
      const key = `${message.speaker}:${message.response_group_id}`;
      if (seenGroups.has(key)) {
        continue;
      }
      seenGroups.add(key);
      const group = messages
        .filter(
          (m) =>
            m.speaker === message.speaker &&
            m.response_group_id === message.response_group_id &&
            m.status === "complete",
        )
        .sort((a, b) => a.version_index - b.version_index);
      const active =
        group.find((m) => m.is_active_version) ??
        group[group.length - 1] ??
        null;
      if (active) {
        out.push(active);
      }
      continue;
    }
    if (message.speaker !== "assistant") {
      out.push(message);
      continue;
    }
    if (seenGroups.has(message.response_group_id)) {
      continue;
    }
    seenGroups.add(message.response_group_id);
    const group = assistantVersionGroup(messages, message.response_group_id);
    if (group.pending) {
      // Keep showing the active complete content while regenerating when present.
      out.push(group.active ?? group.pending);
      continue;
    }
    if (group.active) {
      out.push(group.active);
    } else {
      // Error/cancelled-only group: show the latest terminal row.
      const terminal = [...group.versions].reverse().find((m) => m.status !== "pending");
      if (terminal) {
        out.push(terminal);
      }
    }
  }
  return out;
}

/** Latest assistant response group id in the session (by max seq among assistants). */
export function latestAssistantResponseGroupId(
  messages: SimulationMessage[],
): string | null {
  let best: SimulationMessage | null = null;
  for (const message of messages) {
    if (message.speaker !== "assistant") {
      continue;
    }
    if (!best || message.seq > best.seq) {
      best = message;
    }
  }
  return best?.response_group_id ?? null;
}

export function canRegenerateLatestAssistant(
  messages: SimulationMessage[],
  sessionArchived: boolean,
  busy: boolean,
): SimulationMessage | null {
  if (sessionArchived || busy) {
    return null;
  }
  if (messages.some((m) => m.status === "pending")) {
    return null;
  }
  const groupId = latestAssistantResponseGroupId(messages);
  if (!groupId) {
    return null;
  }
  // Must be latest round: no active complete user/director after the group's max seq.
  // Inactive Edit & Resend revisions must not block Continue / Regenerate / Edit.
  const group = assistantVersionGroup(messages, groupId);
  const maxSeq = Math.max(...group.versions.map((m) => m.seq));
  const newerBlocks = messages.some(
    (m) =>
      m.seq > maxSeq &&
      m.status === "complete" &&
      m.is_active_version &&
      (m.speaker === "user" || m.speaker === "director"),
  );
  if (newerBlocks) {
    return null;
  }
  return group.active;
}

/** Active user text + turn instructions for the latest assistant turn. */
export function latestTurnEditDraft(
  messages: SimulationMessage[],
  assistant: SimulationMessage,
): { userText: string; turnInstructions: string } | null {
  const parentId = assistant.parent_message_id;
  if (!parentId) {
    return null;
  }
  const parent = messages.find((m) => m.id === parentId);
  if (!parent || parent.speaker !== "user") {
    return null;
  }
  const activeUser =
    messages.find(
      (m) =>
        m.speaker === "user" &&
        m.response_group_id === parent.response_group_id &&
        m.is_active_version &&
        m.status === "complete",
    ) ?? parent;
  let turnInstructions = "";
  if (activeUser.parent_message_id) {
    const director = messages.find((m) => m.id === activeUser.parent_message_id);
    if (director && director.speaker === "director") {
      turnInstructions = director.content;
    }
  }
  return {
    userText: activeUser.content,
    turnInstructions,
  };
}
