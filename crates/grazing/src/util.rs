use std::io::IsTerminal;

pub use grazing_domain::util::{display_path, ensure_absolute_dir, home_dir, workspace_root};

pub fn is_interactive() -> bool {
    std::io::stdin().is_terminal() && std::io::stdout().is_terminal()
}
