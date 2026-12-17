use std::path::Path;
use std::process::Command;

fn git(args: &[&str]) -> String {
    let output = Command::new("git").args(args).output().expect("run Git");
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

fn build_version() -> String {
    let version = env!("CARGO_PKG_VERSION");
    if !Path::new(".git").exists() {
        return version.to_owned();
    }

    // Linked worktrees keep HEAD and the shared refs in different directories.
    for path in git(&[
        "rev-parse",
        "--git-path",
        "HEAD",
        "--git-path",
        "refs",
        "--git-path",
        "packed-refs",
    ])
    .lines()
    {
        if Path::new(path).exists() {
            println!("cargo:rerun-if-changed={path}");
        }
    }

    let sha = git(&["rev-parse", "HEAD"]);
    let tag = format!("v{version}");
    if git(&["tag", "--points-at", &sha, "--list", &tag]) == tag {
        version.to_owned()
    } else {
        format!("{version}-dev+{}", &sha[..8])
    }
}

fn main() {
    println!("cargo:rerun-if-changed=skills/wavepeek");
    println!("cargo:rustc-env=WAVEPEEK_VERSION={}", build_version());
}
