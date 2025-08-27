use std::process::Command;
use crate::utils::check_for_pom;

pub fn run(project_name: &str) {
    check_for_pom();
    println!("🚀 Running application JAR...");
    let status = Command::new("java")
        .arg("-jar")
        .arg(format!("target/{}-1.0-jar-with-dependencies.jar", project_name))
        .status()
        .expect("Failed to execute java -jar");
    if !status.success() {
        panic!("❌ JAR execution failed!");
    }
}