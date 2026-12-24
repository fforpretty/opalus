import { describe, expect, it } from "vitest";
import { simulationErrorMessageKey } from "./mapSimulationError";

function err(code: string, message = "x"): { code: string; message: string } {
  return { code, message };
}

describe("simulationErrorMessageKey", () => {
  it("maps provider credential failures", () => {
    expect(simulationErrorMessageKey(err("CREDENTIAL_UNAVAILABLE"))).toBe(
      "simulation.error.provider",
    );
    expect(
      simulationErrorMessageKey(
        err("VALIDATION", "no AI provider configured"),
      ),
    ).toBe("simulation.error.provider");
  });

  it("maps cast validation and busy/session-gone cases", () => {
    expect(
      simulationErrorMessageKey(
        err("VALIDATION", "roleplay requires at least one participant"),
      ),
    ).toBe("simulation.cast.needAtLeastOne");
    expect(
      simulationErrorMessageKey(
        err("VALIDATION", "roleplay requires at least one npc participant"),
      ),
    ).toBe("simulation.cast.needAtLeastOne");
    expect(
      simulationErrorMessageKey(
        err("VALIDATION", "exactly one participant required"),
      ),
    ).toBe("simulation.cast.needAtLeastOne");
    expect(
      simulationErrorMessageKey(
        err(
          "VALIDATION",
          "this knowledge entry is already a participant in the session",
        ),
      ),
    ).toBe("simulation.playerIdentity.entryInCast");
    expect(
      simulationErrorMessageKey(err("VALIDATION", "turn already in progress")),
    ).toBe("simulation.error.busy");
    expect(
      simulationErrorMessageKey(
        err(
          "VALIDATION",
          "SESSION_ARCHIVED: archived simulation sessions are read-only",
        ),
      ),
    ).toBe("simulation.error.archived");
    expect(simulationErrorMessageKey(err("NOT_FOUND"))).toBe(
      "simulation.error.sessionGone",
    );
  });

  it("maps AI transport failures to send error", () => {
    expect(simulationErrorMessageKey(err("AI_HTTP"))).toBe(
      "simulation.error.send",
    );
    expect(simulationErrorMessageKey(err("AI_TIMEOUT"))).toBe(
      "simulation.error.send",
    );
  });

  it("maps continue and edit-resend target failures", () => {
    expect(
      simulationErrorMessageKey(
        err("VALIDATION", "CONTINUE_TARGET: only the latest assistant reply"),
      ),
    ).toBe("simulation.error.continue");
    expect(
      simulationErrorMessageKey(
        err("VALIDATION", "EDIT_RESEND_TARGET: only the latest assistant reply"),
      ),
    ).toBe("simulation.error.editResend");
  });
});
