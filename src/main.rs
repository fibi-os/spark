fn main() {
    if let Err(err) = spark::start_spark() {
        tracing::error!("Error occred in main(): {}", err);
        std::process::exit(1)
    };
}
