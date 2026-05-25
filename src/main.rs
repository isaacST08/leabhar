use std::error::Error;

use clap::{
    CommandFactory, Parser, Subcommand, ValueEnum,
    builder::styling::{AnsiColor, Effects, Styles},
};
use clap_complete::{Shell, generate};

use color_eyre::{
    Result,
    eyre::{WrapErr, bail},
};
use enum_stringify::EnumStringify;

pub mod bookmark_db;
pub mod command_actions;
pub mod tui;
use crate::{
    command_actions::{
        download::download, generate_bibliography::generate_bibliography,
        init_project::init_project,
    },
    tui::runner::run_tui,
};

// **===================================**
// ||          <<<<< CLI >>>>>          ||
// **===================================**

fn get_styles() -> Styles {
    Styles::styled()
        .header(AnsiColor::Yellow.on_default().effects(Effects::BOLD))
        .usage(AnsiColor::Green.on_default().effects(Effects::BOLD))
        .literal(AnsiColor::Green.on_default().effects(Effects::BOLD))
        .placeholder(AnsiColor::Green.on_default())
        .error(AnsiColor::Red.on_default().effects(Effects::BOLD))
        .valid(AnsiColor::Green.on_default().effects(Effects::BOLD))
        .invalid(AnsiColor::Yellow.on_default().effects(Effects::BOLD))
}

/// Leabhar - Project bookmark manager
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
#[command(styles = get_styles())]
struct Args {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Initialize a new Leabhar project.
    Init {},

    /// Download all bookmarks flagged for download.
    Download {},

    /// Generate a bibliography file for importing into other programs.
    Generate {
        /// The bibliography style to generate.
        #[arg(value_enum)]
        style: BibliographyStyles,

        /// The name of the output file.
        #[arg(short, long)]
        output: Option<String>,
    },

    /// Generate shell completions.
    Completions {
        /// Shell to generate completions for.
        #[arg(value_enum)]
        shell: Shell,

        /// The name of the binary to generate completions for.
        #[arg(long, default_value = "leabhar")]
        bin: String,
    },
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug, ValueEnum, EnumStringify)]
pub enum BibliographyStyles {
    Bibtex,
    Hayagriva,
}

// **====================================**
// ||          <<<<< MAIN >>>>>          ||
// **====================================**

// pub fn main() -> Result<(), Box<dyn Error>> {
pub fn main() -> Result<()> {
    color_eyre::install()?;

    let args = Args::parse();

    match &args.command {
        Some(Commands::Init {}) => {
            init_project()?;
        }
        Some(Commands::Download {}) => {
            download();
        }
        Some(Commands::Generate { style, output }) => {
            generate_bibliography(style, output);
        }
        Some(Commands::Completions { shell, bin }) => {
            let mut cmd = Args::command();
            generate(*shell, &mut cmd, bin, &mut std::io::stdout());
        }

        None => {
            run_tui()?;
        }
    }

    Ok(())
}
