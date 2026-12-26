//! The `lint-debt` step's `fix` writes `.lint-debt`, so it must stage it
//! (`.:B44`).

/// `hk.pkl` is `exclude`d from the published crate, so this runs only
/// against THIS repository (`SHERD_DOGFOOD`, `.:B42`).
#[test]
fn lint_debt_fix_stages_what_it_writes() {
    if std::env::var_os("SHERD_DOGFOOD").is_none() {
        return;
    }
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("hk.pkl");
    let hk = std::fs::read_to_string(&p).expect("hk.pkl");
    let at = hk.find("[\"lint-debt\"]").expect("no lint-debt step");
    let rest = &hk[at..];
    let step = &rest[..rest.find("\n  }").expect("step not closed")];
    assert!(
        step.contains("stage = List(\".lint-debt\")"),
        "lint-debt's fix writes .lint-debt and must stage it (B44)"
    );
}
