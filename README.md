<a href="https://github.com/younidev-org/sibilla-extractor"><img src="docs/assets/sibilla-extractor-banner.svg" alt="Sibilla Extractor" width="100%"></a>

<div align="center">

  <p align="center">
    <a href="https://www.kernel.org/"><img src="https://img.shields.io/badge/Linux-5.6%2B-FCC624?style=for-the-badge&amp;logo=linux&amp;logoColor=black" alt="Platform: Linux 5.6 or newer"></a>
    <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-1.88%2B-000000?style=for-the-badge&amp;logo=rust&amp;logoColor=white" alt="Rust: 1.88 or newer"></a>
    <a href="https://github.com/younidev-org/sibilla-extractor/releases"><img src="https://img.shields.io/badge/Release-View_Releases-2EA44F?style=for-the-badge" alt="View project releases"></a>
    <a href="LICENSE.txt"><img src="https://img.shields.io/badge/License-GPL--3.0--or--later-2EA44F?style=for-the-badge" alt="License: GPL-3.0-or-later"></a>
  </p>

  <p>Extract static file features offline for dataset building and model training.</p>

  <p align="center">
    <a href="#features">Features</a> •
    <a href="#quick-start">Quick Start</a> •
    <a href="#development">Development</a> •
    <a href="#guides">Guides</a>
  </p>
</div>

---

## Features

- Route files by content and extract features from DOC, DOCX, PDF, PPT, XLS, and XLSX samples.
- Read directories, JSONL requests, BFsort catalogs, and ZIP members.
- Publish SHA-256 keyed Parquet tables, observation masks, and an outcome ledger for Sibilla B.
- Export standalone PDF features to CSV or Parquet and inspect missing values and parser outcomes.

> [!CAUTION]
> Process untrusted samples in a dedicated VM or container. Keep the original files on the extraction host.

## Quick start

Build from the repository root on Linux with Rust 1.88 or newer.

```sh
cargo build --release --locked
export PATH="$PWD/target/release:$PATH"
sibilla-e --help
```

### Extract a corpus

Place files in `./samples` and choose a new output directory. Use `unknown` for unlabeled samples.

```sh
sibilla-e extract corpus --files ./samples --type unknown -j 4 -o ./base
```

Transfer the complete `base` directory to the [Sibilla Dataset Builder](https://github.com/younidev-org/sibilla-dataset-builder) host. Create a frozen split file with one JSON object per selected sample. Set `sample_id` to its SHA-256 and `split` to `train`, `validation`, or `test`. Run these commands on the builder host.

```sh
sibilla-b inspect ./base --json
sibilla-b dataset assemble --base ./base --assignments ./splits.jsonl -o ./dataset
```

### Extract a standalone PDF table

```sh
sibilla-e extract pdf -i ./sample.pdf --type unknown -o ./features.parquet
sibilla-e inspect ./features.parquet --json --columns
```

Keep `.features.parquet.config.json` alongside the table so Sibilla B can check the feature profile. Use labeled rows for supervised training.

## Development

Run these commands from the extractor repository root.

| Task | Command |
| --- | --- |
| Build the release binary | `cargo build --release --locked` |
| Run the full test suite | `cargo test --workspace --locked` |
| Check formatting | `cargo fmt --all --check` |
| Run Clippy | `cargo clippy --workspace --all-targets --locked -- -D warnings` |

## Guides

See the [corpus input guide](https://github.com/younidev-org/sibilla-dataset-builder/blob/main/docs/MIXED_FORMATS.md) for archive layouts and labels. The [feature schema](https://github.com/younidev-org/sibilla-dataset-builder/blob/main/docs/FEATURE_SCHEMA.md) describes the tables and masks.

See the [corpus input guide](https://github.com/younidev-org/sibilla-dataset-builder/blob/main/docs/MIXED_FORMATS.md) for archive layouts and labels. The [feature schema](https://github.com/younidev-org/sibilla-dataset-builder/blob/main/docs/FEATURE_SCHEMA.md) describes the tables and masks.

| Task | Guide |
| --- | --- |
| List formats and inspect feature definitions | `sibilla-e schema` and `sibilla-e schema --format pdf` |
| Configure PDF measurements and limits | [PDF configuration template](examples/config/extract-pdf.toml) |
| Explore catalog inputs and worker settings | `sibilla-e extract corpus --help` |
| Prepare split assignments for Sibilla B | [Dataset protocol](https://github.com/younidev-org/sibilla-dataset-builder/blob/main/docs/DATASET_PROTOCOL.md) |
