<img src="./monnid-banner.svg" width="100%" alt="Monnid IDE — Desktop IDE built with Rust">

<p align="center">
  <img src="./assets/badges/rust.svg" alt="Rust 2024">
  <img src="./assets/badges/iced.svg" alt="Iced 0.14">
  <img src="./assets/badges/lsp.svg" alt="LSP rust-analyzer">
  <img src="./assets/badges/wayland.svg" alt="Wayland · X11">
</p>

<p align="center">
  <a href="https://github.com/lomcly/Monnid-IDE/releases/latest">Linux x86_64 ↓</a> · <a href="#build">Сборка</a> · <a href="#chat">ИИ-чат</a> · <a href="#keys">Клавиши</a> · <a href="./README.md">English</a>
</p>

**Monnid IDE** — настольный редактор для Linux на Rust и Iced. Открой проект Cargo, дополни имя поля из несохранённого модуля, перейди к ошибке типа и запусти проект во встроенном терминале. Редактор работает без подключения к ИИ.

<img src="./assets/previews/completion.png" width="100%" alt="Monnid IDE · Rust completion">

### В редакторе

- Языковые серверы Rust, Python, TypeScript и JavaScript запускаются по необходимости. Синтаксические цвета Syntect работают и без семантических данных.
- Панель «Проблемы» показывает диагностику текущего файла. Наведи указатель на подчёркивание или нажми F8 для перехода к ошибке.
- Доступны поиск по проекту, замена и отмена до 256 правок в файле. При сохранении редактор проверяет изменения на диске.
- Темы Graphite и Paper, масштаб 85–140% и отдельный размер кода. Шрифты Inter и Cascadia Mono встроены.
- Терминал поддерживает команды Cargo и просмотр изменений Git. Сохрани файлы перед запуском Cargo.

<p align="center">
  <a href="./assets/previews/diagnostics.png"><img src="./assets/previews/diagnostics.png" width="49%" alt="Rust · E0308"></a>
  <a href="./assets/previews/chat.png"><img src="./assets/previews/chat.png" width="49%" alt="AI Chat"></a>
</p>

<a id="build"></a>

## Запуск в Linux

Скачай архив и контрольную сумму из [Releases](https://github.com/lomcly/Monnid-IDE/releases/latest). Для сборки x86_64 нужны glibc 2.35+ и рабочая среда Wayland или X11.

```bash
sha256sum -c Monnid-0.1.4-linux-x86_64.tar.gz.sha256
tar -xzf Monnid-0.1.4-linux-x86_64.tar.gz
cd Monnid-0.1.4
./monnid studio-demo src/main.rs
```

### Сборка из исходников

Используй стабильный Rust с поддержкой редакции 2024 и библиотеки разработки для своего дистрибутива.

```bash
# Fedora / RHEL
sudo dnf install git gcc gcc-c++ make cmake libxkbcommon-devel wayland-devel fontconfig-devel

# Ubuntu / Debian
sudo apt install -y git build-essential cmake libxkbcommon-dev libwayland-dev libfontconfig1-dev

# Arch Linux
sudo pacman -S --needed git base-devel cmake libxkbcommon wayland fontconfig

git clone https://github.com/lomcly/Monnid-IDE.git
cd Monnid-IDE
cargo build --release --locked
./target/release/monnid examples/studio-demo src/main.rs
```

### Языковые серверы

Установи нужные серверы. Для интеграции с JavaScript и Python понадобятся Node.js и npm.

```bash
rustup component add rust-analyzer rust-src
npm install --prefix "${XDG_DATA_HOME:-$HOME/.local/share}/monnid/servers" --ignore-scripts pyright typescript-language-server typescript@5
```

В фоновом анализе Rust отключены сценарии сборки, процедурные макросы и автоматический Cargo Check. Для проверки компилятором вызови Cargo Check через палитру команд. В JavaScript проверку типов можно включить через `// @ts-check`.

<a id="chat"></a>

## Расширения чата

Запусти Ollama, llama.cpp или LM Studio, нажми **Ctrl+Alt+I**, выбери профиль и введи имя загруженной модели. Модели и ключи в поставку не входят. Черновики и переписка хранятся отдельно в памяти до выхода из приложения.

Для подключения совместимого сервера Chat Completions сохрани JSON-профиль в `~/.config/monnid/chat/` и перезапусти IDE. Ключ задай через отдельную переменную окружения. Если авторизация не нужна, убери поле `key_env`.

```json
{
  "name": "Team",
  "model": "your-model",
  "endpoint": "https://example.org/v1/chat/completions",
  "key_env": "MONNID_CHAT_KEY_TEAM"
}
```

Профили содержат только данные. Для удалённых серверов обязателен HTTPS. При отправке уходит до 17 последних сообщений, включая ранее прикреплённые фрагменты. Перед отправкой проверь адрес сервера и выделенный код. Чат не запускает команды и не меняет файлы.

<a id="keys"></a>

## Горячие клавиши

| Действие | Linux |
|---|---|
| **Командная палитра** | `Ctrl+P` |
| **Новый файл** | `Ctrl+N` |
| **Открыть файл / папку** | `Ctrl+O` / `Ctrl+Shift+O` |
| **Сохранить документ** | `Ctrl+S` |
| **Закрыть активную вкладку** | `Ctrl+W` |
| **Поиск в документе** | `Ctrl+F` |
| **Поиск по проекту** | `Ctrl+Shift+F` |
| **Переход к строке** | `Ctrl+G` |
| **Вызов автодополнения** | `Ctrl+Space` |
| **Панель проблем** | `Ctrl+Shift+M` |
| **Встроенный терминал** | `Ctrl+J` |
| **Боковая панель (Проводник)** | `Ctrl+B` |
| **Смена темы оформления** | `Ctrl+T` |
| **Настройки** | `Ctrl+,` |
| Следующая / предыдущая проблема | `F8` / `Shift+F8` |
| ИИ-чат | `Ctrl+Alt+I` |

## Разработка

В Cargo Workspace оконная часть находится в `src/`, а файловое ядро, история правок, PTY и транспорт чата — в `crates/`. См. [DESIGN.md](DESIGN.md).

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

**Ограничения тестовой версии.** Файлы UTF-8 до 4 МиБ. Восстановления после сбоя пока нет. Сборки Windows и macOS не проверялись.

Лицензии шрифтов · [Inter](assets/fonts/Inter-LICENSE.txt) · [Cascadia Mono](assets/fonts/Cascadia-LICENSE.txt)
