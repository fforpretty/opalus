//! Story Simulation (Phases 1.x–2.0 Scene V1).
//!
//! Independent of Agent Runtime. Generation uses Ask-style `complete()` only.

pub mod context;
pub mod engine;
pub mod extraction;
pub mod memory;
pub mod models;
pub mod prompt;
pub mod repository;
pub mod service;

pub use context::{
    limits_for, limits_for_session, SimulationCardInjection, SimulationCardUsage,
    SimulationCardsUsage, SimulationContextLimits, SimulationContextUsage,
    SimulationHistoryUsage, SimulationMemoryUsage,
};
pub use engine::{
    cancel_turn, continue_turn, edit_resend_turn, recover_interrupted_messages, regenerate_turn,
    send_turn, SimulationContinueTurnInput, SimulationContinueTurnResult,
    SimulationEditResendInput, SimulationEditResendResult, SimulationRegenerateTurnInput,
    SimulationRegenerateTurnResult, SimulationSendTurnInput, SimulationSendTurnResult,
};
pub use extraction::{
    confirm_candidate, dismiss_candidate, list_candidates, list_extractions_for_session,
    retry_extraction, strategy_for, ExtractionStrategy,
};
pub use memory::{
    create_memory, list_memories, load_injectable_memories, resolve_effective_memory_mode,
    soft_delete_memory, update_memory,
};
pub use models::*;
pub use service::*;
