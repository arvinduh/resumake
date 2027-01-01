//! Résumé document schema models, JSON Schema generation, and validation.
//!
//! Owns the typed shape of résumé YAML documents, Draft-07 JSON Schema
//! generation via `schemars`, and validation via `jsonschema`.

use std::collections;
use std::fs;
use std::path;

use jsonschema;
use schemars;
use serde;
use serde_json;
use serde_yaml;
use thiserror;

/// Errors originating from schema validation and document parsing.
#[derive(Debug, thiserror::Error)]
pub enum Error {
  /// YAML parsing failure.
  #[error("failed to parse YAML content at '{}': {source}", path.display())]
  YamlParse {
    /// Target file path.
    path: path::PathBuf,
    /// Underlying YAML error.
    #[source]
    source: serde_yaml::Error,
  },
  /// Converting parsed YAML to JSON for validation failed.
  #[error("failed to convert content to JSON: {0}")]
  Json(#[from] serde_json::Error),
  /// Content failed JSON Schema validation.
  #[error("content failed schema validation:\n{details}")]
  ValidationFailed {
    /// Aggregated validation diagnostics.
    details: String,
  },
  /// Standard I/O error reading content files.
  #[error(transparent)]
  Io(#[from] std::io::Error),
}

/// Top-level résumé document root.
#[derive(Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ResumeDocument {
  /// Candidate metadata and contact details.
  pub meta: Meta,
  /// Visual styling tokens (typography, margins, colors, paper size).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub theme: Option<ThemeConfig>,
  /// Ordered list of résumé sections.
  pub sections: Vec<Section>,
}

/// Candidate identity and contact items.
#[derive(Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Meta {
  /// Full display name of the candidate.
  pub name: String,
  /// Professional headline or role tagline.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub title: Option<String>,
  /// Availability badge, clearance, or work authorization status.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub badge: Option<String>,
  /// Contact items (email, phone, `LinkedIn`, GitHub, portfolio, etc.).
  pub contact: Vec<ContactItem>,
  /// Free-form key-values the template ignores (e.g. a résumé version).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub extra: Option<collections::BTreeMap<String, serde_json::Value>>,
}

/// A contact item with a label and optional link.
#[derive(Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContactItem {
  /// Display label (e.g. "(555) 019-2834", "jane@example.com").
  pub name: String,
  /// URI link (e.g. "mailto:...", "https://...").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub link: Option<String>,
}

/// Visual theme design tokens configurable in the root `theme` block.
#[derive(Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ThemeConfig {
  /// Font family name (e.g. "Libertinus Serif", "Crimson Pro").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub font_family: Option<String>,
  /// Paper size ("us-letter", "a4").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub paper_size: Option<String>,
  /// Page margin (e.g. "0.5in", "0.4in", "36pt").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub margin: Option<String>,
  /// Accent color for section rules (e.g. "#2a2a2a", "#1a365d").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub accent_color: Option<String>,
  /// Body font size (e.g. "11pt", "10.5pt").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub body_size: Option<String>,
  /// Candidate name size (e.g. "24pt", "26pt").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub name_size: Option<String>,
  /// Candidate name font weight (e.g. "semibold", "bold").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub name_weight: Option<String>,
  /// Organization heading size (e.g. "12pt").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub org_size: Option<String>,
  /// Section header font size (e.g. "13pt").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub section_size: Option<String>,
  /// Section header font weight (e.g. "semibold", "bold").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub section_weight: Option<String>,
  /// Section header case ("uppercase", "small-caps", "none").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub section_case: Option<String>,
  /// Section header rule ("underline", "none").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub section_style: Option<String>,
  /// Section rule thickness (e.g. "0.5pt", "0pt").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub rule_thickness: Option<String>,
  /// Vertical spacing base unit (e.g. "0.52em").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub leading: Option<String>,
  /// How much spare page height gaps may absorb (e.g. 1.0, 0.0).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub stretch: Option<f64>,
  /// Bullet left indentation (e.g. "0.55em", "0.35em").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub bullet_indent: Option<String>,
  /// Space between bullet marker and text (e.g. "0.50em").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub bullet_body_indent: Option<String>,
  /// Bullet glyph ("bullet", "circle", "square", "dash", "triangle").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub bullet_marker: Option<String>,
  /// Secondary text color for dates, locations, and metadata.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub muted_color: Option<String>,
  /// Header alignment ("center" or "left").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub header_align: Option<String>,
  /// Spacing density preset ("compact", "comfortable", "spacious").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub density: Option<String>,
}

/// A résumé section: a title plus exactly one content key.
#[derive(Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Section {
  /// Section header title.
  pub title: String,
  /// Education: one institution or a list.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub education: Option<EducationValue>,
  /// Skills: category name to comma-separated skills.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub skills: Option<collections::BTreeMap<String, String>>,
  /// Work experience.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub experience: Option<Vec<ExperienceItem>>,
  /// Projects.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub projects: Option<Vec<ProjectItem>>,
  /// Publications and preprints.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub publications: Option<Vec<PublicationItem>>,
  /// Certifications and licenses.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub certifications: Option<Vec<CertificationItem>>,
  /// Awards and honors.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub awards: Option<Vec<AwardItem>>,
  /// Speaking engagements.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub speaking: Option<Vec<SpeakingItem>>,
  /// References, laid out two per row.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub references: Option<Vec<ReferenceItem>>,
  /// Bold-label lines (label to text).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub lines: Option<collections::BTreeMap<String, String>>,
  /// Plain bullet points.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub bullets: Option<Vec<String>>,
  /// A prose paragraph.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub text: Option<String>,
}

/// Education: a single institution or a list of them.
#[derive(Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(untagged)]
pub enum EducationValue {
  /// Single institution.
  Single(Box<EducationItem>),
  /// Several degrees or institutions.
  Multiple(Vec<EducationItem>),
}

/// Academic degree or institution item.
#[derive(Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EducationItem {
  /// University or institution name.
  pub institution: String,
  /// City, State / Country.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub location: Option<String>,
  /// Degree and major (e.g. "B.S. in Computer Science").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub degree: Option<String>,
  /// GPA (e.g. "3.95 / 4.00").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub gpa: Option<String>,
  /// Attendance dates (e.g. "Sep 2020 – Jun 2022").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub dates: Option<String>,
  /// Bold-label lines such as Coursework, Honors, or Thesis.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub lines: Option<collections::BTreeMap<String, String>>,
}

/// An organization holding one or more roles.
#[derive(Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExperienceItem {
  /// Company or organization name.
  pub org: String,
  /// City, State or "Remote".
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub location: Option<String>,
  /// Roles held at this organization, newest first.
  pub roles: Vec<RoleItem>,
}

/// A role within an organization.
#[derive(Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RoleItem {
  /// Job title (e.g. "Software Engineer - Platform").
  pub title: String,
  /// Date range (e.g. "Jul 2023 – Present").
  pub dates: String,
  /// Tech stack used in this role.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub stack: Option<String>,
  /// Accomplishment bullet points.
  #[serde(default)]
  pub bullets: Vec<String>,
}

/// A project.
#[derive(Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProjectItem {
  /// Project title.
  pub name: String,
  /// Tech stack or subtitle (e.g. "Rust · CUDA").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub stack: Option<String>,
  /// Date or period (e.g. "Jan 2024").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub date: Option<String>,
  /// Link to demo or repository.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub url: Option<String>,
  /// Accomplishment bullet points.
  #[serde(default)]
  pub bullets: Vec<String>,
}

/// A publication or preprint.
#[derive(Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PublicationItem {
  /// Publication title.
  pub title: String,
  /// Authors, comma-separated.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub authors: Option<String>,
  /// Conference, journal, or workshop (e.g. "`NeurIPS` 2024").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub venue: Option<String>,
  /// Publication date or year (e.g. "2024").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub date: Option<String>,
  /// DOI or publication link.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub url: Option<String>,
  /// Extra notes (e.g. "Oral Presentation, top 2%").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub notes: Option<String>,
}

/// A certification or license.
#[derive(Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CertificationItem {
  /// Credential name.
  pub name: String,
  /// Issuing body (e.g. "AWS").
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub issuer: Option<String>,
  /// Issue date.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub date: Option<String>,
  /// Verification URL.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub url: Option<String>,
}

/// An award, honor, or fellowship.
#[derive(Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AwardItem {
  /// Award title.
  pub name: String,
  /// Issuing organization.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub issuer: Option<String>,
  /// Date or year awarded.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub date: Option<String>,
  /// One-line context.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub summary: Option<String>,
}

/// A talk or presentation.
#[derive(Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SpeakingItem {
  /// Talk title.
  pub title: String,
  /// Conference or event name.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub event: Option<String>,
  /// Date of the talk.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub date: Option<String>,
  /// Slides or recording URL.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub url: Option<String>,
}

/// A professional reference.
#[derive(Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReferenceItem {
  /// Reference's name.
  pub name: String,
  /// Job title or role.
  pub role: String,
  /// Company or university.
  pub org: String,
}

/// Generates the canonical JSON Schema (Draft-07) for `ResumeDocument`.
#[must_use]
pub fn generate_schema() -> serde_json::Value {
  let settings = schemars::generate::SchemaSettings::draft07().with(|s| {
    s.definitions_path = "#/$defs/".into();
  });
  let generator = settings.into_generator();
  let schema = generator.into_root_schema_for::<ResumeDocument>();
  serde_json::to_value(schema).unwrap_or(serde_json::Value::Null)
}

/// Parses YAML content into a [`serde_json::Value`] for validation.
fn parse_value(
  content: &str,
  path: &path::Path,
) -> Result<serde_json::Value, Error> {
  let yaml_val: serde_yaml::Value =
    serde_yaml::from_str(content).map_err(|source| Error::YamlParse {
      path: path.to_path_buf(),
      source,
    })?;
  Ok(serde_json::to_value(&yaml_val)?)
}

/// Reads and parses a content file.
fn read_value(content_path: &path::Path) -> Result<serde_json::Value, Error> {
  parse_value(&fs::read_to_string(content_path)?, content_path)
}

/// Reads `meta.name` from a content file.
///
/// # Errors
/// Returns [`Error`] if the file cannot be read or parsed.
pub fn candidate_name(
  content_path: &path::Path,
) -> Result<Option<String>, Error> {
  Ok(
    read_value(content_path)?
      .pointer("/meta/name")
      .and_then(serde_json::Value::as_str)
      .map(str::to_string),
  )
}

/// Reads `theme.font_family` from a content file.
///
/// # Errors
/// Returns [`Error`] if the file cannot be read or parsed.
pub fn requested_font(
  content_path: &path::Path,
) -> Result<Option<String>, Error> {
  Ok(
    read_value(content_path)?
      .pointer("/theme/font_family")
      .and_then(serde_json::Value::as_str)
      .map(str::trim)
      .filter(|s| !s.is_empty())
      .map(str::to_string),
  )
}

/// Validates a YAML content file against the built-in JSON Schema.
///
/// # Errors
/// Returns [`Error`] if reading or parsing fails, or
/// [`Error::ValidationFailed`] if the content breaks the schema.
pub fn validate_file(content_path: &path::Path) -> Result<(), Error> {
  let content = read_value(content_path)?;
  let schema = generate_schema();
  let validator = jsonschema::validator_for(&schema).map_err(|e| {
    Error::ValidationFailed {
      details: format!("invalid built-in JSON schema: {e}"),
    }
  })?;

  let errors: Vec<String> = validator
    .iter_errors(&content)
    .map(|err| {
      let path = if err.instance_path().as_str().is_empty() {
        "<root>".to_string()
      } else {
        err.instance_path().to_string()
      };
      format!("  - {path}: {err}")
    })
    .collect();

  if errors.is_empty() {
    Ok(())
  } else {
    Err(Error::ValidationFailed {
      details: errors.join("\n"),
    })
  }
}
