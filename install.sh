#!/bin/bash
set -euo pipefail

# Цвета для красоты
RED='\033[0;31m'
GREEN='\033[0;32m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

REPO="Fantom1901/gptcopy"
BASE_DIR="$HOME/scripts/gptcopy"
INSTALL_DIR="$HOME/.local/bin"
SCRIPT_SRC="$BASE_DIR/bin/gptcopy"
SHELL_NAME=$(basename "${SHELL:-bash}")

# Определяем файл конфига
case "$SHELL_NAME" in
    fish) CONF_FILE="$HOME/.config/fish/config.fish" ;;
    zsh)  CONF_FILE="$HOME/.zshrc" ;;
    *)    CONF_FILE="$HOME/.bashrc" ;;
esac

# Генерация автодополнений для шелла
generate_completions() {
    if [ ! -x "$INSTALL_DIR/gptcopy" ]; then
        return
    fi

    echo -e "${BLUE}::${NC} Генерация автодополнений для $SHELL_NAME..."
    case "$SHELL_NAME" in
        fish)
            COMP_DIR="$HOME/.config/fish/completions"
            mkdir -p "$COMP_DIR"
            "$INSTALL_DIR/gptcopy" completions fish > "$COMP_DIR/gptcopy.fish"
            ;;
        zsh)
            COMP_DIR="$HOME/.zsh/completion"
            mkdir -p "$COMP_DIR"
            "$INSTALL_DIR/gptcopy" completions zsh > "$COMP_DIR/_gptcopy"
            ;;
        bash)
            COMP_DIR="$HOME/.local/share/bash-completion/completions"
            mkdir -p "$COMP_DIR"
            "$INSTALL_DIR/gptcopy" completions bash > "$COMP_DIR/gptcopy"
            ;;
    esac
}

uninstall() {
    echo -e "${BLUE}::${NC} Удаление gptcopy..."
    rm -f "$INSTALL_DIR/gptcopy"

    # Удаление автодополнений
    rm -f "$HOME/.config/fish/completions/gptcopy.fish"
    rm -f "$HOME/.zsh/completion/_gptcopy"
    rm -f "$HOME/.local/share/bash-completion/completions/gptcopy"

    # Удаляем из конфига только строки, относящиеся к $INSTALL_DIR
    if [ -f "$CONF_FILE" ]; then
        local tmp
        tmp=$(mktemp)
        grep -vF "$INSTALL_DIR" "$CONF_FILE" > "$tmp" || true
        mv "$tmp" "$CONF_FILE"
    fi

    echo -e "${GREEN}::${NC} Утилита удалена. Перезапустите терминал."
    exit 0
}

# Удаление обрабатывается до любых шагов установки
if [[ "${1:-}" == "--uninstall" ]]; then
    uninstall
fi

echo -e "${BLUE}::${NC} Установка gptcopy из GitHub Releases..."

# 1. Создаем структуру папок
mkdir -p "$INSTALL_DIR"
mkdir -p "$BASE_DIR/bin"

# 2. Если бинарника локально нет — получаем свежий релиз
if [ ! -f "$SCRIPT_SRC" ]; then
    echo -e "${BLUE}::${NC} Поиск последнего релиза..."

    RELEASE_URL=$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" \
        | grep -o '"browser_download_url": *"[^"]*"' \
        | head -n1 \
        | cut -d '"' -f 4) || true

    if [ -z "${RELEASE_URL:-}" ]; then
        echo -e "${RED}!!${NC} Ошибка: не удалось получить ссылку на последний релиз!"
        exit 1
    fi

    echo -e "${BLUE}::${NC} Загрузка с $RELEASE_URL..."
    if ! curl -fsSL "$RELEASE_URL" -o "$SCRIPT_SRC"; then
        echo -e "${RED}!!${NC} Ошибка: Не удалось скачать gptcopy!"
        exit 1
    fi
fi

# 3. Настраиваем исполняемый файл и симлинк
chmod +x "$SCRIPT_SRC"
ln -sf "$SCRIPT_SRC" "$INSTALL_DIR/gptcopy"

# 4. Добавляем в PATH
if [[ ":$PATH:" != *":$INSTALL_DIR:"* ]]; then
    echo -e "${BLUE}::${NC} Добавление в PATH ($SHELL_NAME)..."
    if [ "$SHELL_NAME" == "fish" ]; then
        echo "fish_add_path $INSTALL_DIR" >> "$CONF_FILE"
    else
        echo "export PATH=\"\$PATH:$INSTALL_DIR\"" >> "$CONF_FILE"
    fi
fi

# 5. Генерация автодополнений
generate_completions

echo -e "--------------------------------------------------"
echo -e "${GREEN}:: Установка завершена успешно!${NC}"
echo -e "${BLUE}::${NC} Локация: $SCRIPT_SRC"
echo -e "${BLUE}::${NC} Чтобы изменения вступили в силу, введите:"
echo -e "   ${GREEN}source $CONF_FILE${NC}"
echo -e "--------------------------------------------------"
