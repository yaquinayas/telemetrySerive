use thiserror::Error;

#[derive(Debug, Error)]
pub enum TelemetrySessionError {
    #[error("invalid state transition")]
    InvalidStateTransition,

    #[error("session already completed")]
    SessionAlreadyCompleted,

    #[error("session already paused")]
    SessionAlreadyPaused,

    #[error("session is not paused")]
    SessionNotPaused,

    #[error("response already linked")]
    ResponseAlreadyLinked,

    #[error("invalid duration")]
    InvalidDuration,

    #[error("active duration window already exists")]
    ActiveDurationWindowAlreadyExists,

    #[error("concurrent conflict")]
    ConcurrentConflict,

    #[error("persistence error")]
    PersistenceError,

    #[error("invalid source")]
    InvalidSource,

    #[error("invalid context")]
    InvalidContext,

    #[error("invalid metadata")]
    InvalidMetadata,

    #[error("session not active")]
    SessionNotActive,

    #[error("teacher_id does not match telemetry session")]
    TeacherSessionMismatch,
}
