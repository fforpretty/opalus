/** How many recent user turns remain rewindable (restore / edit & resend). */
export const AGENT_REWIND_USER_TURN_LIMIT = 5;

type JournalLike = ReadonlyArray<{ kind: string }>;

/** Journal indexes of the last N `user_message` entries (oldest → newest). */
export function recentRewindableUserIndexes(
  journal: JournalLike,
  limit: number = AGENT_REWIND_USER_TURN_LIMIT,
): number[] {
  if (limit <= 0) {
    return [];
  }
  const indexes: number[] = [];
  for (let i = 0; i < journal.length; i += 1) {
    if (journal[i]?.kind === "user_message") {
      indexes.push(i);
    }
  }
  if (indexes.length <= limit) {
    return indexes;
  }
  return indexes.slice(indexes.length - limit);
}

export function isRewindableUserJournalIndex(
  journal: JournalLike,
  journalIndex: number,
  limit: number = AGENT_REWIND_USER_TURN_LIMIT,
): boolean {
  return recentRewindableUserIndexes(journal, limit).includes(journalIndex);
}
