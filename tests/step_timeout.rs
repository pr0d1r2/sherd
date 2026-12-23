//! `scripts/step-timeout.sh`, the `shell` of every hk step (`.:V129`, `.:B43`):
//! a hung step must be KILLED, name itself, and exit non-zero.
//!
//! A shortened `HK_STEP_TIMEOUT` stands in for the 60 minutes, so a real
//! `sleep` is killed in two seconds rather than an hour.

use std::path::Path;
use std::process::{Command, Output};

fn run(limit: &str, body: &str) -> Output {
    let script = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("scripts")
        .join("step-timeout.sh");
    Command::new("bash")
        .arg(script)
        .args(["demo", "-c", body])
        .env("HK_STEP_TIMEOUT", limit)
        .output()
        .unwrap_or_else(|e| panic!("cannot run step-timeout.sh: {e}"))
}

#[test]
fn a_hung_step_is_killed_red_and_named() {
    let started = std::time::Instant::now();
    let out = run("1", "sleep 30");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(started.elapsed().as_secs() < 20, "not killed: {err}");
    assert_eq!(out.status.code(), Some(124), "{err}");
    assert!(
        err.contains("hk: demo exceeded 1s, killed (hung process?)"),
        "{err}"
    );
}

/// A TERM would end only the outer `sh`; the child that ignores it would keep
/// the output pipe open, and `output()` (like hk) would wait the 30s out.
#[test]
fn a_child_ignoring_term_is_killed_too() {
    let started = std::time::Instant::now();
    let out = run("1", "sh -c 'trap \"\" TERM; exec sleep 30' & wait");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(started.elapsed().as_secs() < 20, "child survived: {err}");
    assert_eq!(out.status.code(), Some(124), "{err}");
}

#[test]
fn a_step_that_finishes_keeps_its_own_exit_code() {
    assert_eq!(run("60", "true").status.code(), Some(0));
    assert_eq!(run("60", "exit 3").status.code(), Some(3));
}

/// A body that exits 124 or 137 before the deadline is not a hung step.
#[test]
fn a_body_exiting_124_or_137_keeps_its_status_without_the_timeout_message() {
    for code in ["124", "137"] {
        let out = run("60", &format!("exit {code}"));
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(code.parse().unwrap()), "{err}");
        assert!(!err.contains("exceeded"), "false timeout: {err}");
    }
}

#[test]
fn a_failing_command_mid_body_still_fails_the_step() {
    // hk's default shell is `sh -o errexit -c`; the wrapper must not lose it.
    assert_eq!(run("60", "false; true").status.code(), Some(1));
}

/// Runs with `HK_STEP_TIMEOUT` unset and reads the limit the script assigns
/// (`bash -x` traces `limit=…`), so a stale comment cannot satisfy it.
#[test]
fn default_bound_is_sixty_minutes() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("scripts")
        .join("step-timeout.sh");
    let out = Command::new("bash")
        .arg("-x")
        .arg(script)
        .args(["demo", "-c", "true"])
        .env_remove("HK_STEP_TIMEOUT")
        // An inherited trace prefix or trace fd would move or reshape the line.
        .env("PS4", "+ ")
        .env_remove("BASH_XTRACEFD")
        .output()
        .unwrap_or_else(|e| panic!("cannot run step-timeout.sh: {e}"));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("+ limit=3600\n"), "{err}");
}

/// `hk.pkl` is `exclude`d from the published crate (`SHERD_DOGFOOD`, `.:B42`).
#[test]
fn every_hook_binds_its_steps() {
    if std::env::var_os("SHERD_DOGFOOD").is_none() {
        return;
    }
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("hk.pkl");
    let hk = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        hk.contains("scripts/step-timeout.sh"),
        "no wrapper in hk.pkl"
    );
    // `steps` with any spacing, its value possibly on the next line.
    let lines: Vec<&str> = hk.lines().map(str::trim).collect();
    let mut checked = 0;
    for (i, line) in lines.iter().enumerate() {
        let Some(rest) = line.strip_prefix("steps") else {
            continue;
        };
        let Some(value) = rest.trim_start().strip_prefix('=') else {
            continue;
        };
        let value = if value.trim().is_empty() {
            lines.get(i + 1).copied().unwrap_or("")
        } else {
            value
        };
        checked += 1;
        assert!(value.contains("bounded("), "unbounded hook: {line}");
    }
    assert!(checked > 0, "no `steps` declarations found in hk.pkl");
}
