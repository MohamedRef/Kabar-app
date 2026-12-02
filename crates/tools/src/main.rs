//! `kabar-tools`: the build-time content pipeline (`docs/SPEC.md` §18).
//!
//! Every command is idempotent and resumable: outputs are derived from inputs
//! in `data/raw/` (downloaded by `scripts/fetch-sources.sh`) and `content/`,
//! and generation work is split into numbered batches that can be done in any
//! order, across sessions.

use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};

mod bakeoff;
mod bridge;
mod changes;
mod content;
mod coverage;
mod demand;
mod dialect;
mod explains;
mod freq;
mod gloss;
mod golden;
mod hashscan;
mod ids;
mod kaikki;
mod levels;
mod lint;
mod packs;
mod paths;
mod pron;
mod readme;
mod schemas;
#[cfg(test)]
mod testkit;
mod text;
mod update;
mod wiki;

#[derive(Parser)]
#[command(name = "kabar-tools", about = "Kabar content pipeline")]
struct Cli {
    /// Repository root (defaults to the workspace this binary was built from).
    #[arg(long, global = true)]
    root: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Frequency lists.
    #[command(subcommand)]
    Freq(freq::Cmd),
    /// Import kaikki.org Wiktionary JSONL into normalized dictionary entries.
    Kaikki(kaikki::Args),
    /// Prebuilt glosses for the most frequent words.
    #[command(subcommand)]
    Gloss(gloss::Cmd),
    /// The Arabic Bridge dataset.
    #[command(subcommand)]
    Bridge(bridge::Cmd),
    /// The Javanese speech-level table.
    #[command(subcommand)]
    Levels(levels::Cmd),
    /// Arabic-script pronunciation data (content/pron).
    #[command(subcommand)]
    Pron(pron::Cmd),
    /// Golden sets for the runtime AI tasks.
    #[command(subcommand)]
    Golden(golden::Cmd),
    /// The engine bake-off: run the golden sets, blind-judge, report routes.
    #[command(subcommand)]
    Bakeoff(bakeoff::Cmd),
    /// Offline packs per unit: manifests, Azure audio within the free quota, release tars.
    #[command(subcommand)]
    Packs(packs::Cmd),
    /// Content ids learner records point at: list them, or check none was removed or repurposed.
    #[command(subcommand)]
    Ids(ids::Cmd),
    /// App update feeds: the signing key, `update.json` and its signature.
    #[command(subcommand)]
    Update(update::Cmd),
    /// Unknown-word share of Sinetron, Radio and lesson dialogues against the curriculum.
    Coverage(coverage::Args),
    /// What an Indonesian lesson asks per level: text lengths, Arabic-only options (#633).
    Demand(demand::Args),
    /// Share of closed exercises with an `explain`, per level (#140).
    Explains(explains::Args),
    /// Level progression: answer position, words used before taught, text length per level.
    Lint(lint::Args),
    /// Surabaya and Semarang forms left in the Javanese track (Jogja + Madiun only).
    Dialect(dialect::Args),
    /// Regenerate `schemas/*.schema.json` from the Rust content types.
    Schemas {
        /// Fail instead of writing when a schema is out of date.
        #[arg(long)]
        check: bool,
    },
    /// Refresh the generated numbers in `README.md` from the content.
    Readme {
        /// Fail instead of writing when the README is out of date.
        #[arg(long)]
        check: bool,
    },
    /// Validate all content (schemas, glosses, bridge). Run before committing content.
    Validate,
    /// Authoring: start a lesson from the template, compare content with a
    /// version, and run every check a content change must pass (docs/AUTHORING.md).
    #[command(subcommand)]
    Content(content::Cmd),
}

fn main() -> Result<()> {
    dispatch(Cli::parse())
}

/// Runs one parsed command line.
fn dispatch(cli: Cli) -> Result<()> {
    let root = paths::Root::new(cli.root);
    match cli.command {
        Command::Freq(cmd) => freq::run(&root, cmd),
        Command::Kaikki(args) => kaikki::run(&root, args),
        Command::Gloss(cmd) => gloss::run(&root, cmd),
        Command::Bridge(cmd) => bridge::run(&root, cmd),
        Command::Levels(cmd) => levels::run(&root, cmd),
        Command::Pron(cmd) => pron::run(&root, cmd),
        Command::Golden(cmd) => golden::run(&root, cmd),
        Command::Bakeoff(cmd) => bakeoff::run(&root, cmd),
        Command::Packs(cmd) => packs::run(&root, cmd),
        Command::Update(cmd) => update::run(&root, cmd),
        Command::Ids(cmd) => ids::run(&root, cmd),
        Command::Coverage(args) => coverage::run(&root, args),
        Command::Demand(args) => demand::run(&root, args),
        Command::Explains(args) => explains::run(&root, args),
        Command::Dialect(args) => dialect::run(&root, args),
        Command::Lint(args) => lint::run(&root, args),
        Command::Schemas { check } => schemas::run(&root, check),
        Command::Readme { check } => readme::run(&root, check),
        Command::Validate => validate(&root),
        Command::Content(cmd) => content::run(&root, cmd),
    }
}

/// `kabar-tools validate`: every content check that needs only the repo.
pub(crate) fn validate(root: &paths::Root) -> Result<()> {
    schemas::run(root, true)?;
    gloss::run(root, gloss::Cmd::Validate { batch: None, lang: None })?;
    bridge::run(root, bridge::Cmd::Validate)?;
    let mut issues = gloss::crosscheck_bridge(root, kabar_protocol::content::Lang::Id)?;
    issues.extend(gloss::crosscheck_bridge(root, kabar_protocol::content::Lang::Jv)?);
    for i in &issues {
        println!("gloss↔bridge: {i}");
    }
    anyhow::ensure!(issues.is_empty(), "{} gloss↔bridge issue(s)", issues.len());
    let issues = bridge::check_lessons(root)?;
    for i in &issues {
        println!("lesson↔bridge: {i}");
    }
    anyhow::ensure!(issues.is_empty(), "{} lesson↔bridge issue(s)", issues.len());
    let issues = hashscan::check(root)?;
    for i in &issues {
        println!("yaml: {i}");
    }
    anyhow::ensure!(issues.is_empty(), "{} YAML value(s) cut by a \" #\" comment", issues.len());
    levels::run(root, levels::Cmd::Validate)?;
    golden::run(root, golden::Cmd::Validate)?;
    packs::run(root, packs::Cmd::Build { check: true })?;
    println!("all content ok");
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::testkit::Sandbox;

    #[test]
    fn validate_stops_at_the_first_failing_check() {
        let s = Sandbox::with(&["schemas", "content/bridge/id.jsonl", "content/bridge/sound-rules.json"]);
        s.write("content/glosses/id/plan.tsv", "");
        s.write("content/glosses/jv/plan.tsv", "");
        s.write(
            "content/lessons/id/bipa1.u01.l01.yaml",
            "id: bipa1.u01.l01\nnew_words:\n  - {word: zzz, arabic: زززز}\n",
        );
        let err = s.cli(&["validate"]).unwrap_err();
        assert_eq!(err.to_string(), "1 lesson↔bridge issue(s)");
        s.write("content/lessons/id/bipa1.u01.l01.yaml", "id: bipa1.u01.l01\ntitle: Halo #1 tip\n");
        let err = s.cli(&["validate"]).unwrap_err();
        assert_eq!(err.to_string(), "1 YAML value(s) cut by a \" #\" comment");
        s.write("content/lessons/id/bipa1.u01.l01.yaml", "id: bipa1.u01.l01\n");
        let err = s.cli(&["validate"]).unwrap_err();
        assert!(format!("{err:#}").contains("speech-levels.jsonl"), "the next check runs: {err:#}");
    }

    #[test]
    fn the_command_line_is_well_formed() {
        use clap::CommandFactory as _;
        crate::Cli::command().debug_assert();
        assert!(Sandbox::empty().cli(&["no-such-command"]).is_err());
    }
}
