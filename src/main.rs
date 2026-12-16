use anyhow::{Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use parallax::{report, scenario::Scenario, source::local};
use std::{path::PathBuf, process::ExitCode};

#[derive(Parser)]
#[command(
    name = "parallax",
    version,
    about = "Find Soroban footprint conflicts that block parallel execution"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Table,
    Json,
}

#[derive(Subcommand)]
enum Command {
    /// Run scenarios against a compiled contract in-process and report conflicts.
    Local {
        /// Path to the compiled contract (.wasm).
        #[arg(long)]
        wasm: PathBuf,
        /// Scenario YAML file.
        #[arg(long)]
        scenarios: PathBuf,
        /// Number of distinct synthetic users per call (at least 2).
        #[arg(long, default_value_t = 8)]
        users: usize,
        #[arg(long, value_enum, default_value_t = Format::Table)]
        format: Format,
        /// Skip the warm-up round that creates per-user state before measuring.
        #[arg(long)]
        no_warmup: bool,
        /// Exit with status 3 when the overall parallelism score is below this value.
        #[arg(long, value_parser = parse_score)]
        fail_under: Option<f64>,
    },
}

fn parse_score(s: &str) -> Result<f64, String> {
    match s.parse::<f64>() {
        Ok(v) if (0.0..=1.0).contains(&v) => Ok(v),
        _ => Err("expected a number from 0.0 to 1.0".into()),
    }
}

fn run() -> Result<ExitCode> {
    match Cli::parse().command {
        Command::Local {
            wasm,
            scenarios,
            users,
            format,
            no_warmup,
            fail_under,
        } => {
            let bytes =
                std::fs::read(&wasm).with_context(|| format!("reading {}", wasm.display()))?;
            let text = std::fs::read_to_string(&scenarios)
                .with_context(|| format!("reading {}", scenarios.display()))?;
            let scenario = Scenario::from_yaml(&text)?;
            let txs = local::record(&bytes, &scenario, users, !no_warmup)?;
            let rep = report::build("local", users, &txs);
            match format {
                Format::Table => print!("{}", report::to_table(&rep)),
                Format::Json => println!("{}", report::to_json(&rep)),
            }
            if let Some(min) = fail_under {
                if rep.parallelism_score < min {
                    eprintln!(
                        "parallelism score {:.2} is below {min:.2}",
                        rep.parallelism_score
                    );
                    return Ok(ExitCode::from(3));
                }
            }
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::FAILURE
        }
    }
}
