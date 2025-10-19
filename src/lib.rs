pub mod config;
pub mod error;
pub mod rclone;
pub mod utils;

use clap::{Parser, Subcommand};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

// Simple program to greet a person
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Run Backup
    Run {
        /// config file path
        #[arg(short = 'c', long, default_value = "./config.toml")]
        config: String,

        /// rclone config file path
        #[arg(short = 'r', long)]
        rclone_config: Option<String>,
    },

    /// Test Config
    Test {
        /// config file path
        #[arg(short, long, default_value = "./config.toml")]
        config: String,
    },
}

pub fn init_tracing() {
    let default_tracing_level = if cfg!(debug_assertions) {
        "s_backup=debug"
    } else {
        "s_backup=info"
    };

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| default_tracing_level.into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();
}
