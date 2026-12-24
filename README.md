# gptcopy

<p align="center">
  <a href="https://github.com/Fantom1901/gptcopy/releases"><img src="https://img.shields.io/github/v/release/Fantom1901/gptcopy?style=flat-square&color=blue" alt="Latest Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/Fantom1901/gptcopy?style=flat-square&color=green" alt="License"></a>
  <img src="https://img.shields.io/badge/Language-Rust-orange?style=flat-square&logo=rust" alt="Rust">
  <img src="https://img.shields.io/badge/OS-Linux-yellow?style=flat-square&logo=linux&logoColor=black" alt="Linux">
  <img src="https://img.shields.io/badge/Clipboard-kitten%20%7C%20wl--copy%20%7C%20xclip-informational?style=flat-square" alt="Clipboard">
</p>

Консольная утилита на Rust для сборки дерева проекта и содержимого текстовых файлов в единый контекст для LLM с копированием в буфер обмена.

## Возможности

- Рекурсивный сбор структуры и файлов (один или несколько путей).
- Фильтрация: встроенный ignore-list, упрощённый учёт корневого `.gitignore`, фильтр расширений (`--ext` без точки, регистронезависимо), пропуск бинарных файлов (по нулевому байту в первых 512 байтах).
- Режимы: `--changed` (`git status -s` + `git ls-files -m -o --exclude-standard`), `--minify` (удаление пустых строк), `--xml` (`<project_structure>`, `<source_code>`).
- Базовая проверка на потенциальные секреты (`BEGIN PRIVATE KEY`, `api_key`, `aws_access_key_id`, `ghp_` и др.) с предупреждением без блокировки.
- Буфер обмена: `kitten clipboard` (при `TERM=xterm-kitty`), `wl-copy`, `xclip -selection clipboard`; при отсутствии бэкенда — вывод в stdout.
- Статистика после запуска: число файлов, размер и оценка токенов (`bytes / 4`).
- Генерация shell completions через `clap_complete`.

## Установка

```bash
curl -sSL https://raw.githubusercontent.com/Fantom1901/gptcopy/main/install.sh | bash
```

Ставит бинарник в `$HOME/scripts/gptcopy`, симлинк в `~/.local/bin/gptcopy` и прописывает `PATH` для Bash, Zsh или Fish.

Удаление:

```bash
curl -sSL https://raw.githubusercontent.com/Fantom1901/gptcopy/main/install.sh | bash -s -- --uninstall
```

## Использование

```text
gptcopy [OPTIONS] [TARGETS]...
gptcopy <COMMAND>
```

| Флаг / Команда | Описание |
|---|---|
| `-c`, `--changed` | Только изменённые и untracked-файлы Git |
| `-m`, `--minify` | Удалить пустые строки |
| `-x`, `--xml` | Вывод в XML |
| `-e`, `--ext <EXT>` | Фильтр расширений через запятую (без точки) |
| `completions <SHELL>` | Скрипт автодополнения (`bash`, `zsh`, `fish` и др.) |
| `-h`, `--help` / `-V`, `--version` | Справка / версия |

Примеры:

```bash
gptcopy .                        # весь проект (по умолчанию)
gptcopy src/ tests/ Cargo.toml   # конкретные цели
gptcopy -c -m -e rs,toml         # изменения + минификация + фильтр
gptcopy src/ -x                  # XML-контекст
gptcopy completions fish > ~/.config/fish/completions/gptcopy.fish
```

## Безопасность

Чтение и сканирование выполняются локально; предупреждение о секретах не блокирует копирование. Перед отправкой в LLM проверяйте результат (особенно `.env`, ключи, токены и конфиги).

<div align="center">

## Лицензия

[GPLv3](LICENSE).

</div>
