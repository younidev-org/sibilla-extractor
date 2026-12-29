// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) 2026 younidev-org.

mod benchmark;
mod config;
mod discovery;
mod extract;
mod inspect;
mod interrupt;
mod mixed;
mod ui;
use anyhow::{Context, Result};
use clap::{Args, ColorChoice, CommandFactory, FromArgMatches, Parser, Subcommand, ValueEnum};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
#[derive(Parser)]
#[command(
    name = "sibilla-e",
    version,
    about = "Extract static file features offline",
    arg_required_else_help = true,
    after_help = "Corpus options\n  --files PATH         One file or a directory\n  -i, --requests PATH  JSONL request manifest\n  -o, --output PATH    New output directory\n  -j, --workers N      Parallel extraction workers\n\nExamples:\n  sibilla-e extract corpus --files samples --type benign -o base\n  sibilla-e schema --format elf"
)]
struct Cli {
    /// Color output: enabled by default; auto detects terminals
    #[arg(long, global = true, value_enum, default_value = "always")]
    color: ColorChoice,
    /// Disable ANSI colors in help, errors and progress output
    #[arg(long, global = true, conflicts_with = "color")]
    no_color: bool,
    /// Hide progress and status messages
    #[arg(short = 'q', long, global = true)]
    quiet: bool,
    /// Show progress even when the config enables quiet mode
    #[arg(long, global = true, conflicts_with = "quiet")]
    no_quiet: bool,
    #[command(subcommand)]
    command: Command,
}
// Parsed once; owned variants keep the Clap interface simpler than boxed argument plumbing.
#[derive(Subcommand)]
#[allow(clippy::large_enum_variant)]
enum Command {
    /// Inspect a PDF extraction table
    Inspect {
        /// PDF extraction table
        input: PathBuf,
        /// Print a machine-readable summary
        #[arg(long)]
        json: bool,
        /// Show the columns and their identifiers
        #[arg(long)]
        columns: bool,
    },
    #[command(hide = true)]
    Worker,
    #[command(hide = true)]
    MixedWorker,
    /// List the format registry or print the typed schema of a feature view
    Schema(mixed::SchemaArgs),
    /// Generate or validate TOML for standalone table commands
    Config {
        #[command(subcommand)]
        command: config::ConfigCommand,
    },
    /// Extract static features from a file, directory, manifest, or catalog
    #[command(subcommand_negates_reqs = true, args_conflicts_with_subcommands = true)]
    Extract {
        #[command(flatten)]
        args: Extract,
        #[command(subcommand)]
        format: Option<Format>,
    },
    /// Measure real extraction throughput at different worker counts
    Benchmark {
        #[command(subcommand)]
        format: BenchmarkFormat,
    },
}
#[derive(Subcommand)]
enum Format {
    /// Extract static features into a hash-keyed corpus package
    #[command(visible_alias = "mixed")]
    Corpus(mixed::ExtractArgs),
    /// Extract PDF byte, structural and active-content indicators
    #[command(
        after_help = "Output format:\n  Use an output ending in .parquet or .csv.\n  For a filename without an extension, pass --format parquet or --format csv.\n  Input files are read-only. Output paths must be new.\n\nExamples:\n  sibilla-e extract pdf -i sample.pdf --type unknown -o features.parquet\n  sibilla-e extract pdf -i benign_pdf_candidates --type benign -o benign_pdf_output.parquet\n  sibilla-e extract pdf -i samples --type unknown -o features.csv -j 4\n  sibilla-e extract pdf -i samples --type unknown -o features.parquet --resume"
    )]
    Pdf(Extract),
}
#[derive(Subcommand)]
enum BenchmarkFormat {
    /// Benchmark the complete PDF extraction pipeline
    Pdf(Benchmark),
}
#[derive(Debug, Clone, Copy, ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Label {
    Benign,
    Malicious,
    Unknown,
}
impl Label {
    /// Convert a caller-supplied class to the persisted label.
    fn value(self) -> Option<u8> {
        match self {
            Self::Benign => Some(0),
            Self::Malicious => Some(1),
            Self::Unknown => None,
        }
    }
}

#[derive(Args, Serialize, Deserialize)]
#[group(skip)]
struct Extract {
    /// Read extraction settings from a versioned TOML config
    #[arg(long)]
    config: Option<PathBuf>,
    /// Disable JPEG decoding explicitly, overriding config
    #[arg(long, conflicts_with = "decode_images")]
    no_decode_images: bool,
    /// Enable recursive scanning explicitly, overriding config
    #[arg(long, conflicts_with = "no_recursive")]
    recursive: bool,
    /// Skip symlinks explicitly, overriding config
    #[arg(long, conflicts_with = "follow_symlinks")]
    no_follow_symlinks: bool,
    #[arg(skip)]
    selection: sibilla_e_schema::profile::FeatureSelection,
    #[arg(skip)]
    snapshot: Option<serde_json::Value>,
    /// Attempt bounded JPEG image decoding in decoded mode
    #[arg(long)]
    decode_images: bool,
    /// Collect structure only, or also attempt bounded stream decoding
    #[arg(long, default_value = "decoded", value_parser = ["structural", "decoded"])]
    stream_mode: String,
    /// Input file or directory (recursive by default)
    #[arg(short = 'i', long, required_unless_present_any = ["schema_version", "config"])]
    input: Option<PathBuf>,
    /// Required explicit label; use unknown for unlabeled extraction
    #[arg(long = "type", value_enum, required_unless_present_any = ["schema_version", "config"])]
    label: Option<Label>,
    /// New .csv or .parquet file (or set --format); existing paths are refused
    #[arg(short = 'o', long, required_unless_present_any = ["schema_version", "config"])]
    output: Option<PathBuf>,
    /// Process at most N files, selected in sorted path order (N must be positive)
    #[arg(long)]
    limit: Option<std::num::NonZeroUsize>,
    /// Parallel parser processes (1–256)
    #[arg(short='j',long, default_value_t = default_workers())]
    workers: usize,
    /// Maximum input file size in MiB
    #[arg(long, default_value_t = 64)]
    max_size_mb: u64,
    /// Wall-clock timeout per file in seconds
    #[arg(long, default_value_t = 30)]
    timeout_seconds: u64,
    /// Decoded stream measurement budget in MiB
    #[arg(long, default_value_t = 128)]
    max_decompressed_mb: u64,
    /// Reuse committed checkpoints after validating configuration and source hashes
    #[arg(long)]
    resume: bool,
    /// Start a new run even when the config requests resume
    #[arg(long, conflicts_with = "resume")]
    no_resume: bool,
    /// Write partial/failed/rejected records to an independent JSONL sidecar
    #[arg(long)]
    failures: Option<PathBuf>,
    /// Scan only the immediate directory
    #[arg(long)]
    no_recursive: bool,
    /// Resolve symlinks explicitly; targets may lie outside the input tree
    #[arg(long)]
    follow_symlinks: bool,
    /// Source name stored as provenance, never as a predictive feature
    #[arg(long)]
    source: Option<String>,
    /// Collection identifier stored as provenance
    #[arg(long)]
    collection_id: Option<String>,
    /// Print schema version without extracting files
    #[arg(long)]
    schema_version: bool,
    /// Choose csv or parquet explicitly; required if output has no recognized extension
    #[arg(long,value_parser=["csv","parquet"])]
    format: Option<String>,
}
#[derive(Args)]
struct Benchmark {
    /// Corpus file or directory
    #[arg(short = 'i', long)]
    input: PathBuf,
    /// Comma-separated worker counts to compare
    #[arg(short = 'j', long, default_value = "1,4,8,12")]
    workers: String,
}
/// Choose a CPU-aware worker count capped at 32 parser processes.
fn default_workers() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .min(32)
}
/// Parse CLI options, initialize presentation and report command failures with an exit code.
fn main() -> std::process::ExitCode {
    let args: Vec<_> = std::env::args_os().collect();
    let color = ui::color_choice(&args);
    let styles = clap::builder::Styles::styled()
        .header(clap::builder::styling::AnsiColor::Cyan.on_default().bold())
        .usage(clap::builder::styling::AnsiColor::Cyan.on_default().bold())
        .literal(clap::builder::styling::AnsiColor::Green.on_default().bold());
    let matches = Cli::command()
        .color(color)
        .styles(styles)
        .get_matches_from(args);
    let mut cli = Cli::from_arg_matches(&matches).unwrap_or_else(|error| error.exit());
    if let Err(error) = config::presentation(&mut cli, &matches) {
        eprintln!("error: {error:#}");
        return std::process::ExitCode::FAILURE;
    }
    let color = if cli.no_color {
        ColorChoice::Never
    } else if cli.color == ColorChoice::Always {
        color
    } else {
        cli.color
    };
    let ui = ui::Ui::new(color, cli.quiet);
    match run(cli, &ui, &matches) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!(
                "{} {error:#}",
                console::style("error:").red().bold().for_stderr()
            );
            if error.is::<interrupt::Interrupted>() {
                std::process::ExitCode::from(130)
            } else {
                std::process::ExitCode::FAILURE
            }
        }
    }
}
/// Dispatch the selected CLI command without contaminating machine-readable stdout.
fn run(cli: Cli, ui: &ui::Ui, matches: &clap::ArgMatches) -> Result<()> {
    match cli.command {
        Command::Inspect {
            input,
            json,
            columns,
        } => inspect::run(&input, json, columns)?,
        Command::Worker => sibilla_e_core::worker_loop(sibilla_e_pdf::PdfExtractor)?,
        Command::MixedWorker => mixed::worker()?,
        Command::Schema(args) => mixed::schema(args)?,
        Command::Config { command } => config::command(command)?,
        Command::Extract { args, format } => {
            let extract_matches = matches
                .subcommand_matches("extract")
                .context("extract arguments")?;
            let (args, argument_matches) = match format {
                Some(Format::Pdf(args)) => (
                    args,
                    extract_matches
                        .subcommand_matches("pdf")
                        .context("PDF arguments")?,
                ),
                Some(Format::Corpus(args)) => return mixed::run(args, ui),
                None => (args, extract_matches),
            };
            if args.schema_version {
                println!("{}", sibilla_e_schema::SCHEMA_VERSION);
            } else {
                extract::run(config::resolve_extract(args, argument_matches)?, ui)?;
            }
        }
        Command::Benchmark {
            format: BenchmarkFormat::Pdf(args),
        } => benchmark::run(args, ui)?,
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    /// Check required arguments and schema-version-only invocation.
    #[test]
    fn cli_contract() {
        assert!(Cli::try_parse_from(["sibilla-e", "extract", "pdf", "--schema-version"]).is_ok());
        assert!(Cli::try_parse_from(["sibilla-e", "extract", "pdf"]).is_err());
        assert!(
            Cli::try_parse_from([
                "sibilla-e",
                "extract",
                "pdf",
                "-i",
                "samples",
                "-o",
                "out.csv"
            ])
            .is_err()
        );
        for label in ["benign", "malicious", "unknown"] {
            assert!(
                Cli::try_parse_from([
                    "sibilla-e",
                    "extract",
                    "pdf",
                    "-i",
                    "samples",
                    "-o",
                    "out.csv",
                    "--type",
                    label
                ])
                .is_ok()
            );
        }
        assert!(
            Cli::try_parse_from([
                "sibilla-e",
                "extract",
                "pdf",
                "--input",
                "samples",
                "--type",
                "malicious",
                "--output",
                "features.parquet"
            ])
            .is_ok()
        );
    }
}
