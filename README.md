# Resumake (`rsmk`)

[![CI](https://github.com/arvinduh/resumake/actions/workflows/ci.yml/badge.svg)](https://github.com/arvinduh/resumake/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

`rsmk` compiles a résumé written in YAML to a PDF using Typst, and checks layout
telemetry as it builds: page count, final-page fill, line wraps, orphan trailing
lines, and font availability.

## Features

- **One binary**: Typst is compiled in, with embedded fonts, so there is no
  Typst CLI or external toolchain to install.
- **Same PDF everywhere**: only the embedded fonts and the project's `fonts/`
  folder are loaded, never system fonts, so a build on your laptop matches CI.
- **Project manifest (`resumake.toml`)**: Configure `[build]` settings,
  `[telemetry]` gates, and multiple named `[docs.<name>]` tracks (`publish`
  defaults to `false` so drafts never ship accidentally).
- **Layout telemetry**: Every check and build reports page fill percentages,
  spare vertical height, wrapped bullets, trailing orphan lines, and missing
  requested fonts (`strict_fonts`).
- **IDE IntelliSense**: Résumés (`.yaml`, `.yml`) and manifests are backed by
  strict Draft-07 JSON Schemas (`schemas/content.schema.json` and
  `schemas/manifest.schema.json`), so a misspelled key fails `rsmk check`.
- **Accessible PDFs**: Output is a tagged PDF, so pasted text preserves line
  breaks and parsers see headings and lists.
- **Adaptive spacing**: Every gap derives from `theme.leading`, and spare page
  height is shared across gaps (capped by `theme.stretch`), so shorter résumés
  breathe evenly.
- **Résumé CI**: `rsmk init` scaffolds GitHub Actions workflows that run
  `rsmk check` on every push and stage built PDFs into `.rsmk/dist/*.pdf` on tag
  releases.

## Install

On Linux (x64) and macOS (Apple Silicon):

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/arvinduh/resumake/releases/latest/download/rsmk-installer.sh | sh
```

On Windows (x64):

```powershell
powershell -c "irm https://github.com/arvinduh/resumake/releases/latest/download/rsmk-installer.ps1 | iex"
```

The installers verify checksums and put `rsmk` in `~/.local/bin`, or
`~/.cargo/bin` if that is where your binaries already live. Archives for each
platform are also attached to every
[release](https://github.com/arvinduh/resumake/releases/latest).

`rsmk update` replaces the running `rsmk` with the latest release, and
`rsmk update --check` only reports whether one exists.

## Quickstart

```sh
mkdir my-resume && cd my-resume
rsmk init --name "Jane Doe"
```

This writes:

- `resumake.toml`: build settings, telemetry rules, and `[docs.main]` target.
- `content.yaml`: starter sections with IDE schema IntelliSense.
- `.github/workflows/`: CI (`rsmk check`) and release workflows.
- `.gitignore`.

It does not run `git init`; do that yourself if you want a repository.

Edit `content.yaml`. Résumé documents separate `meta`, `theme`, and `sections`.
Each section has a `title` and one content key: `experience`, `education`,
`projects`, `skills`, `publications`, `certifications`, `awards`, `speaking`,
`references`, `lines`, `bullets`, or `text`.

```yaml
# yaml-language-server: $schema=https://raw.githubusercontent.com/arvinduh/resumake/main/schemas/content.schema.json
meta:
  name: "Jane Doe"
  title: "Software Engineer"
  contact:
    - name: "jane@example.com"
      link: "mailto:jane@example.com"
    - name: "github.com/janedoe"
      link: "https://github.com/janedoe"

theme:
  font_family: "Libertinus Serif"
  paper_size: "us-letter"
  margin: "0.5in"

sections:
  - title: "Experience"
    experience:
      - org: "Acme Corp"
        location: "San Francisco, CA"
        roles:
          - title: "Software Engineer"
            dates: "2023 - Present"
            bullets:
              - "Built a streaming pipeline that cut latency by 40%."

  - title: "Skills"
    skills:
      Languages: "Rust, Python, TypeScript, Go"
```

Manage build settings and tracks in `resumake.toml`:

```toml
#:schema https://raw.githubusercontent.com/arvinduh/resumake/main/schemas/manifest.schema.json

[build]
template = "classic" # or a .typ file, e.g. "templates/classic.typ"
# out_dir = "dist"

[telemetry]
max_pages = 1
max_bullet_lines = 1
strict_fonts = true
# min_pages = 1
# min_fill = 75.0
# orphan_lines = "ignore" # "ignore" | "warn" | "error"

[docs.main]
content = "content.yaml"
publish = true
```

Then verify and build:

```sh
rsmk build # builds all publish = true docs (e.g. jane_doe_resume.pdf)
rsmk check # checks all [docs] targets without writing PDFs
```

```text
[main] built jane_doe_resume.pdf (1 page, 42.8% fill)
```

`build` compiles every `[docs.<name>]` entry with `publish = true` (or a named
target such as `rsmk build ml`, `--all`, or standalone `content.{yaml,yml}` when
no manifest exists). `check` validates all `[docs]` entries, including drafts
(`publish = false`).

To publish, tag the résumé repository. The scaffolded release workflow builds
published targets into `.rsmk/dist` and attaches them to a GitHub Release:

```sh
git tag 1.0.0 && git push origin 1.0.0
```

## Commands

```text
rsmk build [TARGET]           Compile doc name, content path, or all publish=true docs
  -t, --template <TPL>        classic, or a .typ file relative to the project
  -o, --output <PDF>          Output path (single target only)
  --out-dir <DIR>             Output directory (overrides [build].out_dir)
  --all                       Build all [docs] regardless of publish
  --min-pages <N>             Minimum pages required (default 1)
  --max-pages <N>             Maximum pages allowed (default 1)
  --max-bullet-lines <N>      Maximum lines per bullet/row (default 1)
  --min-fill <PCT>            Minimum final-page fill percentage
  --strict-fonts <BOOL>       Fail when requested font_family is missing (true/false)
  --orphan-lines <POLICY>     Short tail wraps: ignore | warn | error
rsmk check [TARGET]           Validate schema and layout telemetry without PDFs

rsmk init [DEST]              Scaffold a résumé project (default: .)
  -n, --name <NAME>           Candidate name (default Jane Doe)
  -f, --force                 Overwrite existing files

rsmk eject                    Copy the classic template to templates/classic.typ
  -f, --force                 Overwrite an existing copy

rsmk update                   Install the latest release
  --check                     Only check whether a newer release exists
rsmk schema                   Print canonical JSON Schema
  --kind <KIND>               Schema kind: content | manifest (default content)
  -o, --output <FILE>         Write schema JSON to FILE

-q, --quiet                   Print only errors (any command)
```

## Development

The toolchain is pinned in `rust-toolchain.toml`. CI runs:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
prettier --check .            # Markdown, YAML, JSON
taplo fmt --check             # TOML
markdownlint-cli2 "**/*.md"
yamllint -s .
cargo test --all-targets
```

The non-Rust tools are pinned in `.github/workflows/ci.yml`.

## License

Licensed under the [MIT License](LICENSE).
