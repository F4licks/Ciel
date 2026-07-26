mod settingsmonitor;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

use crate::settingsmonitor::{high_graphics, low_graphics};

#[derive(Parser)]
#[command(name = "Ciel")]
#[command(version = "0.0.2")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    #[command(name = "performance", alias = "pf")]
    Performance,

    #[command(name = "quality", alias = "ql")]
    Quality,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Performance => low_graphics()
            .context("Не удалось применить настройки performance / low graphics")?,

        Commands::Quality => high_graphics()
            .context("Не удалось применить настройки quality / high graphics")?,
    }

    Ok(())
}