//! Keep log writes off the event loop. Filter dependency output to avoid capturing payloads.
use std::path::Path;
use tracing_appender::{
    non_blocking::WorkerGuard,
    rolling::{RollingFileAppender, Rotation},
};

pub fn init(dir: &Path) -> Result<WorkerGuard, Box<dyn std::error::Error + Send + Sync>> {
    std::fs::create_dir_all(dir)?;
    let file = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("rayobar")
        .max_log_files(5)
        .build(dir)?;
    let (writer, guard) = tracing_appender::non_blocking(file);
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(writer)
        .with_max_level(tracing::Level::INFO)
        .finish();
    use tracing_subscriber::layer::SubscriberExt;
    let filter =
        tracing_subscriber::filter::filter_fn(|metadata| metadata.target().starts_with("rayobar"));
    tracing::subscriber::set_global_default(subscriber.with(filter))?;
    Ok(guard)
}
