//! A narrow read-only vocabulary reduces false reassurance. Scan every command segment,
//! including executable paths and escaped words, independently of the model.
use crate::{
    parse::tokenize,
    plan::{Shell, outside},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Risk {
    ReadOnly,
    Modifies,
    Destructive,
    Privileged,
}

fn key(s: &str) -> &str {
    let base = s.rsplit(['/', '\\']).next().unwrap_or(s);
    base.strip_suffix(".exe").unwrap_or(base)
}
fn dangerous(word: &str) -> bool {
    matches!(
        word,
        "rm" | "unlink"
            | "rmdir"
            | "del"
            | "rd"
            | "erase"
            | "remove-item"
            | "ri"
            | "clear-content"
            | "format"
            | "format-volume"
            | "dd"
            | "shred"
            | "wipefs"
            | "fdisk"
            | "sfdisk"
            | "gdisk"
            | "parted"
            | "diskpart"
            | "diskmgmt.msc"
            | "diskutil"
            | "clear-disk"
            | "initialize-disk"
            | "remove-partition"
            | "delete"
            | "truncate"
            | "kill"
            | "killall"
            | "pkill"
            | "taskkill"
            | "stop-process"
            | "shutdown"
            | "reboot"
            | "iex"
            | "invoke-expression"
            | "eval"
            | "base64"
            | "certutil"
            | "xargs"
            | "--delete"
            | "-delete"
            | "-exec"
            | "-execdir"
            | "-encodedcommand"
            | "-enc"
            | "-e:vbscript"
            | "reg-delete"
            | "remove-itemproperty"
    ) || word.starts_with("mkfs")
        || word.starts_with("-encoded")
}
pub fn classify(shell: Shell, raw: &str, home: &Path) -> Risk {
    use Risk::*;
    let tokens = tokenize(shell, raw);
    let parts: Vec<_> = tokens.words.iter().map(|s| s.to_lowercase()).collect();
    if parts.iter().any(|s| {
        matches!(
            key(s),
            "sudo"
                | "su"
                | "doas"
                | "runas"
                | "pkexec"
                | "gsudo"
                | "elevate"
                | "runasuser"
                | "start-processasadmin"
        )
    }) {
        return Privileged;
    }
    let compact: String = raw.chars().filter(|c| !c.is_whitespace()).collect();
    if tokens.dynamic
        || parts.is_empty()
        || compact.contains(":(){")
        || compact.contains(":|:")
        || parts.iter().any(|s| {
            dangerous(key(s))
                || dangerous(s)
                || s.starts_with("/*")
                || s.starts_with("/?")
                || s.ends_with(":\\*")
                || s == "\\*"
        })
        || parts
            .windows(2)
            .any(|p| key(&p[0]) == "reg" && p[1].starts_with("delete"))
    {
        return Destructive;
    }
    let mut risk = if tokens.redirect { Modifies } else { ReadOnly };
    let mut command = true;
    for word in &parts {
        if matches!(
            word.as_str(),
            ";" | "|" | "&" | "(" | ")" | "{" | "}" | "\n"
        ) {
            command = true;
            continue;
        }
        if !command {
            continue;
        }
        command = false;
        let bin = key(word);
        if matches!(
            bin,
            "bash"
                | "sh"
                | "zsh"
                | "fish"
                | "dash"
                | "cmd"
                | "powershell"
                | "pwsh"
                | "python"
                | "python3"
                | "node"
                | "perl"
                | "ruby"
                | "wscript"
                | "cscript"
                | "invoke-command"
                | "source"
                | "start-process"
                | "exec"
                | "."
                | "env"
                | "command"
                | "tee"
                | "sed"
                | "awk"
                | "rsync"
                | "robocopy"
        ) {
            return Destructive;
        }
        if matches!(bin, "chmod" | "chown" | "chgrp")
            && parts
                .iter()
                .any(|p| p == "--recursive" || p.starts_with('-') && p.contains('r'))
        {
            return Destructive;
        }
        if !matches!(
            bin,
            "ls" | "cat"
                | "pwd"
                | "echo"
                | "printf"
                | "whoami"
                | "id"
                | "date"
                | "uptime"
                | "free"
                | "df"
                | "du"
                | "uname"
                | "ps"
                | "head"
                | "tail"
                | "wc"
                | "hostname"
                | "dir"
                | "type"
                | "ver"
                | "tasklist"
                | "systeminfo"
                | "get-childitem"
                | "get-content"
                | "get-process"
                | "get-date"
                | "get-location"
                | "write-output"
                | "get-service"
                | "get-volume"
                | "get-computerinfo"
                | "stat"
                | "which"
                | "where"
                | "true"
                | "false"
                | "sleep"
                | "sort"
                | "find"
                | "grep"
                | "ipconfig"
        ) {
            risk = Modifies;
        }
        if (bin == "sort" && parts.iter().any(|v| v == "-o" || v.starts_with("--output")))
            || (bin == "date" && parts.iter().any(|v| v == "-s" || v.starts_with("--set")))
        {
            risk = Modifies;
        }
    }
    if risk >= Modifies
        && tokens.words.iter().any(|s| {
            outside(Path::new(s.trim_start_matches("of=")), home)
                || s.contains("..\\")
                || s.starts_with("\\\\")
        })
    {
        return Destructive;
    }
    risk
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    proptest! {
        #[test]
        fn never_downgrade(a in "[a-zA-Z0-9 ]{0,32}",token in prop::sample::select(vec!["rm","del","mkfs","dd","Remove-Item","diskpart","shred"]),b in "[a-z0-9 /]{0,32}"){
            let cmd=format!("{a} ; {token} {b}");
            prop_assert!(classify(Shell::Bash,&cmd,Path::new("/home/user"))>=Risk::Destructive);
        }
    }
}
