//! The `release-tools` step in `hk.pkl` and its `V128` row (`.:B40`): a tool
//! only the release uses must be checked at commit, not found at release.

fn read(rel: &str) -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
    std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// Run `body` only when the suite is running against THIS repository.
///
/// The same switch as `crate::testrepo::dogfood`, which an integration test
/// cannot reach. `hk.pkl` is `exclude`d from the published crate, so on
/// registry source the step is unanswerable rather than false, and the
/// test must not run (`SHERD_DOGFOOD`, `.:B42`).
fn dogfood(body: impl FnOnce()) {
    if std::env::var_os("SHERD_DOGFOOD").is_some() {
        body();
    }
}

/// The text of the `release-tools` step, up to its own closing brace.
///
/// Bounded by the step itself, not by the name of the step after it: a
/// slice that runs on to the end of `hk.pkl` matches every word below
/// somewhere.
fn step() -> String {
    let hk = read("hk.pkl");
    let at = hk
        .find("[\"release-tools\"]")
        .expect("hk.pkl has no `release-tools` step (B40)");
    let rest = &hk[at..];
    let end = rest
        .find("\n  }")
        .expect("the `release-tools` step is not closed");
    rest[..end].to_string()
}

/// The tools the step's `for t in ...;` loop puts through `command -v`.
///
/// Parsed, not searched: `nix` is a substring of `flake.nix` in the glob
/// and of `nix develop` in the message, so `contains("nix")` held with
/// `nix` dropped from the loop.
fn tools(step: &str) -> Vec<&str> {
    let at = step
        .find("for t in ")
        .unwrap_or_else(|| panic!("no `for t in` loop: {step}"));
    let list = &step[at + "for t in ".len()..];
    list[..list.find(';').unwrap_or(list.len())]
        .split_whitespace()
        .collect()
}

#[test]
fn step_runs_cargo_release_and_triggers_on_files_that_can_remove_it() {
    dogfood(|| {
        let s = step();
        assert!(s.contains("cargo release --version"), "{s}");
        for f in ["flake.nix", "flake.lock", "release.toml"] {
            assert!(s.contains(&format!("\"{f}\"")), "glob misses {f}: {s}");
        }
    });
}

#[test]
fn step_guards_the_tools_the_hook_alone_runs() {
    dogfood(|| {
        let s = step();
        let t = tools(&s);
        for tool in ["cargo-release", "nix"] {
            assert!(t.contains(&tool), "{tool} not in {t:?}: {s}");
        }
    });
}

#[test]
fn spec_row_names_the_bug() {
    let spec = read("SPEC.md");
    let row = spec
        .lines()
        .find(|l| l.starts_with("V128:"))
        .expect("no V128 row");
    assert!(
        row.contains("release-tools") && row.contains("B40"),
        "{row}"
    );
}
