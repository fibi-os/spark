mod logger;

use anyhow::Result;
use logger::init_logger;
use tracing::info;

/// Starts the Spark Compositor
pub fn start_spark() -> Result<()> {
    init_logger()?;
    info!("Starting Spark Compositor...");

    Ok(())
}
