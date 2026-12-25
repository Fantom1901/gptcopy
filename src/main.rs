mod cli;
mod output;
mod walker;

use clap::{CommandFactory, Parser};
use std::fs;
use std::path::PathBuf;
use std::process::Command as ProcessCommand;

use cli::{Cli, Commands, print_completions, resolve_targets};
use walker::{
    IgnoreSet, build_ignore_set, collect_files, is_ignored, is_text_file, matches_extension,
    render_tree_and_collect,
};

fn main() {
    let cli = Cli::parse();

    if let Some(Commands::Completions { shell }) = cli.command {
        let mut cmd = Cli::command();
        print_completions(shell, &mut cmd);
        return;
    }

    run(&cli);
}

fn run(cli: &Cli) {
    let targets = resolve_targets(&cli.targets);
    let custom_ignores = build_ignore_set(&targets[0]);

    let mut output = String::with_capacity(1024 * 1024);
    output.push_str(if cli.xml {
        "<project_structure>\n"
    } else {
        "=== PROJECT STRUCTURE ===\n"
    });

    let mut files: Vec<PathBuf> = Vec::new();
    append_structure(&mut output, &targets, &mut files, cli, &custom_ignores);

    output.push_str(if cli.xml {
        "</project_structure>\n\n<source_code>\n"
    } else {
        "\n=== SOURCE CODE ===\n\n"
    });

    if cli.changed {
        collect_changed_files(cli, &custom_ignores, &mut files);
    }

    let included = format_files(&mut output, &files, cli);

    if cli.xml {
        output.push_str("</source_code>\n");
    }

    if !output::copy_to_clipboard(&output) {
        println!("{output}");
    }

    output::print_stats(included, output.len());
}

fn append_structure(
    output: &mut String,
    targets: &[PathBuf],
    files: &mut Vec<PathBuf>,
    cli: &Cli,
    custom_ignores: &IgnoreSet,
) {
    if cli.changed {
        append_git_status(output);
        return;
    }

    let root_target = &targets[0];
    output.push_str(&root_target.to_string_lossy());
    output.push('\n');

    if root_target.is_dir() {
        let mut prefix = String::new();
        render_tree_and_collect(
            root_target,
            &mut prefix,
            output,
            files,
            &cli.ext,
            custom_ignores,
        );
    } else if root_target.is_file()
        && !is_ignored(root_target, custom_ignores)
        && matches_extension(root_target, &cli.ext)
    {
        files.push(root_target.clone());
    }

    for target in &targets[1..] {
        if target.is_file() {
            if !is_ignored(target, custom_ignores) && matches_extension(target, &cli.ext) {
                files.push(target.clone());
            }
        } else if target.is_dir() {
            collect_files(target, files, &cli.ext, custom_ignores);
        }
    }
}

fn append_git_status(output: &mut String) {
    match ProcessCommand::new("git").args(["status", "-s"]).output() {
        Ok(out) if out.status.success() => {
            output.push_str(&String::from_utf8_lossy(&out.stdout));
        }
        _ => output.push_str("Git не инициализирован\n"),
    }
}

fn collect_changed_files(cli: &Cli, custom_ignores: &IgnoreSet, files: &mut Vec<PathBuf>) {
    let Ok(out) = ProcessCommand::new("git")
        .args(["ls-files", "-m", "-o", "--exclude-standard"])
        .output()
    else {
        return;
    };

    let stdout = String::from_utf8_lossy(&out.stdout);
    for line in stdout.lines() {
        let path = PathBuf::from(line);
        if !is_ignored(&path, custom_ignores)
            && path.is_file()
            && matches_extension(&path, &cli.ext)
            && is_text_file(&path)
        {
            files.push(path);
        }
    }
}

fn format_files(output: &mut String, files: &[PathBuf], cli: &Cli) -> usize {
    let mut included = 0;

    for file_path in files {
        eprintln!("\x1b[32m  ->\x1b[0m Обработка: {}", file_path.display());

        match fs::read_to_string(file_path) {
            Ok(content) => {
                included += 1;
                output::scan_for_secrets(file_path, &content);
                output::write_header(output, file_path, cli.xml);
                output::write_body(output, &content, cli.minify);
                output::write_footer(output, cli.xml);
            }
            Err(err) => {
                eprintln!(
                    "\x1b[1;33m[!]\x1b[0m Пропущен {}: {err}",
                    file_path.display()
                );
            }
        }
    }

    included
}
