/// Initializes the logger.
pub fn init_logger() -> anyhow::Result<()> {
    if let Err(error) = tracing_subscriber::fmt().compact().try_init() {
        return Err(anyhow::anyhow!(error));
    }
    Ok(())
}
