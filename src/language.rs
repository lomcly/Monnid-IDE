use std::{
    path::{Path, PathBuf},
    process::Command,
};
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Language {
    Rust,
    Python,
    Ts,
    Tsx,
    Js,
    Jsx,
}
impl Language {
    pub fn detect(path: &Path) -> Option<Self> {
        Some(match path.extension()?.to_str()? {
            "rs" => Self::Rust,
            "py" | "pyi" => Self::Python,
            "ts" | "mts" | "cts" => Self::Ts,
            "tsx" => Self::Tsx,
            "js" | "mjs" | "cjs" => Self::Js,
            "jsx" => Self::Jsx,
            _ => return None,
        })
    }
    pub fn id(self) -> &'static str {
        match self {
            Self::Rust => "rust",
            Self::Python => "python",
            Self::Ts => "typescript",
            Self::Tsx => "typescriptreact",
            Self::Js => "javascript",
            Self::Jsx => "javascriptreact",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Rust => "rust-analyzer",
            Self::Python => "Pyright",
            _ => "TypeScript",
        }
    }
    pub fn root(self, path: &Path) -> Option<&Path> {
        let files: &[&str] = match self {
            Self::Rust => &["Cargo.toml"],
            Self::Python => &["pyproject.toml", "pyrightconfig.json", "setup.py"],
            _ => &["package.json", "tsconfig.json", "jsconfig.json"],
        };
        path.ancestors()
            .skip(1)
            .find(|p| files.iter().any(|f| p.join(f).is_file()))
            .or_else(|| path.parent())
    }
    pub fn command(self) -> Command {
        if self == Self::Rust {
            return Command::new("rust-analyzer");
        }
        let name = if self == Self::Python {
            "pyright-langserver"
        } else {
            "typescript-language-server"
        };
        let bin = modules().join(".bin").join(name);
        let mut cmd = if bin.is_file() {
            Command::new(bin)
        } else {
            Command::new(name)
        };
        cmd.arg("--stdio");
        cmd
    }
    pub fn options(self) -> serde_json::Value {
        use serde_json::json;
        match self {
            Self::Rust => {
                json!({"checkOnSave":false,"cargo":{"buildScripts":{"enable":false}},"procMacro":{"enable":false},"completion":{"autoimport":{"enable":false}}})
            }
            Self::Python => json!({}),
            _ => {
                let ts = modules().join("typescript/lib/tsserver.js");
                if ts.is_file() {
                    json!({"tsserver":{"path":ts}})
                } else {
                    json!({})
                }
            }
        }
    }
}
fn modules() -> PathBuf {
    directories::BaseDirs::new()
        .map(|d| d.data_local_dir().join("monnid/servers/node_modules"))
        .unwrap_or_default()
}
pub fn byte(line: &str, col: usize, utf8: bool) -> Option<usize> {
    if utf8 || line.is_ascii() {
        return line.is_char_boundary(col).then_some(col);
    }
    let mut units = 0;
    for (i, c) in line.char_indices() {
        if units == col {
            return Some(i);
        }
        units += c.len_utf16();
    }
    (units == col).then_some(line.len())
}
