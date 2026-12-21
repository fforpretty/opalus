//! Story Simulation (Phases 1.x–2.0 Scene V1).
//!
//! Independent of Agent Runtime. Generation uses Ask-style `complete()` only.

pub mod context;
pub mod engine;
pub mod models;
pub mod prompt;
pub mod repository;
pub mod service;

pub use context::{
    SimulationCardInjection, SimulationCardUsage, SimulationCardsUsage, SimulationContextUsage,
    SimulationHistoryUsage,
};
pub use engine::{
    cancel_turn, continue_turn, edit_resend_turn, recover_interrupted_messages, regenerate_turn,
    send_turn, SimulationContinueTurnInput, SimulationContinueTurnResult,
    SimulationEditResendInput, SimulationEditResendResult, SimulationRegenerateTurnInput,
    SimulationRegenerateTurnResult, SimulationSendTurnInput, SimulationSendTurnResult,
};
pub use models::*;
pub use service::*;
