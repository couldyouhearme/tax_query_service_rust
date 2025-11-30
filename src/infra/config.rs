use std::env;
use tracing_subscriber::EnvFilter;

pub fn init_tracing() {
    tracing_subscriber::fmt()
        .with_env_filter((EnvFilter::from_default_env()))
        .init();
}

pub fn get_port() -> u16 {
    env::var("PORT")
        .unwrap_or_else(|_| "3000".into())
        .parse::<u16>()
        .expect("PORT must be a number")
}
