<img src="./monnid-banner.svg" width="100%" alt="Monnid IDE — Desktop IDE built with Rust">

<p align="center">
  <img src="./assets/badges/rust.svg" alt="Rust 2024">
  <img src="./assets/badges/iced.svg" alt="Iced 0.14">
  <img src="./assets/badges/lsp.svg" alt="LSP rust-analyzer">
  <img src="./assets/badges/wayland.svg" alt="Wayland · X11">
</p>

<p align="center">
  <a href="https://github.com/lomcly/Monnid-IDE/releases/latest">Linux x86_64 ↓</a> · <a href="#build">Build</a> · <a href="#chat">AI Chat</a> · <a href="#keys">Shortcuts</a> · <a href="./README.ru.md">Русский</a>
</p>

**Monnid IDE** is a native Linux editor built with Rust and Iced. Open a Cargo project, complete a field from an unsaved module, jump to a type error and run the project in a PTY. The editor works offline without an AI account.

<img src="./assets/previews/completion.png" width="100%" alt="Monnid IDE · Rust completion">

### Inside the editor

- Rust, Python, TypeScript and JavaScript language servers start on demand. Syntect supplies syntax colors when semantic tokens are unavailable.
- The Problems panel lists diagnostics for the active file. Hover an underline for the message or use F8 to go to its source.
- Search across a workspace, replace text, and undo up to 256 edits per file. Saving checks whether the file changed on disk.
- Switch between Graphite and Paper, adjust zoom from 85% to 140%, and set code size independently. Inter and Cascadia Mono are bundled.
- Use the integrated terminal for Cargo and read-only Git inspection. Save your changes before running Cargo.

<p align="center">
  <a href="./assets/previews/diagnostics.png"><img src="./assets/previews/diagnostics.png" width="49%" alt="Rust · E0308"></a>
  <a href="./assets/previews/chat.png"><img src="./assets/previews/chat.png" width="49%" alt="AI Chat"></a>
</p>

<a id="build"></a>

## Run the Linux build

Download the archive and checksum from [Releases](https://github.com/lomcly/Monnid-IDE/releases/latest). The x86_64 build targets glibc 2.35+ with a Wayland or X11 desktop.

```bash
sha256sum -c Monnid-0.1.4-linux-x86_64.tar.gz.sha256
tar -xzf Monnid-0.1.4-linux-x86_64.tar.gz
cd Monnid-0.1.4
./monnid studio-demo src/main.rs
```

### Build from source

Use stable Rust 2024 and the development libraries for your distribution.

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

### Optional language servers

Install the servers you need. The JavaScript and Python integrations require Node.js and npm.

```bash
rustup component add rust-analyzer rust-src
npm install --prefix "${XDG_DATA_HOME:-$HOME/.local/share}/monnid/servers" --ignore-scripts pyright typescript-language-server typescript@5
```

Rust build scripts, procedural macros and automatic Cargo checks are disabled in background analysis. Run Cargo Check from the command palette for compiler diagnostics. For JavaScript type checks, enable `// @ts-check`.

<a id="chat"></a>

## Chat extensions

Start Ollama, llama.cpp or LM Studio, then open **Ctrl+Alt+I**, choose the matching profile and enter the name of a loaded model. No model or API key is bundled. Each chat keeps its own draft and history in memory until the app closes.

To add a compatible Chat Completions endpoint, save a JSON profile under `~/.config/monnid/chat/` and restart. Use a dedicated environment variable for the key. Omit `key_env` for a server that needs no authentication.

```json
{
  "name": "Team",
  "model": "your-model",
  "endpoint": "https://example.org/v1/chat/completions",
  "key_env": "MONNID_CHAT_KEY_TEAM"
}
```

Profiles contain data only. Remote endpoints require HTTPS. Send transmits up to 17 recent messages, including previously attached selections. Review the endpoint and selected code before sending. Chat cannot run commands or edit files.

<a id="keys"></a>

## Shortcuts

| Action | Linux |
|---|---|
| **Command Palette** | `Ctrl+P` |
| **New File** | `Ctrl+N` |
| **Open File / Folder** | `Ctrl+O` / `Ctrl+Shift+O` |
| **Save Document** | `Ctrl+S` |
| **Close Active Tab** | `Ctrl+W` |
| **Find in Document** | `Ctrl+F` |
| **Find in Project** | `Ctrl+Shift+F` |
| **Go to Line** | `Ctrl+G` |
| **Trigger Autocomplete** | `Ctrl+Space` |
| **Problems Panel** | `Ctrl+Shift+M` |
| **Toggle Terminal** | `Ctrl+J` |
| **Toggle Sidebar** | `Ctrl+B` |
| **Switch Theme** | `Ctrl+T` |
| **Settings** | `Ctrl+,` |
| Next / previous problem | `F8` / `Shift+F8` |
| AI chat | `Ctrl+Alt+I` |

## Development

The Cargo workspace separates the desktop shell in `src/` from file operations, editing history, PTY tools and chat transport in `crates/`. See [DESIGN.md](DESIGN.md).

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

**Preview limits.** UTF-8 files up to 4 MiB. No crash recovery. Windows and macOS builds are unverified.

Font licenses · [Inter](assets/fonts/Inter-LICENSE.txt) · [Cascadia Mono](assets/fonts/Cascadia-LICENSE.txt)
