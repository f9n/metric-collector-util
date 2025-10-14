use anyhow::Result;
use clap::{Parser, Subcommand};

mod alloy;
mod cli;

use cli::AlloyCommands;

#[derive(Parser)]
#[command(name = "metric-collector-util")]
#[command(about = "Diagnostic utility for Grafana Alloy, Prometheus, and OTEL Collector", long_about = None)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Grafana Alloy diagnostics and management
    Alloy {
        #[command(subcommand)]
        command: AlloyCommands,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Alloy { command } => {
            alloy::handle_command(command).await?;
        }
    }

    Ok(())
}
