use clap::{Parser, Subcommand, ValueEnum};
use clone_self::export::export_share;
use clone_self::judge::{call_judge, JudgeConfig};
use clone_self::mcp;
use clone_self::profile::validate_profile;
use clone_self::report::{judged_report, render_json, render_markdown, rules_only_report, Report};
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser, Debug)]
#[command(
    name = "clone-self",
    version,
    about = "Validate Clone-Self profiles and evaluate content against their rubric"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Validate a profile directory.
    Validate {
        /// Directory containing profile.yaml, self.md, persona.md, rubric.md, evidence.md, conflicts.md, corrections.md.
        #[arg(long)]
        profile: PathBuf,
    },
    /// Evaluate a Markdown/text content file against a profile.
    Eval {
        /// Content file to evaluate.
        content: PathBuf,
        /// Profile directory.
        #[arg(long)]
        profile: PathBuf,
        /// Evaluation mode: off = deterministic rules only; llm = optional semantic judge.
        #[arg(long, value_enum, default_value_t = JudgeMode::Off)]
        judge: JudgeMode,
        /// Report format.
        #[arg(long, value_enum, default_value_t = OutputFormat::Md)]
        format: OutputFormat,
        /// Write the report to this file instead of stdout.
        #[arg(long)]
        output: Option<PathBuf>,
    },
    /// Export a share-safe public bundle (metadata and rubric only).
    Export {
        /// Profile directory.
        #[arg(long)]
        profile: PathBuf,
        /// Required acknowledgement: export the share-safe public bundle.
        #[arg(long)]
        share: bool,
        /// New or empty output directory for README.md, profile.yaml, and rubric.md.
        #[arg(long)]
        output: PathBuf,
    },
    /// Run a local MCP (Model Context Protocol) server over stdio.
    Mcp {
        /// Profile directory to serve as the owner's evaluation lens.
        #[arg(long)]
        profile: PathBuf,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
enum JudgeMode {
    Off,
    Llm,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
enum OutputFormat {
    Md,
    Json,
}

fn format_errors(context: &str, path: &std::path::Path, errors: &[String]) -> String {
    format!(
        "{context} {}:\n  - {}",
        path.display(),
        errors.join("\n  - ")
    )
}

fn render_report(report: &Report, format: OutputFormat) -> Result<String, String> {
    match format {
        OutputFormat::Md => Ok(render_markdown(report)),
        OutputFormat::Json => render_json(report).map_err(|error| format!("cannot render JSON: {error}")),
    }
}

fn run() -> Result<(), String> {
    let cli = Cli::parse();
    match cli.command {
        Command::Validate { profile } => {
            let profile = validate_profile(&profile).map_err(|errors| {
                format_errors("invalid profile", &profile, &errors)
            })?;
            println!(
                "OK: {} ({}) v{} - {} criteria, {} sources, {} evidence",
                profile.meta.name,
                profile.meta.slug,
                profile.meta.version,
                profile.rubric.criteria.len(),
                profile.evidence_index.sources.len(),
                profile.evidence_index.evidence.len()
            );
            Ok(())
        }
        Command::Eval {
            content,
            profile,
            judge,
            format,
            output,
        } => {
            let profile = validate_profile(&profile).map_err(|errors| {
                format_errors("invalid profile", &profile, &errors)
            })?;
            let text = fs::read_to_string(&content)
                .map_err(|error| format!("cannot read content {}: {error}", content.display()))?;
            if text.trim().is_empty() {
                return Err(format!("content is empty: {}", content.display()));
            }
            let content_name = content.to_string_lossy().into_owned();
            let (report, warning) = match judge {
                JudgeMode::Off => (
                    rules_only_report(&profile, &content_name, &text, None),
                    None,
                ),
                JudgeMode::Llm => {
                    match JudgeConfig::from_env()
                        .and_then(|config| call_judge(&config, &profile, &text))
                    {
                        Ok(judge_result) => (
                            judged_report(&profile, &content_name, &text, judge_result),
                            None,
                        ),
                        Err(error) => (
                            rules_only_report(
                                &profile,
                                &content_name,
                                &text,
                                Some(error.clone()),
                            ),
                            Some(error),
                        ),
                    }
                }
            };
            if let Some(error) = warning {
                eprintln!(
                    "Warning: LLM judge unavailable; falling back to rule-only report: {error}"
                );
            }
            let rendered = render_report(&report, format)?;
            if let Some(path) = output {
                fs::write(&path, rendered.as_bytes())
                    .map_err(|error| format!("cannot write output {}: {error}", path.display()))?;
            } else {
                print!("{rendered}");
            }
            Ok(())
        }
        Command::Export {
            profile,
            share,
            output,
        } => {
            if !share {
                return Err(
                    "export requires --share (only share-safe bundles are supported)".to_string(),
                );
            }
            let profile = validate_profile(&profile).map_err(|errors| {
                format_errors("invalid profile", &profile, &errors)
            })?;
            let files = export_share(&profile, &output)
                .map_err(|errors| format_errors("export failed for", &output, &errors))?;
            for file in files {
                println!("{}", file.display());
            }
            Ok(())
        }
        Command::Mcp { profile } => {
            let profile = validate_profile(&profile).map_err(|errors| {
                format_errors("invalid profile", &profile, &errors)
            })?;
            mcp::serve_stdio(&profile)
                .map_err(|error| format!("MCP server error: {error}"))?;
            Ok(())
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("Error: {message}");
            ExitCode::from(1)
        }
    }
}
