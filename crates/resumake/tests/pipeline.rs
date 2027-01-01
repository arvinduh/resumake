//! End-to-end tests of the library pipeline: scaffold, manifest, validate,
//! compile, and telemetry gates.
//!
//! Exercises only the public API, the way the `rsmk` binary drives it. CLI
//! argument parsing and output live in the binary and are covered there.

use std::fmt;
use std::fs;
use std::path;

use jsonschema;
use resumake;
use serde_json;
use tempfile;
use toml;

/// Scaffolds a starter project in `dir` and returns its content path.
fn scaffold(dir: &path::Path) -> path::PathBuf {
  resumake::scaffold::init(dir, "Jane Doe", false)
    .expect("scaffolding into an empty directory succeeds");
  dir.join(resumake::scaffold::CONTENT_FILE)
}

/// Writes `yaml` to `content.yaml` in `dir` and returns its path.
fn write_content(dir: &path::Path, yaml: &str) -> path::PathBuf {
  let path = dir.join("content.yaml");
  fs::write(&path, yaml).expect("content.yaml writable");
  path
}

#[test]
fn starter_content_and_manifest_pass_validation() {
  let dir = tempfile::tempdir().expect("temp dir is creatable");
  let content = scaffold(dir.path());

  resumake::schema::validate_file(&content)
    .expect("scaffolded content.yaml validates against content schema");

  let manifest_path = dir.path().join(resumake::manifest::MANIFEST_FILE);
  let manifest = resumake::manifest::load(&manifest_path)
    .expect("starter resumake.toml parses");
  let main_doc = manifest
    .docs
    .get("main")
    .expect("starter manifest defines docs.main");
  assert!(main_doc.publish, "starter docs.main opts into publish");

  let raw_toml = fs::read_to_string(&manifest_path).expect("manifest readable");
  let parsed_toml: toml::Value =
    toml::from_str(&raw_toml).expect("starter manifest is valid TOML");
  let json_manifest =
    serde_json::to_value(parsed_toml).expect("TOML converts to JSON value");
  let manifest_schema = resumake::manifest::generate_schema();
  let validator = jsonschema::validator_for(&manifest_schema)
    .expect("manifest JSON schema compiles");
  assert!(
    validator.is_valid(&json_manifest),
    "starter resumake.toml validates against manifest JSON schema"
  );
}

#[test]
fn starter_content_compiles_to_one_page() {
  let dir = tempfile::tempdir().expect("temp dir is creatable");
  let content = scaffold(dir.path());

  let (_, report) = resumake::render::compile(&content, None, dir.path())
    .expect("starter résumé compiles with the embedded template");

  assert_eq!(report.page_count, 1, "the starter résumé fits on one page");
  assert!(
    report.missing_fonts.is_empty(),
    "starter embedded Libertinus Serif font is always present"
  );
}

#[test]
fn yml_speaking_and_a4_paper_size_compile_accurately() {
  let dir = tempfile::tempdir().expect("temp dir is creatable");
  let path = dir.path().join("cv.yml");
  let content = r#"
meta:
  name: "Jane Doe"
  contact:
    - name: "jane@example.com"

theme:
  font_family: "Libertinus Serif"
  paper_size: "a4"
  bullet_marker: "dash"
  name_weight: "bold"
  section_weight: "bold"
  section_case: "small-caps"
  section_style: "none"

sections:
  - title: "Talks"
    speaking:
      - title: "Designing Fast Compilers"
        event: "SystemsConf"
        date: "2025"
        url: "https://example.com/talk"
"#;
  fs::write(&path, content).expect("cv.yml is writable");

  resumake::schema::validate_file(&path)
    .expect(".yml file with top-level theme and speaking title validates");

  let (doc, report) = resumake::render::compile(&path, None, dir.path())
    .expect(".yml file with speaking section and A4 renders cleanly");
  assert_eq!(report.page_count, 1, "A4 speaking résumé is one page");

  let width_pt = doc.pages()[0].frame.width().to_pt();
  let a4_width_pt = 210.0 / 25.4 * 72.0;
  assert!(
    (width_pt - a4_width_pt).abs() < 1.0,
    "paper_size: a4 must render ~595.28pt width, got {width_pt}"
  );
}

#[test]
fn removed_and_misspelled_fields_are_rejected() {
  let cases = [
    (
      "meta.version",
      r#"
meta:
  name: "Jane Doe"
  version: "1.0.0"
  contact: [{ name: "a@b.c" }]
sections: []
"#,
    ),
    (
      "meta.theme",
      r#"
meta:
  name: "Jane Doe"
  contact: [{ name: "a@b.c" }]
  theme:
    paper_size: "us-letter"
sections: []
"#,
    ),
    (
      "meta.keywords",
      r#"
meta:
  name: "Jane Doe"
  keywords: ["rust"]
  contact: [{ name: "a@b.c" }]
sections: []
"#,
    ),
    (
      "role.team",
      r#"
meta:
  name: "Jane Doe"
  contact: [{ name: "a@b.c" }]
sections:
  - title: "Experience"
    experience:
      - org: "Acme"
        roles:
          - title: "Engineer"
            dates: "2024"
            team: "Core"
"#,
    ),
    (
      "experience alias company",
      r#"
meta:
  name: "Jane Doe"
  contact: [{ name: "a@b.c" }]
sections:
  - title: "Experience"
    experience:
      - company: "Acme"
        roles: []
"#,
    ),
    (
      "section type and items",
      r#"
meta:
  name: "Jane Doe"
  contact: [{ name: "a@b.c" }]
sections:
  - title: "Experience"
    type: "experience"
    items:
      - org: "Acme"
        bogus_typo: 1
        roles: []
"#,
    ),
    (
      "bare string contact",
      r#"
meta:
  name: "Jane Doe"
  contact: ["a@b.c"]
sections: []
"#,
    ),
  ];

  let dir = tempfile::tempdir().expect("temp dir is creatable");
  for (field_name, yaml) in cases {
    let path = write_content(dir.path(), yaml);
    let err = resumake::schema::validate_file(&path)
      .expect_err("removed or misspelled fields must fail validation");
    assert!(
      matches!(err, resumake::schema::Error::ValidationFailed { .. }),
      "expected ValidationFailed for removed field {field_name}"
    );
  }
}

/// A one-org résumé with `n` single-bullet roles. 26 spans two pages;
/// 22 fills about 91% of one.
fn roles_yaml(n: usize) -> String {
  let mut items = String::new();
  for i in 1..=n {
    let _ = fmt::Write::write_fmt(
      &mut items,
      format_args!(
        "          - title: \"Engineer {i}\"\n            dates: \
         \"2024\"\n            bullets:\n              \
         - \"Short bullet {i}.\"\n"
      ),
    );
  }
  format!(
    "meta:\n  name: \"Jane Doe\"\n  contact: [{{ name: \"a@b.c\" }}]\ntheme:\n  \
     font_family: \"Libertinus Serif\"\nsections:\n  - title: \
     \"Experience\"\n    experience:\n      - org: \"Acme\"\n        roles:\n\
     {items}"
  )
}

// 0.2.0 dropped the flex gaps outright on a page it judged unbounded. The fr
// gaps had been absorbing the block spacing around them, so dropping them made
// a nearly full page taller than its measured height and pushed it onto a
// second page. A ~91% page must stay one page.
#[test]
fn nearly_full_page_stays_on_one_page() {
  let dir = tempfile::tempdir().expect("temp dir is creatable");
  let path = write_content(dir.path(), &roles_yaml(22));

  let (_, report) = resumake::render::compile(&path, None, dir.path())
    .expect("near-full résumé compiles");

  assert_eq!(report.page_count, 1, "a ~91% page must not spill");
  assert!(
    report.fill_pct > 85.0 && report.fill_pct < 98.0,
    "fill ({}) should be the page's natural ~91%",
    report.fill_pct
  );
}

#[test]
fn multi_page_reports_true_final_page_fill_and_enforces_min_fill() {
  let dir = tempfile::tempdir().expect("temp dir is creatable");
  let path = write_content(dir.path(), &roles_yaml(26));

  let (_, report) = resumake::render::compile(&path, None, dir.path())
    .expect("multi-page résumé compiles");

  assert!(report.page_count >= 2, "document spans multiple pages");
  assert!(
    report.fill_pct < 98.0,
    "final page fill ({}) must not be hardcoded to 100%",
    report.fill_pct
  );
  assert!(
    report.spare_in > 0.2,
    "final page spare inches ({}) must be > 0",
    report.spare_in
  );

  let strict_fill = resumake::telemetry::TelemetryPolicy {
    max_pages: report.page_count,
    min_fill: Some(99.0),
    ..resumake::telemetry::TelemetryPolicy::default()
  };
  assert!(
    !strict_fill.evaluate(&report).passed(),
    "min_fill: 99% fails when final page is partially filled"
  );
}

#[test]
fn wrapped_bullet_reports_line_count_and_orphan_tail() {
  let dir = tempfile::tempdir().expect("temp dir is creatable");
  let path = dir.path().join("content.yaml");
  let yaml = r#"
meta:
  name: "Jane Doe"
  contact: [{ name: "a@b.c" }]
theme:
  font_family: "Libertinus Serif"
sections:
  - title: "Experience"
    experience:
      - org: "Acme"
        roles:
          - title: "Engineer"
            dates: "2024"
            bullets:
              - "Engineered distributed streaming ingestion
                pipeline handling high-throughput workloads
                reliably across regions daily."
"#;
  fs::write(&path, yaml).expect("wrapped bullet content writable");

  let (_, report) = resumake::render::compile(&path, None, dir.path())
    .expect("wrapped bullet document compiles");
  assert_eq!(report.line_wraps.len(), 1, "one wrapped bullet expected");
  let wrapped = &report.line_wraps[0];
  assert_eq!(wrapped.lines, 2, "bullet wrapped to exactly 2 lines");
  let tail = wrapped
    .tail_fill
    .expect("classic.typ reports tail_fill on wrapped bullets");
  assert!(
    tail > 0.0 && tail < resumake::telemetry::ORPHAN_TAIL_PCT,
    "expected short trailing wrap (< 20%), got {tail}%"
  );

  let warn_policy = resumake::telemetry::TelemetryPolicy {
    max_bullet_lines: 2,
    orphan_lines: resumake::telemetry::OrphanPolicy::Warn,
    ..resumake::telemetry::TelemetryPolicy::default()
  };
  let warn_out = warn_policy.evaluate(&report);
  assert!(warn_out.passed(), "orphan_lines=warn does not fail build");
  assert_eq!(warn_out.warnings.len(), 1, "emits one orphan warning");

  let error_policy = resumake::telemetry::TelemetryPolicy {
    max_bullet_lines: 2,
    orphan_lines: resumake::telemetry::OrphanPolicy::Error,
    ..resumake::telemetry::TelemetryPolicy::default()
  };
  assert!(
    !error_policy.evaluate(&report).passed(),
    "orphan_lines=error fails on short trailing wrap"
  );
}

#[test]
fn strict_fonts_detects_missing_font_family() {
  let dir = tempfile::tempdir().expect("temp dir is creatable");
  let path = dir.path().join("content.yaml");
  let yaml = r#"
meta:
  name: "Jane Doe"
  contact: [{ name: "a@b.c" }]
theme:
  font_family: "ResumakeNonexistentFontXYZ"
sections: []
"#;
  fs::write(&path, yaml).expect("missing font YAML writable");

  let (_, report) = resumake::render::compile(&path, None, dir.path())
    .expect("Typst compiles via fallback font list");
  assert_eq!(
    report.missing_fonts,
    vec!["ResumakeNonexistentFontXYZ"],
    "FontBook reports the missing requested font family"
  );

  let strict = resumake::telemetry::TelemetryPolicy::default();
  assert!(
    !strict.evaluate(&report).passed(),
    "strict_fonts=true rejects missing requested font"
  );

  let relaxed = resumake::telemetry::TelemetryPolicy {
    strict_fonts: false,
    ..resumake::telemetry::TelemetryPolicy::default()
  };
  let relaxed_out = relaxed.evaluate(&report);
  assert!(relaxed_out.passed(), "strict_fonts=false permits fallback");
  assert_eq!(relaxed_out.warnings.len(), 1, "warns on font fallback");
}

#[test]
fn manifest_publish_defaults_false_and_discovery_stops_at_git() {
  let dir = tempfile::tempdir().expect("temp dir is creatable");
  let manifest_path = dir.path().join("resumake.toml");
  fs::write(
    &manifest_path,
    r#"
[docs.draft]
content = "tracks/draft.yaml"

[docs.pub]
content = "content.yaml"
publish = true
"#,
  )
  .expect("manifest writable");
  let manifest =
    resumake::manifest::load(&manifest_path).expect("manifest parses");
  assert!(
    !manifest.docs["draft"].publish,
    "publish defaults to false on [docs.<name>] entries"
  );
  assert!(
    manifest.docs["pub"].publish,
    "explicit publish=true sets true"
  );

  fs::write(&manifest_path, "[build]\nfont_path = \"fonts\"\n")
    .expect("manifest writable");
  assert!(
    resumake::manifest::load(&manifest_path).is_err(),
    "unknown fields in resumake.toml are rejected"
  );

  fs::write(&manifest_path, "").expect("outer manifest");
  let repo = dir.path().join("inner");
  let nested = repo.join("tracks");
  fs::create_dir_all(repo.join(".git")).expect(".git dir creatable");
  fs::create_dir_all(&nested).expect("nested dir creatable");

  assert!(
    resumake::manifest::discover(&nested).is_none(),
    "manifest discovery halts at inner .git boundary"
  );
}

#[test]
fn ejected_template_compiles_from_disk() {
  // Regression: ejected templates once failed to resolve from disk because
  // their absolute path was used as the Typst virtual path.
  let dir = tempfile::tempdir().expect("temp dir is creatable");
  let content = scaffold(dir.path());
  resumake::templates::eject(dir.path(), false).expect("eject succeeds");

  let source =
    resumake::templates::resolve("templates/classic.typ", dir.path())
      .expect("the ejected template resolves");
  assert!(
    matches!(source, resumake::templates::TemplateSource::File(_)),
    "a template path resolves to the file on disk"
  );

  resumake::render::compile(
    &content,
    Some("templates/classic.typ"),
    dir.path(),
  )
  .expect("the résumé compiles with the ejected template");
}

#[test]
fn second_init_without_force_is_refused() {
  let dir = tempfile::tempdir().expect("temp dir is creatable");
  scaffold(dir.path());

  let err = resumake::scaffold::init(dir.path(), "Jane Doe", false)
    .expect_err("re-initializing an existing project needs force");
  assert!(
    matches!(err, resumake::scaffold::Error::AlreadyExists { .. }),
    "the refusal names the existing file"
  );
}

#[test]
fn unknown_template_is_rejected() {
  let dir = tempfile::tempdir().expect("temp dir is creatable");

  let err = resumake::templates::resolve("no-such-template", dir.path())
    .expect_err("an unknown template name does not resolve");
  assert!(
    matches!(err, resumake::templates::Error::NotFound { .. }),
    "an unknown template is NotFound"
  );
}

#[test]
fn scaffolded_workflows_pin_the_setup_action_and_stage_dist() {
  let pinned = format!("setup@{}", env!("CARGO_PKG_VERSION"));
  let dir = tempfile::tempdir().expect("temp dir is creatable");
  scaffold(dir.path());
  let read = |name: &str| {
    fs::read_to_string(dir.path().join(".github/workflows").join(name))
      .expect("scaffolded workflow readable")
  };
  let release = read("release.yml");

  for workflow in [read("ci.yml"), release.clone()] {
    assert!(
      workflow.contains(&pinned),
      "the setup action ref is a tag that exists for this release"
    );
  }

  assert!(
    release.contains("rsmk build --out-dir .rsmk/dist"),
    "release workflow stages outputs into .rsmk/dist"
  );
  assert!(
    release.contains(".rsmk/dist/*.pdf"),
    "release workflow attaches .rsmk/dist/*.pdf"
  );
}

#[test]
fn committed_schemas_match_generated_output() {
  let schemas_dir =
    path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schemas");

  let committed_content: serde_json::Value = serde_json::from_str(
    &fs::read_to_string(schemas_dir.join("content.schema.json"))
      .expect("schemas/content.schema.json readable"),
  )
  .expect("schemas/content.schema.json parses as JSON");
  assert_eq!(
    committed_content,
    resumake::schema::generate_schema(),
    "schemas/content.schema.json must match resumake::schema::generate_schema()"
  );

  let committed_manifest: serde_json::Value = serde_json::from_str(
    &fs::read_to_string(schemas_dir.join("manifest.schema.json"))
      .expect("schemas/manifest.schema.json readable"),
  )
  .expect("schemas/manifest.schema.json parses as JSON");
  assert_eq!(
    committed_manifest,
    resumake::manifest::generate_schema(),
    "schemas/manifest.schema.json must match \
     resumake::manifest::generate_schema()"
  );
}
