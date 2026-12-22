//! Wire types contain no permissions. A proposal and its preview are separate review targets.
use crate::{
    Error,
    risk::{Risk, classify},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Shell {
    Powershell,
    Cmd,
    Bash,
    Sh,
    Zsh,
    Fish,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub shell: Shell,
    pub steps: Vec<Step>,
    pub assumptions: Vec<String>,
    pub clarifying_question: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub command: String,
    pub explanation: String,
    pub expected_effects: String,
    pub writes_paths: Vec<String>,
    pub needs_admin: bool,
    pub reversible: bool,
    pub dry_run_command: Option<String>,
    #[serde(default)]
    pub risk: Option<Risk>,
}

pub fn valid_text(text: &str) -> bool {
    !text.trim().is_empty() && text.len()<=8192 && !text.chars().any(|c|c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'|'\u{200b}'..='\u{200f}'|'\u{feff}'))
}
impl Plan {
    pub fn validate(&self) -> Result<(), Error> {
        if self.assumptions.iter().any(|v| !valid_text(v))
            || self
                .clarifying_question
                .as_ref()
                .is_some_and(|v| !valid_text(v))
            || self.steps.len() > 5
            || (self.steps.is_empty()
                && self
                    .clarifying_question
                    .as_ref()
                    .is_none_or(|q| q.trim().is_empty()))
            || self.steps.iter().any(|s| {
                !valid_text(&s.command)
                    || !valid_text(&s.explanation)
                    || !valid_text(&s.expected_effects)
                    || s.dry_run_command.as_ref().is_some_and(|v| !valid_text(v))
                    || s.writes_paths.iter().any(|p| !valid_text(p))
            })
        {
            return Err(Error::Invalid);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Review {
    pub plan: Plan,
    pub index: usize,
    pub cwd: PathBuf,
    pub model: String,
    pub prompt: String,
    pub preview: bool,
}
impl Review {
    pub fn step(&self) -> Result<&Step, Error> {
        self.plan.steps.get(self.index).ok_or(Error::Invalid)
    }
    pub fn command(&self) -> Result<&str, Error> {
        let step = self.step()?;
        if self.preview {
            step.dry_run_command.as_deref().ok_or(Error::Invalid)
        } else {
            Ok(&step.command)
        }
    }
    pub fn risk(&self) -> Result<Risk, Error> {
        self.plan.validate()?;
        if !self.cwd.is_absolute() || self.plan.clarifying_question.is_some() {
            return Err(Error::Invalid);
        }
        let step = self.step()?;
        let local = classify(self.plan.shell, self.command()?, &self.cwd);
        if self.preview {
            return if local == Risk::ReadOnly {
                Ok(local)
            } else {
                Err(Error::Denied)
            };
        }
        let mut risk = local.max(step.risk.unwrap_or(Risk::ReadOnly));
        if step.needs_admin {
            return Ok(Risk::Privileged);
        }
        for path in &step.writes_paths {
            risk = risk.max(if outside(Path::new(path), &self.cwd) {
                Risk::Destructive
            } else {
                Risk::Modifies
            });
        }
        Ok(risk)
    }
}
pub fn outside(path: &Path, home: &Path) -> bool {
    path.components()
        .any(|p| p == std::path::Component::ParentDir)
        || (path.has_root() && !path.starts_with(home))
        || (path.to_string_lossy().contains(":\\") && !path.starts_with(home))
}

impl Plan {
    /// Only synthesize a listing for a literal operand. Never interpolate shell syntax.
    pub fn add_previews(&mut self) {
        if !matches!(self.shell, Shell::Bash | Shell::Sh | Shell::Zsh) {
            return;
        }
        for step in &mut self.steps {
            let parts = crate::parse::tokenize(self.shell, &step.command);
            if step.dry_run_command.is_some()
                || parts.dynamic
                || parts.redirect
                || parts.words.len() < 2
                || parts.words[0] != "rm"
            {
                continue;
            }
            if let Some(path) = parts.words.last()
                && !path.starts_with('-')
                && !path.contains('\'')
                && parts.words[1..parts.words.len() - 1]
                    .iter()
                    .all(|v| v.starts_with('-'))
            {
                step.dry_run_command = Some(format!("ls -ld -- '{path}'"));
            }
        }
    }
}

/// Local process actions use numeric IDs exclusively. Never splice an observed
/// process name into shell text. A PID may be reused while the user reviews it.
pub fn terminate(pid: u32) -> Result<Plan, Error> {
    if pid <= 1 || pid == std::process::id() || pid > i32::MAX as u32 {
        return Err(Error::Denied);
    }
    let (shell, command) = if cfg!(windows) {
        (Shell::Cmd, format!("taskkill /PID {pid}"))
    } else {
        (Shell::Sh, format!("kill -TERM {pid}"))
    };
    Ok(Plan {
        shell,
        assumptions: vec!["Verify the PID again before approval. IDs can be reused.".into()],
        clarifying_question: None,
        steps: vec![Step {
            command,
            explanation: format!("Request termination of process {pid}"),
            expected_effects: "The process may exit and lose unsaved work.".into(),
            writes_paths: vec![],
            needs_admin: false,
            reversible: false,
            dry_run_command: None,
            risk: Some(Risk::Destructive),
        }],
    })
}

#[test]
fn local_termination_always_needs_second_confirmation() {
    assert!(terminate(std::process::id()).is_err());
    assert!(terminate(0).is_err());
    let mut review = crate::sample();
    review.plan = terminate(417928).unwrap();
    assert_eq!(review.risk().unwrap(), Risk::Destructive);
    assert!(crate::approval::Approval::from_run_click(&review, "").is_err());
}
