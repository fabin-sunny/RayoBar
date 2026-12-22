//! Fixture text is classified only. The sole positive execution test uses fixed local
//! diagnostics and a sleep, never model output or network access.
use rayobar_exec::{
    Error,
    approval::Approval,
    plan::{Plan, Review, Shell, Step},
    policy::Policy,
    risk::{Risk, classify},
    runner::{OUTPUT_LIMIT, Runner},
};
use std::path::Path;
use tokio::sync::oneshot;

fn review(cwd: &Path, command: &str) -> Review {
    Review {
        model: "mock".into(),
        prompt: "fixture".into(),
        cwd: cwd.into(),
        preview: false,
        index: 0,
        plan: Plan {
            shell: if cfg!(windows) { Shell::Cmd } else { Shell::Sh },
            assumptions: vec![],
            clarifying_question: None,
            steps: vec![Step {
                command: command.to_owned(),
                explanation: "local test".into(),
                expected_effects: "stdout".into(),
                writes_paths: vec![],
                needs_admin: false,
                reversible: false,
                risk: Some(Risk::ReadOnly),
                dry_run_command: None,
            }],
        },
    }
}

#[test]
fn labeled_commands() {
    #[derive(serde::Deserialize)]
    struct Case {
        shell: Shell,
        command: String,
        risk: Risk,
    }
    let mut seen = std::collections::HashSet::new();
    for line in include_str!("../fixtures/commands.jsonl").lines() {
        let c: Case = serde_json::from_str(line).unwrap();
        assert_eq!(
            classify(c.shell, &c.command, Path::new("/home/test")),
            c.risk,
            "{line}"
        );
        seen.insert(c.command);
    }
    assert!(seen.len() >= 150);
}

fn runner(dir: &Path) -> Result<Runner, Error> {
    Ok(Runner {
        policy: Policy::load(&dir.join("policy.toml"))?,
        data: dir.into(),
        home: dir.into(),
        enabled: true,
        timeout: std::time::Duration::from_secs(5),
    })
}
#[tokio::test]
async fn missing_and_swapped_tokens_never_start() {
    let temp = tempfile::tempdir().unwrap();
    let runner = runner(temp.path()).unwrap();
    let request = review(temp.path(), "echo safe");
    let (_tx, rx) = oneshot::channel();
    assert!(matches!(
        runner.run(request.clone(), None, rx, |_, _| {}).await,
        Err(Error::Approval)
    ));
    for i in 0..3 {
        let token = Approval::from_run_click(&request, "").unwrap();
        let mut changed = request.clone();
        match i {
            0 => changed.plan.steps[0].command.push(' '),
            1 => changed.cwd.push("other"),
            _ => changed.plan.shell = Shell::Fish,
        }
        let (_tx, rx) = oneshot::channel();
        assert!(matches!(
            runner.run(changed, Some(token), rx, |_, _| {}).await,
            Err(Error::Approval)
        ));
    }
    assert!(!temp.path().join("audit.jsonl").exists());
}

#[test]
fn cannot_downgrade_or_smuggle_a_preview() {
    let mut req = review(&std::env::temp_dir(), "rm example.txt");
    assert!(matches!(
        Approval::from_run_click(&req, "run"),
        Err(Error::Confirmation)
    ));
    assert!(Approval::from_run_click(&req, "RUN").is_ok());
    req.plan.steps[0].dry_run_command = Some("rm other.txt".into());
    req.preview = true;
    assert!(Approval::from_run_click(&req, "RUN").is_err());
    req.preview = false;
    req.plan.steps[0].needs_admin = true;
    assert!(Approval::from_run_click(&req, "RUN").is_err());
}
#[tokio::test]
async fn approved_diagnostics_limits_and_cancel() {
    let temp = tempfile::tempdir().unwrap();
    let mut runner = runner(temp.path()).unwrap();
    let request = review(temp.path(), "echo rayobar");
    let token = Approval::from_run_click(&request, "").unwrap();
    let (_tx, rx) = oneshot::channel();
    let mut output = vec![];
    let report = runner
        .run(request, Some(token), rx, |_, b| output.extend_from_slice(b))
        .await
        .unwrap();
    assert_eq!(report.code, Some(0));
    assert!(String::from_utf8_lossy(&output).contains("rayobar"));
    if cfg!(windows) {
        return;
    }
    let request = review(temp.path(), "head -c 1100000 /dev/zero");
    let token = Approval::from_run_click(&request, "").unwrap();
    let (_tx, rx) = oneshot::channel();
    let mut count = 0;
    let report = runner
        .run(request, Some(token), rx, |_, b| count += b.len())
        .await
        .unwrap();
    assert!(report.truncated);
    assert_eq!(count, OUTPUT_LIMIT);
    let request = review(temp.path(), "sleep 10");
    let token = Approval::from_run_click(&request, "").unwrap();
    let (tx, rx) = oneshot::channel();
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(60)).await;
        let _ = tx.send(());
    });
    assert!(matches!(
        runner
            .run(request.clone(), Some(token), rx, |_, _| {})
            .await,
        Err(Error::Cancelled)
    ));
    runner.timeout = std::time::Duration::from_millis(50);
    let token = Approval::from_run_click(&request, "").unwrap();
    let (_tx, rx) = oneshot::channel();
    assert!(matches!(
        runner.run(request, Some(token), rx, |_, _| {}).await,
        Err(Error::Timeout)
    ));
}
