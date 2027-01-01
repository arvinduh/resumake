//! Handler for `rsmk init`.
//!
//! Scaffolds a résumé project with starter content, a manifest, and workflows.

use std::path;

use clap;
use resumake;

use crate::cli;

/// Command line arguments for `rsmk init`.
#[derive(clap::Args)]
pub struct InitArgs {
  /// Destination directory for the scaffold (defaults to `.`)
  #[arg(value_name = "DEST")]
  pub dest: Option<path::PathBuf>,

  /// Candidate display name
  #[arg(short, long, default_value = "Jane Doe")]
  pub name: String,

  /// Overwrite existing files
  #[arg(short, long)]
  pub force: bool,
}

impl InitArgs {
  /// Runs the init command.
  ///
  /// # Errors
  /// Returns [`cli::Error`] if file creation fails.
  #[expect(clippy::print_stdout, reason = "CLI output")]
  pub fn run(self, quiet: bool) -> Result<(), cli::Error> {
    let target_dir = self.dest.unwrap_or_else(|| path::PathBuf::from("."));
    let created =
      resumake::scaffold::init(&target_dir, self.name.trim(), self.force)?;

    if !quiet {
      println!("Initialized résumé project at '{}'", target_dir.display());
      for f in &created {
        println!("  created {}", f.display());
      }
    }
    Ok(())
  }
}
