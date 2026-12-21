//! Stamp the front end with the checkout used to build it. Source archives
//! and machines without Git still get the normal Cargo version.
use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // HEAD changes on checkout. For a branch, commits move its ref instead.
    // Ask Git for both paths so this also works in a linked worktree.
    let branch = git(&["symbolic-ref", "-q", "HEAD"]);
    for name in [Some("HEAD"), branch.as_deref()].into_iter().flatten() {
        if let Some(path) = git(&["rev-parse", "--git-path", name]) {
            println!("cargo:rerun-if-changed={path}");
        }
    }
    if let Some(hash) = git(&["rev-parse", "--short=8", "HEAD"]) {
        println!("cargo:rustc-env=DUNGEON_REVISION={hash}");
    }
}
