# release-retest

A clean-room consumer of the **published** crates, asserting defects the release
still carries. It is the executable half of `ghost-check.sh`'s currency check.

```bash
cd qa/release-retest && cargo test -- --nocapture
```

## Reading the result

**Passing is the alarm state.** Every assertion here documents *current published behaviour*,
and each one is a defect. A green run means the release still carries all of them.

A **failure is the trigger firing**: a release changed the behaviour, so go re-verify that
component's issues against the new artifact and update or delete the case.

That inversion is deliberate. A harness that goes red when things are broken tells you nothing
new here — the brokenness is already filed. What is worth an alert is the *transition*, and the
only way to catch a transition with a test is to assert the state you expect to end.

## What it covers

| Assertion | Issue | State on `main` |
|---|---|---|
| `framework_root()` ignores `$BASEPLATE_HOME` inside a git tree | baseplate#3 | unchanged — closed as resolved-by-the-fold (#4) |
| `framework_root()` resolution depends on the filesystem | baseplate#3 | unchanged, same reason |

Both fail only if the fold lands or someone patches `paths`.

A requirement left behind a minor release hides the transition this harness exists to catch: Cargo
keeps resolving the old version and the case keeps passing. Check the requirements in `Cargo.toml`
against crates.io before trusting a green run.

## Requires

Network (crates.io), a Rust toolchain, and a git checkout: one case needs a `.git` directory above
the test binary and skips without one. No containers and no credentials.
