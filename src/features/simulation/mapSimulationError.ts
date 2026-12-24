import { toAppError } from "../../services/errors";
import type { MessageKey } from "../../i18n";

/** Map known Simulation/AI codes to i18n keys; fall back to generic. */
export function simulationErrorMessageKey(error: unknown): MessageKey {
  const code = toAppError(error).code;
  switch (code) {
    case "VALIDATION": {
      const message = toAppError(error).message;
      if (message.includes("SESSION_ARCHIVED")) {
        return "simulation.error.archived";
      }
      if (message.includes("REGENERATE_TARGET")) {
        return "simulation.error.regenerate";
      }
      if (message.includes("CONTINUE_TARGET")) {
        return "simulation.error.continue";
      }
      if (message.includes("EDIT_RESEND_TARGET")) {
        return "simulation.error.editResend";
      }
      if (message.includes("already in progress")) {
        return "simulation.error.busy";
      }
      if (message.includes("no AI provider") || message.includes("API key")) {
        return "simulation.error.provider";
      }
      if (
        message.includes("at least one participant") ||
        message.includes("at least one npc participant") ||
        message.includes("exactly one participant") ||
        message.includes("at least two participants")
      ) {
        return "simulation.cast.needAtLeastOne";
      }
      if (message.includes("already a participant")) {
        return "simulation.playerIdentity.entryInCast";
      }
      if (message.includes("STORY_LENGTH_CAP")) {
        return "simulation.storyLength.atCap";
      }
      if (message.includes("scene ") && message.includes("exceeds")) {
        return "simulation.error.send";
      }
      return "simulation.error.send";
    }
    case "CREDENTIAL_UNAVAILABLE":
    case "CREDENTIAL_INVALID":
    case "CREDENTIAL_FAILED":
      return "simulation.error.provider";
    case "AI_TIMEOUT":
    case "AI_HTTP":
    case "AI_PROTOCOL":
    case "AI_RESPONSE_TOO_LARGE":
      return "simulation.error.send";
    case "NOT_FOUND":
      return "simulation.error.sessionGone";
    default:
      return "errors.generic";
  }
}
