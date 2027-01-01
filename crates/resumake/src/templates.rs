//! Résumé template resolution and ejection.
//!
//! Owns resolving the built-in `classic` template or a `.typ` file on disk,
//! and ejecting `classic` into a project so it can be edited.

use std::fs;
use std::path;

use thiserror;

/// Name of the built-in template.
pub const DEFAULT_TEMPLATE: &str = "classic";

/// Bundled `classic` Typst template.
const EMBEDDED_CLASSIC: &str = include_str!("embedded/templates/classic.typ");

/// Errors originating from template operations.
#[derive(Debug, thiserror::Error)]
pub enum Error {
  /// The template is neither `classic` nor an existing file.
  #[error(
    "template '{name}' is not '{DEFAULT_TEMPLATE}' or a .typ file in the project"
  )]
  NotFound {
    /// Requested template.
    name: String,
  },
  /// Target template file already exists and overwrite was not forced.
  #[error("template file '{}' already exists", path.display())]
  AlreadyExists {
    /// Path to existing file.
    path: path::PathBuf,
  },
  /// I/O error during template ejection.
  #[error(transparent)]
  Io(#[from] std::io::Error),
}

/// Resolved template source: the embedded `classic` or a file on disk.
#[derive(Debug)]
pub enum TemplateSource {
  /// The embedded `classic` template.
  Embedded,
  /// On-disk Typst file.
  File(path::PathBuf),
}

/// Resolves `classic`, or a `.typ` path relative to `project_root` (or
/// absolute).
///
/// # Errors
/// Returns [`Error::NotFound`] if the name is not `classic` and no such file
/// exists.
pub fn resolve(
  template: &str,
  project_root: &path::Path,
) -> Result<TemplateSource, Error> {
  if template == DEFAULT_TEMPLATE {
    return Ok(TemplateSource::Embedded);
  }
  let file = project_root.join(template);
  if file.is_file() {
    Ok(TemplateSource::File(file))
  } else {
    Err(Error::NotFound {
      name: template.to_string(),
    })
  }
}

/// Returns the embedded `classic` template source.
#[must_use]
pub fn embedded_source() -> &'static str {
  EMBEDDED_CLASSIC
}

/// Ejects `classic` into `dest_dir/templates/classic.typ`.
///
/// # Errors
/// Returns [`Error::AlreadyExists`] if the file exists without `force`, or
/// [`Error::Io`] on write failure.
pub fn eject(
  dest_dir: &path::Path,
  force: bool,
) -> Result<path::PathBuf, Error> {
  let target_dir = dest_dir.join("templates");
  let target_file = target_dir.join(format!("{DEFAULT_TEMPLATE}.typ"));
  if target_file.exists() && !force {
    return Err(Error::AlreadyExists { path: target_file });
  }
  fs::create_dir_all(&target_dir)?;
  fs::write(&target_file, EMBEDDED_CLASSIC)?;
  Ok(target_file)
}
