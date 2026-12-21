import { useT } from "../../i18n";
import type {
  SimulationCardInjection,
  SimulationContextUsage,
} from "../../types/simulation";

type ContextUsagePanelProps = {
  usage: SimulationContextUsage;
};

function injectionLabelKey(
  injection: SimulationCardInjection,
):
  | "simulation.context.card.full"
  | "simulation.context.card.truncatedDetail"
  | "simulation.context.card.identityOnly"
  | "simulation.context.card.omitted" {
  switch (injection) {
    case "full":
      return "simulation.context.card.full";
    case "truncated_detail":
      return "simulation.context.card.truncatedDetail";
    case "identity_only":
      return "simulation.context.card.identityOnly";
    case "omitted":
      return "simulation.context.card.omitted";
  }
}

export function ContextUsagePanel({ usage }: ContextUsagePanelProps) {
  const t = useT();
  const trimmedCards = usage.cards.participants.filter(
    (card) =>
      card.truncated ||
      card.omitted ||
      card.identity_only ||
      card.identity_incomplete,
  );

  return (
    <details
      className={
        usage.any_truncated_or_omitted
          ? "simulation-context-usage is-trimmed"
          : "simulation-context-usage"
      }
    >
      <summary>
        {usage.any_truncated_or_omitted
          ? t("simulation.context.summaryTrimmed")
          : t("simulation.context.summaryOk")}
      </summary>
      <div className="simulation-context-usage__body">
        <p className="settings-note">{t("simulation.context.note")}</p>
        <ul className="simulation-context-usage__stats">
          <li>
            {t("simulation.context.system")}: {usage.system_chars}
          </li>
          <li>
            {t("simulation.context.sessionInstructions")}:{" "}
            {usage.session_instructions_chars}
          </li>
          <li>
            {t("simulation.context.turnInstructions")}:{" "}
            {usage.turn_instructions_chars}
          </li>
          <li>
            {t("simulation.context.sceneBrief")}: {usage.scene_brief_chars} /{" "}
            {usage.scene_brief_budget}
            {usage.scene_brief_truncated
              ? ` (${t("simulation.context.truncated")})`
              : ""}
          </li>
          <li>
            {t("simulation.context.sceneConfig")}: {usage.scene_config_chars} /{" "}
            {usage.scene_config_budget}
            {usage.scene_config_truncated
              ? ` (${t("simulation.context.truncated")})`
              : ""}
          </li>
          <li>
            {t("simulation.context.userText")}: {usage.user_text_chars} /{" "}
            {usage.user_text_budget}
          </li>
          <li>
            {t("simulation.context.cards")}: {usage.cards.injected_chars} /{" "}
            {usage.cards.budget}{" "}
            {t("simulation.context.perCardBudget", {
              n: String(usage.cards.per_card_budget),
            })}
          </li>
          <li>
            {t("simulation.context.history")}: {usage.history.injected_chars} /{" "}
            {usage.history.budget} — {usage.history.injected_count}/
            {usage.history.candidate_count}{" "}
            {t("simulation.context.messagesInjected")}
            {usage.history.dropped_count > 0
              ? `, ${t("simulation.context.dropped", {
                  n: String(usage.history.dropped_count),
                })}`
              : ""}
            {usage.history.any_message_truncated
              ? `, ${t("simulation.context.singleMessageTruncated")}`
              : ""}
          </li>
          {usage.memory ? (
            <li>
              {t("simulation.context.memory")}: {usage.memory.memory_chars} /{" "}
              {usage.memory.budget} —{" "}
              {t("simulation.context.memoryCount", {
                n: String(usage.memory.memory_count),
              })}
              {usage.memory.memory_truncated
                ? ` (${t("simulation.context.truncated")})`
                : ""}
            </li>
          ) : null}
        </ul>

        {usage.cards.participants.length > 0 ? (
          <div className="simulation-context-usage__cards">
            <h4>{t("simulation.context.cardDetail")}</h4>
            <ul>
              {usage.cards.participants.map((card) => (
                <li key={card.participant_id}>
                  <strong>{card.display_name}</strong>
                  {" — "}
                  {t(injectionLabelKey(card.injection))}
                  {card.identity_incomplete
                    ? ` (${t("simulation.context.card.identityIncomplete")})`
                    : ""}
                  {": "}
                  {card.injected_chars}/{card.original_chars}
                </li>
              ))}
            </ul>
            {trimmedCards.length === 0 ? (
              <p className="settings-note">
                {t("simulation.context.cardsAllFull")}
              </p>
            ) : null}
          </div>
        ) : null}
      </div>
    </details>
  );
}
