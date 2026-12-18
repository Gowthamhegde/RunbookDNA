use clap::{Parser, Subcommand};
use runbookdna::{Plan, Suite, orders::Orders};
use std::{fs, path::PathBuf, process::ExitCode};
mod report;
mod web;

#[derive(Parser)]
#[command(
    version,
    about = "Mutation testing for SQLite order recovery",
    args_conflicts_with_subcommands = true,
    subcommand_precedence_over_arg = true
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
    #[command(flatten)]
    options: Options,
}
#[derive(clap::Args)]
struct Options {
    /// YAML or JSON action list. Defaults to the built-in recovery example.
    plan: Option<PathBuf>,
    /// Require every mutation to recover.
    #[arg(long)]
    strict: bool,
    /// Destination for report.html and report.json
    #[arg(long, default_value = ".")]
    out: PathBuf,
}
#[derive(Subcommand)]
enum Command {
    Serve,
    /// Check syntax and action names without running the lab.
    Validate {
        plan: PathBuf,
    },
    /// Preview all trial sequences.
    Mutate {
        plan: PathBuf,
    },
    /// Run the baseline and mutations.
    Test(Options),
}
fn read(file: Option<PathBuf>) -> Result<Plan, Box<dyn std::error::Error>> {
    let input = match file {
        Some(f) => fs::read_to_string(f)?,
        None => include_str!("../recovery.json").into(),
    };
    Ok(Plan::parse(&input)?)
}
fn run() -> Result<ExitCode, Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let opts = match cli.command {
        Some(Command::Serve) => {
            web::serve()?;
            return Ok(ExitCode::SUCCESS);
        }
        Some(Command::Validate { plan }) => {
            println!("Valid plan / {} steps", read(Some(plan))?.steps().len());
            return Ok(ExitCode::SUCCESS);
        }
        Some(Command::Mutate { plan }) => {
            for case in read(Some(plan))?.cases() {
                println!("{}  {}", case.name, serde_json::to_string(&case.steps)?)
            }
            return Ok(ExitCode::SUCCESS);
        }
        Some(Command::Test(opts)) => opts,
        None => cli.options,
    };
    let suite = Suite::run(&read(opts.plan)?, &Orders)?;
    for row in suite.trials() {
        println!("{:?}  {}", row.outcome.status, row.case.name)
    }
    println!("{}", report::summary(&suite));
    fs::create_dir_all(&opts.out)?;
    fs::write(
        opts.out.join("report.json"),
        serde_json::to_vec_pretty(suite.trials())?,
    )?;
    fs::write(opts.out.join("report.html"), report::html(&suite))?;
    Ok(if suite.passes(opts.strict) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
fn main() -> ExitCode {
    run().unwrap_or_else(|e| {
        eprintln!("runbookdna: {e}");
        ExitCode::from(2)
    })
}
