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
 * User / director rows that belong to the currently selected assistant timeline
 * (assistant.parent → user → director).
 */
export function linkedInputIdsForActiveAssistants(messages: SimulationMessage[]): {
  userIds: Set<string>;
  directorIds: Set<string>;
  /** Director groups that should be hidden (linked user has no director). */
  suppressedDirectorGroups: Set<string>;
} {
  const userIds = new Set<string>();
  const directorIds = new Set<string>();
  const suppressedDirectorGroups = new Set<string>();
  const seenAssistantGroups = new Set<string>();

  for (const message of messages) {
    if (message.speaker !== "assistant") {
      continue;
    }
    if (seenAssistantGroups.has(message.response_group_id)) {
      continue;
    }
    seenAssistantGroups.add(message.response_group_id);
    const group = assistantVersionGroup(messages, message.response_group_id);
    const assistant = group.active ?? group.pending;
    if (!assistant?.parent_message_id) {
      continue;
    }
    const user = messages.find((m) => m.id === assistant.parent_message_id);
    if (!user || user.speaker !== "user") {
      continue;
    }
    userIds.add(user.id);
    if (user.parent_message_id) {
      directorIds.add(user.parent_message_id);
      continue;
    }
    const siblingWithDirector = messages.find(
      (m) =>
        m.speaker === "user" &&
        m.response_group_id === user.response_group_id &&
        m.parent_message_id != null,
    );
    if (siblingWithDirector?.parent_message_id) {
      const director = messages.find(
        (m) => m.id === siblingWithDirector.parent_message_id,
      );
      if (director?.speaker === "director") {
        suppressedDirectorGroups.add(director.response_group_id);
      }
    }
  }

  return { userIds, directorIds, suppressedDirectorGroups };
}

/**
 * Timeline rows: one visible user/director/assistant per response group.
 * User/director follow the active assistant's parent chain (Phase 1.7).
 */
export function collapseMessagesForTimeline(
  messages: SimulationMessage[],
): SimulationMessage[] {
  const linked = linkedInputIdsForActiveAssistants(messages);
  const seenGroups = new Set<string>();
  const out: SimulationMessage[] = [];
  for (const message of messages) {
    if (message.speaker === "user") {
      const key = `user:${message.response_group_id}`;
      if (seenGroups.has(key)) {
        continue;
      }
      seenGroups.add(key);
      const group = messages
        .filter(
          (m) =>
            m.speaker === "user" &&
            m.response_group_id === message.response_group_id &&
            m.status === "complete",
        )
        .sort((a, b) => a.version_index - b.version_index);
      const linkedUser = group.find((m) => linked.userIds.has(m.id));
      const active =
        linkedUser ??
        group.find((m) => m.is_active_version) ??
        group[group.length - 1] ??
        null;
      if (active) {
        out.push(active);
      }
      continue;
    }
    if (message.speaker === "director") {
      const key = `director:${message.response_group_id}`;
      if (seenGroups.has(key)) {
        continue;
      }
      seenGroups.add(key);
      if (linked.suppressedDirectorGroups.has(message.response_group_id)) {
        continue;
      }
      const group = messages
        .filter(
          (m) =>
            m.speaker === "director" &&
            m.response_group_id === message.response_group_id &&
            m.status === "complete",
        )
        .sort((a, b) => a.version_index - b.version_index);
      const linkedDirector = group.find((m) => linked.directorIds.has(m.id));
      const active =
        linkedDirector ??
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

/** User text + turn instructions linked to this assistant version (parent chain). */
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
  let turnInstructions = "";
  if (parent.parent_message_id) {
    const director = messages.find((m) => m.id === parent.parent_message_id);
    if (director && director.speaker === "director") {
      turnInstructions = director.content;
    }
  }
  return {
    userText: parent.content,
    turnInstructions,
  };
}

/** Apply assistant timeline activation flags returned by the backend. */
export function applyAssistantTimelineActivation(
  messages: SimulationMessage[],
  activatedAssistant: SimulationMessage,
): SimulationMessage[] {
  const parentUser = activatedAssistant.parent_message_id
    ? messages.find((m) => m.id === activatedAssistant.parent_message_id)
    : null;
  const parentDirector =
    parentUser?.parent_message_id != null
      ? messages.find((m) => m.id === parentUser.parent_message_id)
      : null;

  let directorGroupId = parentDirector?.response_group_id ?? null;
  if (!directorGroupId && parentUser) {
    const sibling = messages.find(
      (m) =>
        m.speaker === "user" &&
        m.response_group_id === parentUser.response_group_id &&
        m.parent_message_id != null,
    );
    if (sibling?.parent_message_id) {
      const linked = messages.find((m) => m.id === sibling.parent_message_id);
      if (linked?.speaker === "director") {
        directorGroupId = linked.response_group_id;
      }
    }
  }

  return messages.map((item) => {
    if (
      item.speaker === "assistant" &&
      item.response_group_id === activatedAssistant.response_group_id
    ) {
      return {
        ...item,
        is_active_version: item.id === activatedAssistant.id,
      };
    }
    if (
      parentUser &&
      item.speaker === "user" &&
      item.response_group_id === parentUser.response_group_id
    ) {
      return {
        ...item,
        is_active_version: item.id === parentUser.id,
      };
    }
    if (directorGroupId && item.speaker === "director" && item.response_group_id === directorGroupId) {
      if (parentDirector) {
        return {
          ...item,
          is_active_version: item.id === parentDirector.id,
        };
      }
      return { ...item, is_active_version: false };
    }
    return item;
  });
}
