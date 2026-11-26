// Sway forgets output commands sent over IPC when its config is reloaded, so
// the applied layout is also written to a file that the sway config
// includes. Sway then applies it on every reload and whenever one of the
// monitors is plugged in.

use crate::sway::{output_command, output_identifier};
use crate::types::OutputInfo;
use std::path::PathBuf;

const HEADER: &str = "\
# Written by smc when a layout is applied. Include it from the sway config,
# e.g. `include ~/.config/smc/*.conf`, so the layout survives reloads.
# Monitors that are not connected keep their lines.
";

pub fn path() -> Option<PathBuf> {
    let base = match std::env::var_os("XDG_CONFIG_HOME") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => PathBuf::from(std::env::var_os("HOME")?).join(".config"),
    };
    Some(base.join("smc").join("outputs.conf"))
}

// The output identifier of an "output ..." line: a quoted string or the
// first word.
fn line_identifier(line: &str) -> Option<&str> {
    let rest = line.trim_start().strip_prefix("output ")?.trim_start();
    let quote = rest.chars().next()?;
    if quote == '\'' || quote == '"' {
        let end = rest[1..].find(quote)? + 2;
        return Some(&rest[..end]);
    }
    rest.split_whitespace().next()
}

// The new file contents: lines of monitors that are not connected are kept,
// the connected ones get the applied configuration.
pub fn render(existing: &str, outputs: &[OutputInfo], mirror: bool) -> String {
    let current: Vec<String> = outputs.iter().map(output_identifier).collect();
    let mut out = String::from(HEADER);
    for line in existing.lines() {
        if let Some(id) = line_identifier(line) {
            if !current.iter().any(|c| c == id) {
                out.push_str(line.trim());
                out.push('\n');
            }
        }
    }
    for output in outputs {
        out.push_str(&output_command(output, mirror));
        out.push('\n');
    }
    out
}

pub fn save(outputs: &[OutputInfo], mirror: bool) -> Result<PathBuf, String> {
    let path = path().ok_or("neither XDG_CONFIG_HOME nor HOME is set")?;
    let dir = path.parent().ok_or("no parent directory")?;
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let existing = std::fs::read_to_string(&path).unwrap_or_default();
    let tmp = path.with_extension("conf.tmp");
    std::fs::write(&tmp, render(&existing, outputs, mirror)).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::test_output;

    fn named(name: &str, make: &str, x: i32) -> OutputInfo {
        let mut o = test_output(name, x, 0, 1920, 1080);
        o.make = make.to_string();
        o.model = "Model".to_string();
        o.serial = "S1".to_string();
        o
    }

    #[test]
    fn identifier_of_quoted_and_bare_lines() {
        assert_eq!(
            line_identifier("output 'Dell Inc. X S' mode 1x1@60Hz pos 0 0"),
            Some("'Dell Inc. X S'")
        );
        assert_eq!(line_identifier("output \"A B\" pos 0 0"), Some("\"A B\""));
        assert_eq!(line_identifier("output eDP-1 pos 0 0"), Some("eDP-1"));
        assert_eq!(line_identifier("# output x"), None);
        assert_eq!(line_identifier("output"), None);
    }

    #[test]
    fn render_replaces_connected_and_keeps_others() {
        let existing = "\
# old header
output 'Acme Model S1' mode 1920x1080@60Hz pos 0 0
output 'Office Model S1' mode 2560x1440@60Hz pos 1920 0
";
        let outputs = vec![named("DP-1", "Acme", 1920), named("eDP-1", "Laptop", 0)];
        let got = render(existing, &outputs, false);
        assert_eq!(
            got,
            format!(
                "{HEADER}\
output 'Office Model S1' mode 2560x1440@60Hz pos 1920 0
output 'Acme Model S1' mode 1920x1080@60Hz pos 1920 0
output 'Laptop Model S1' mode 1920x1080@60Hz pos 0 0
"
            )
        );
    }

    #[test]
    fn render_mirror_puts_all_at_origin() {
        let outputs = vec![named("DP-1", "Acme", 1920)];
        assert!(render("", &outputs, true).ends_with("pos 0 0\n"));
    }
}
