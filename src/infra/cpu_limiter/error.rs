#[derive(Debug, thiserror::Error)]
pub(crate) enum CpuLimitError {
    #[error("no CPU slot became free in time")]
    Busy,
    #[error(transparent)]
    Join(#[from] tokio::task::JoinError),
}
