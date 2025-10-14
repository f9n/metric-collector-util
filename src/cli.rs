use clap::Subcommand;

#[derive(Subcommand)]
pub enum AlloyCommands {
    /// List and manage peers in Alloy cluster
    Peers {
        #[command(subcommand)]
        command: PeersCommands,
    },
    /// Diagnose targets and report errors
    Diagnose {
        /// Alloy instance URL
        #[arg(long, default_value = "http://localhost:12345")]
        url: String,

        /// Filter by component ID
        #[arg(long)]
        component: Option<String>,

        /// Show only targets with errors
        #[arg(long)]
        errors_only: bool,

        /// Output format (table or json)
        #[arg(long, default_value = "table")]
        output_format: String,

        /// Enable verbose debug logging
        #[arg(short, long)]
        verbose: bool,
    },
}

#[derive(Subcommand)]
pub enum PeersCommands {
    /// List all peers in the Alloy cluster
    List {
        /// Alloy instance URL
        #[arg(long, default_value = "http://localhost:12345")]
        url: String,
    },
}
