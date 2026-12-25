use clap::{Command, Parser, Subcommand, ValueHint};
use clap_complete::{Shell, generate};
use std::path::{Path, PathBuf};
use std::{env, io};

#[derive(Parser)]
#[command(
    name = "gptcopy",
    version,
    about = "Подготовка контекста проекта для LLM",
    long_about = None
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,

    #[arg(value_hint = ValueHint::AnyPath)]
    pub targets: Vec<PathBuf>,

    #[arg(short, long)]
    pub changed: bool,

    #[arg(short, long)]
    pub minify: bool,

    #[arg(short = 'x', long)]
    pub xml: bool,

    #[arg(short, long, value_delimiter = ',')]
    pub ext: Vec<String>,
}

#[derive(Subcommand)]
pub enum Commands {
    Completions {
        #[arg(value_enum)]
        shell: Shell,
    },
}

pub fn print_completions<G: clap_complete::Generator>(generator: G, cmd: &mut Command) {
    let name = cmd.get_name().to_string();
    generate(generator, cmd, name, &mut io::stdout());
}

/// Разворачивает список целей, подставляя `.` по умолчанию и раскрывая `~`.
pub fn resolve_targets(targets: &[PathBuf]) -> Vec<PathBuf> {
    if targets.is_empty() {
        vec![PathBuf::from(".")]
    } else {
        targets.iter().map(|path| expand_tilde(path)).collect()
    }
}

fn expand_tilde(path: &Path) -> PathBuf {
    let Some(path_str) = path.to_str() else {
        return path.to_owned();
    };
    let Ok(home) = env::var("HOME") else {
        return path.to_owned();
    };

    if path_str == "~" {
        return PathBuf::from(home);
    }

    match path_str.strip_prefix("~/") {
        Some(rest) => PathBuf::from(home).join(rest),
        None => path.to_owned(),
    }
}
