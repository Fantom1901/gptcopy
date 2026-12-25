use std::env;
use std::io::Write;
use std::path::Path;
use std::process::{Command as ProcessCommand, Stdio};

/// Пары «текст для вывода» и «строка в нижнем регистре для поиска».
const SECRET_PATTERNS: &[(&str, &str)] = &[
    ("BEGIN PRIVATE KEY", "begin private key"),
    ("BEGIN RSA PRIVATE KEY", "begin rsa private key"),
    ("api_key", "api_key"),
    ("apikey", "apikey"),
    ("secret_key", "secret_key"),
    ("aws_access_key_id", "aws_access_key_id"),
    ("ghp_", "ghp_"),
];

pub(crate) fn scan_for_secrets(path: &Path, content: &str) {
    let lower = content.to_ascii_lowercase();
    for &(display, needle) in SECRET_PATTERNS {
        if lower.contains(needle) {
            eprintln!(
                "\x1b[1;31m[ПРЕДУПРЕЖДЕНИЕ]\x1b[0m Файл \x1b[1m{}\x1b[0m может содержать секреты! (Найдено: '{}')",
                path.display(),
                display
            );
        }
    }
}

pub(crate) fn write_header(output: &mut String, file_path: &Path, xml: bool) {
    if xml {
        output.push_str("<file path=\"");
        output.push_str(&file_path.to_string_lossy());
        output.push_str("\">\n");
    } else {
        output.push_str("FILE: ");
        output.push_str(&file_path.to_string_lossy());
        output.push_str("\n```\n");
    }
}

pub(crate) fn write_body(output: &mut String, content: &str, minify: bool) {
    if minify {
        for line in content.lines() {
            if !line.trim().is_empty() {
                output.push_str(line);
                output.push('\n');
            }
        }
    } else {
        output.push_str(content);
        if !content.ends_with('\n') {
            output.push('\n');
        }
    }
}

pub(crate) fn write_footer(output: &mut String, xml: bool) {
    if xml {
        output.push_str("</file>\n\n");
    } else {
        output.push_str("```\n\n");
    }
}

fn command_exists(program: &str) -> bool {
    env::var_os("PATH")
        .is_some_and(|paths| env::split_paths(&paths).any(|dir| dir.join(program).is_file()))
}

fn get_clipboard_process() -> Option<ProcessCommand> {
    if (env::var("KITTY_PID").is_ok() || env::var("TERM").is_ok_and(|term| term == "xterm-kitty"))
        && command_exists("kitten")
    {
        let mut cmd = ProcessCommand::new("kitten");
        cmd.arg("clipboard");
        return Some(cmd);
    }

    if env::var("WAYLAND_DISPLAY").is_ok() && command_exists("wl-copy") {
        return Some(ProcessCommand::new("wl-copy"));
    }

    if env::var("DISPLAY").is_ok() && command_exists("xclip") {
        let mut cmd = ProcessCommand::new("xclip");
        cmd.args(["-selection", "clipboard"]);
        return Some(cmd);
    }

    None
}

/// Пытается скопировать `content` в системный буфер обмена.
///
/// Возвращает `true`, если копирование удалось. В противном случае печатает
/// причину в `stderr`, а вызывающая сторона выводит содержимое в `stdout`.
pub(crate) fn copy_to_clipboard(content: &str) -> bool {
    let Some(mut child_cmd) = get_clipboard_process() else {
        eprintln!("\x1b[1;33m[!]\x1b[0m Утилита для копирования не найдена. Вывод в консоль:\n");
        return false;
    };

    let Ok(mut child) = child_cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        eprintln!("\x1b[1;33m[!]\x1b[0m Не удалось запустить копирование. Вывод в консоль:\n");
        return false;
    };

    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(content.as_bytes());
        let _ = stdin.flush();
    }

    let _ = child.wait();
    true
}

#[allow(clippy::cast_precision_loss)] // объём контекста многократно меньше 2^52 байт
pub(crate) fn print_stats(files: usize, total_bytes: usize) {
    let total_kb = total_bytes as f64 / 1024.0;
    let estimated_tokens = total_bytes / 4;

    eprintln!(
        "\x1b[1;34m::\x1b[0m \x1b[32mГотово!\x1b[0m Обработано файлов: \x1b[1m{files}\x1b[0m | Размер: \x1b[1m{total_kb:.1} KB\x1b[0m | ~Tokens: \x1b[1;33m{estimated_tokens}\x1b[0m"
    );
}
