use clap::{Parser, Subcommand};
use anyhow::Result;
use km::commands;

#[derive(Parser)]
#[command(name = "km")]
#[command(about = "Knowledge management CLI tool", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize km with configuration
    Init,

    /// Browse note graph interactively
    Graph {
        /// Starting note ID (defaults to most recent)
        note: Option<String>,
    },

    /// Create a new note
    New {
        /// Optional title for the note
        title: Option<String>,

        /// Skip auto-sync after creation
        #[arg(long)]
        no_sync: bool,
    },

    /// Import existing file as a note
    Add {
        /// Path to file to import
        file: String,

        /// Skip auto-sync after import
        #[arg(long)]
        no_sync: bool,
    },

    /// Search notes by content
    Find {
        /// Search query
        query: Option<String>,

        /// Interactive mode with TUI
        #[arg(short = 'i', long)]
        interactive: bool,

        /// Show only orphaned notes (no links in or out)
        #[arg(long)]
        orphaned: bool,

        /// Show only top-level notes (has backlinks, no outgoing)
        #[arg(long)]
        top_level: bool,

        /// Show only starter notes (has outgoing, no backlinks)
        #[arg(long)]
        starter: bool,
    },

    /// Show a specific note
    Show {
        /// Note ID or search term
        note: String,
    },

    /// List recent notes
    Ls {
        /// Number of recent notes to show
        #[arg(long, default_value = "20")]
        recent: usize,
    },

    /// Add literature reference to a note
    Lit {
        /// Citation text
        citation: String,

        /// URL of the source
        #[arg(long)]
        url: Option<String>,

        /// Note about the source
        #[arg(long)]
        note: Option<String>,

        /// Skip auto-sync
        #[arg(long)]
        no_sync: bool,
    },

    /// Sync with remote repository
    Sync,

    /// Force rebuild of search index
    Reindex,

    /// Semantic/vector search
    Vector {
        /// Search query
        query: String,

        /// Maximum results to return
        #[arg(short = 'l', long, default_value = "10")]
        limit: usize,

        /// Interactive mode with TUI
        #[arg(short = 'i', long)]
        interactive: bool,
    },

    /// Manage git remote
    Remote {
        #[command(subcommand)]
        command: RemoteCommands,
    },
}

#[derive(Subcommand)]
enum RemoteCommands {
    /// Add origin remote
    Add {
        /// Remote repository URL
        url: String,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init => {
            commands::init::execute()?;
        }
        Commands::Graph { note } => {
            commands::graph::execute(note)?;
        }
        Commands::New { title, no_sync } => {
            commands::new::execute(title, !no_sync)?;
        }
        Commands::Add { file, no_sync } => {
            commands::add::execute(&file, !no_sync)?;
        }
        Commands::Find { query, interactive, orphaned, top_level, starter } => {
            commands::find::execute(query.as_deref(), interactive, orphaned, top_level, starter)?;
        }
        Commands::Show { note } => {
            commands::show::execute(&note)?;
        }
        Commands::Ls { recent } => {
            commands::ls::execute(recent)?;
        }
        Commands::Lit { citation, url, note, no_sync } => {
            commands::lit::execute(&citation, url.as_deref(), note.as_deref(), !no_sync)?;
        }
        Commands::Sync => {
            commands::sync::execute()?;
        }
        Commands::Reindex => {
            commands::reindex::execute()?;
        }
        Commands::Vector { query, limit, interactive } => {
            commands::vector::execute(&query, limit, interactive)?;
        }
        Commands::Remote { command } => {
            match command {
                RemoteCommands::Add { url } => {
                    commands::remote::execute_add(url)?;
                }
            }
        }
    }

    Ok(())
}
