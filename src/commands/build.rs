use std::process::Command;
use crate::utils::check_for_pom;

pub fn build() {
    check_for_pom();
    println!("🔨 Running Maven build...");

    #[cfg(target_os = "windows")]
    let mvn = "mvn.cmd";
    #[cfg(not(target_os = "windows"))]
    let mvn = "mvn";

    let status = Command::new(mvn)
        .arg("clean")
        .arg("install")
        .status()
        .expect("Failed to execute mvn");
    if !status.success() {
        panic!("❌ Maven build failed!");
    }
}