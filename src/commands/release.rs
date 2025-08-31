use std::fs;
use std::io::Cursor;
use reqwest::blocking::get;
use flate2::read::GzDecoder;
use zip::ZipArchive;
use tar::Archive;
use crate::commands::build::build;
use crate::files::start_bat_file::start_bat_file;
use crate::files::start_sh_file::start_sh_file;
use crate::utils::{create_dir, create_file, set_executable};

const JAVA_VER: &str = "23";
pub fn release(project_name: &str) {
    build();
    println!("🔨 Creating release build for Java {}...", JAVA_VER);

    let path = format!("target/{}-1.0-jar-with-dependencies.jar", project_name);

    create_dir("release/linux/jre".to_string());
    download_jre("linux", "release/linux");
    create_file("release/linux/start.sh".to_string(), start_sh_file());
    set_executable("release/linux/start.sh");
    fs::copy(&path, "release/linux").expect("Could not copy file");

    create_dir("release/macos/jre".to_string());
    download_jre("macos", "release/macos");
    create_file("release/macos/start.sh".to_string(), start_sh_file());
    set_executable("release/macos/start.sh");
    fs::copy(&path, "release/macos").expect("Could not copy file");

    create_dir("release/macos-arm/jre".to_string());
    download_jre("macos-arm", "release/macos-arm");
    create_file("release/macos-arm/start.sh".to_string(), start_sh_file());
    set_executable("release/macos-arm/start.sh");
    fs::copy(&path, "release/macos-arm").expect("Could not copy file");

    create_dir("release/windows/jre".to_string());
    download_jre("windows", "release/windows");
    create_file("release/windows/start.bat".to_string(), start_bat_file());
    fs::copy(&path, "release/windows").expect("Could not copy file");
}

fn download_jre(platform: &str, base_path: &str) {
    let mirror = match platform {
        "linux-x64" => "jdk-23+36/OpenJDK23U-jre_x64_linux_hotspot_23_36.tar.gz",
        "macos-x64" => "jdk-23+36/OpenJDK23U-jre_x64_mac_hotspot_23_36.tar.gz",
        "macos-aarch64" => "jdk-23+36/OpenJDK23U-jre_aarch64_mac_hotspot_23_36.tar.gz",
        "windows-x64" => "jdk-23+36/OpenJDK23U-jre_x64_windows_hotspot_23_36.zip",
        _ => panic!("Unsupported platform: {}", platform),
    };

    let url = &format!("https://github.com/adoptium/temurin23-binaries/releases/download/{}", mirror);
    println!("⬇️ Trying mirror: {}", url);

    let response = get(url).expect("Could not get response.");
    let bytes = response.bytes().expect("Could not get bytes.");

    let jre_path = format!("{}/jre", base_path);
    if platform.contains("windows") {
        let cursor = Cursor::new(bytes);
        let mut archive = ZipArchive::new(cursor).expect("Failed to read zip file.");
        archive.extract(jre_path).expect("Failed to extract zip.");
    } else {
        let tar = GzDecoder::new(Cursor::new(bytes));
        let mut archive = Archive::new(tar);
        archive.unpack(jre_path).expect("Failed to extract tar.gz .");
    }
}