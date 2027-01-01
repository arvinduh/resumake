//! Project scaffolding for résumé repositories.
//!
//! Owns writing the starter `content.yaml`, `resumake.toml`, `.gitignore`, and
//! GitHub Actions workflows for checking and releasing the résumé.

use std::fs;
use std::path;

use thiserror;

/// Bundled starter `content.yaml`.
const INIT_TEMPLATE: &str = include_str!("embedded/init_template.yaml");

/// Bundled starter `resumake.toml`.
const INIT_MANIFEST: &str = include_str!("embedded/init_manifest.toml");

/// Bundled GitHub Actions CI workflow.
const CI_WORKFLOW: &str = include_str!("embedded/workflows/ci.yml");

/// Bundled GitHub Actions release workflow.
const RELEASE_WORKFLOW: &str = include_str!("embedded/workflows/release.yml");

/// Starter content filename.
pub const CONTENT_FILE: &str = "content.yaml";

/// Canonical schema URL for content IDE completion.
pub const SCHEMA_URL: &str = "https://raw.githubusercontent.com/arvinduh/resumake/main/schemas/content.schema.json";

/// Errors originating from scaffolding.
#[derive(Debug, thiserror::Error)]
pub enum Error {
  /// Target file already exists and overwriting was not requested.
  #[error("file '{}' already exists", path.display())]
  AlreadyExists {
    /// Conflicting path.
    path: path::PathBuf,
  },
  /// Standard I/O error during file operations.
  #[error(transparent)]
  Io(#[from] std::io::Error),
}

/// Starter `content.yaml` text for `name`.
fn content_template(name: &str) -> String {
  INIT_TEMPLATE
    .replace("CANDIDATE_NAME", name)
    .replace("RESUMAKE_SCHEMA_URL", SCHEMA_URL)
}

/// Fills the pinned CLI version into a bundled workflow.
fn workflow(template: &str) -> String {
  template.replace("RSMK_VERSION", env!("CARGO_PKG_VERSION"))
}

/// Scaffolds a résumé project into `target_dir` and returns the files written.
///
/// Writes `content.yaml`, `resumake.toml`, `.gitignore`, and
/// `.github/workflows/{ci,release}.yml`.
///
/// Without `force`, an existing `content.yaml` or `resumake.toml` is an error
/// and the other files are left as they are.
///
/// # Errors
/// Returns [`Error::AlreadyExists`] if `content.yaml` or `resumake.toml`
/// exists without `force`, or [`Error::Io`] on write failure.
pub fn init(
  target_dir: &path::Path,
  name: &str,
  force: bool,
) -> Result<Vec<path::PathBuf>, Error> {
  let workflows = path::Path::new(".github").join("workflows");
  let files = [
    (path::PathBuf::from(CONTENT_FILE), content_template(name)),
    (
      path::PathBuf::from(crate::manifest::MANIFEST_FILE),
      INIT_MANIFEST
        .replace("RESUMAKE_MANIFEST_SCHEMA_URL", crate::manifest::SCHEMA_URL),
    ),
    (
      path::PathBuf::from(".gitignore"),
      "*.pdf\n.rsmk/\n".to_string(),
    ),
    (workflows.join("ci.yml"), workflow(CI_WORKFLOW)),
    (workflows.join("release.yml"), workflow(RELEASE_WORKFLOW)),
  ];

  if !force
    && let Some((existing, _)) = files[..2]
      .iter()
      .find(|(rel, _)| target_dir.join(rel).exists())
  {
    return Err(Error::AlreadyExists {
      path: target_dir.join(existing),
    });
  }

  let mut created = Vec::new();
  for (rel, text) in files {
    let path = target_dir.join(rel);
    if !force && path.exists() {
      continue;
    }
    if let Some(parent) = path.parent() {
      fs::create_dir_all(parent)?;
    }
    fs::write(&path, text)?;
    created.push(path);
  }
  Ok(created)
}
