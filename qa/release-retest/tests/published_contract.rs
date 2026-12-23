// Clean-room consumer checks against the PUBLISHED baseplate crate, exactly as an
// outside consumer gets it from crates.io.
// These assert CURRENT PUBLISHED BEHAVIOUR, so a failure here means a release
// changed something — that is the point.

// ---------------------------------------------------------------- baseplate#3
// CONTRACT.md (shipped in 0.2.1) claims: "Every well-known path is resolved
// through an env override first" and "Resolution never touches the filesystem
// to decide a path (pure)". Both are false for framework_root().
#[test]
fn published_framework_root_ignores_the_env_override_inside_a_git_tree() {
    use baseplate::paths::framework_root;

    // This test binary lives under target/debug/deps inside the .github
    // checkout, so resolver 1 — repo_root(current_exe()) — finds a .git
    // ancestor and wins. That ancestor IS this case's precondition, so if it
    // is absent the case proves nothing: skip rather than fail. A failure here
    // means "a release fixed it", and a spurious one burns the only signal
    // this harness exists to give.
    let exe = std::env::current_exe().expect("current_exe");
    if baseplate::paths::repo_root(&exe).is_none() {
        eprintln!("skip: no .git ancestor above the test binary — precondition absent");
        return;
    }

    let override_dir = std::env::temp_dir().join("baseplate-qa-override");
    std::fs::create_dir_all(&override_dir).expect("create override dir");

    let resolved = unsafe {
        std::env::set_var("BASEPLATE_HOME", &override_dir);
        let r = framework_root();
        std::env::remove_var("BASEPLATE_HOME");
        r
    };

    println!("BASEPLATE_HOME  = {}", override_dir.display());
    println!("framework_root() = {}", resolved.display());

    assert_ne!(
        resolved, override_dir,
        "documenting published behaviour: the env override loses to current_exe's git root"
    );
    assert!(
        resolved.join(".git").exists(),
        "it resolved to a git root instead of the override"
    );
}

#[test]
fn published_framework_root_is_not_pure() {
    use baseplate::paths::framework_root;

    // If resolution were filesystem-free as the contract claims, the result
    // could not depend on whether a directory exists. It does.
    let missing = std::env::temp_dir().join("baseplate-qa-does-not-exist-xyz");
    let _ = std::fs::remove_dir_all(&missing);

    let with_missing = unsafe {
        std::env::set_var("BASEPLATE_HOME", &missing);
        let r = framework_root();
        std::env::remove_var("BASEPLATE_HOME");
        r
    };

    println!("BASEPLATE_HOME (absent dir) -> {}", with_missing.display());
    assert_ne!(
        with_missing, missing,
        "an absent BASEPLATE_HOME does not resolve — decided by an is_dir() filesystem probe"
    );
}
