//! Handler for `rsmk eject`.
//!
//! Copies the built-in `classic` template into the project for editing.

use std::path;

use clap;
use resumake;

use crate::cli;

/// Command line arguments for `rsmk eject`.
#[derive(clap::Args)]
pub struct EjectArgs {
  /// Overwrite `templates/classic.typ` if it already exists
  #[arg(short, long)]
  pub force: bool,
}

impl EjectArgs {
  /// Runs the eject command.
  ///
  /// # Errors
  /// Returns [`cli::Error`] if the file exists without `--force` or cannot be
  /// written.
  #[expect(clippy::print_stdout, reason = "CLI output")]
  pub fn run(self, quiet: bool) -> Result<(), cli::Error> {
    let file = resumake::templates::eject(path::Path::new("."), self.force)?;
    if !quiet {
      println!("Ejected the classic template to '{}'", file.display());
      println!(
        "Set `template = \"{}\"` under [build] in resumake.toml to use it.",
        file.strip_prefix(".").unwrap_or(&file).display()
      );
    }
    Ok(())
  }
}
