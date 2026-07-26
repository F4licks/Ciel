mod nullify;
mod settingsmonitor;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

use crate::settingsmonitor::{high_graphics, low_graphics};
use crate::nullify::nullify;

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

    #[command(name = "nullify", alias = "nu")]
    Nullify,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Performance => low_graphics()
            .context("Не удалось применить настройки performance / low graphics")?,

        Commands::Quality => high_graphics()
            .context("Не удалось применить настройки quality / high graphics")?,
        Commands::Nullify => nullify(),
    }

    Ok(())
}