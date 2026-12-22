//! User-selected desktop actions have fixed verbs and argument boundaries. Keep them
//! separate from the shell runner so a search query is never treated as a program.
pub mod approval;
pub mod audit;
pub mod desktop;
mod env_scrub;
pub mod extension;
pub mod limits;
pub mod parse;
pub mod plan;
pub mod policy;
pub mod risk;
pub mod runner;
mod undo;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("approval missing, changed or expired")]
    Approval,
    #[error("type RUN to confirm this exact command")]
    Confirmation,
    #[error("blocked by command policy")]
    Denied,
    #[error("another command is running")]
    Busy,
    #[error("invalid or empty plan")]
    Invalid,
    #[error("proposal rate limit reached")]
    Rate,
    #[error("repeated command loop stopped")]
    Loop,
    #[error("unsupported shell on this system")]
    Unsupported,
    #[error("command cancelled")]
    Cancelled,
    #[error("command timed out")]
    Timeout,
    #[error("audit log unavailable or damaged")]
    Audit,
    #[error("invalid execution policy")]
    Policy,
    #[error("I/O failure: {0}")]
    Io(#[from] std::io::Error),
}

#[cfg(test)]
fn sample() -> plan::Review {
    plan::Review {
        plan: plan::Plan {
            shell: plan::Shell::Sh,
            steps: vec![plan::Step {
                command: "echo example".into(),
                explanation: "Print text".into(),
                expected_effects: "Output".into(),
                writes_paths: vec![],
                needs_admin: false,
                reversible: false,
                dry_run_command: None,
                risk: None,
            }],
            assumptions: vec![],
            clarifying_question: None,
        },
        index: 0,
        cwd: std::env::temp_dir(),
        model: "mock".into(),
        prompt: "example".into(),
        preview: false,
    }
}
