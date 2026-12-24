use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};
use std::{fs, thread};
use sysinfo::System;

const CARGO: &str = r"c:\Users\boris\.cargo\bin\cargo.exe";
const PACKAGE: &str = "lnk_menu";
const DESTINATION: &str = r"C:\opt\lnkmenu";

fn main() {
    let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    let source_dir = workspace.join("target").join("release");
    let destination_dir = PathBuf::from(DESTINATION);
    let binary = format!("{PACKAGE}.exe");

    build(&workspace);
    let want_restart = stop_process(&binary);
    deploy(&source_dir, &destination_dir, &binary);
    if want_restart {
        launch(&destination_dir, &binary);
    }
}

fn build(workspace: &PathBuf) {
    println!("Building release...");

    let status = Command::new(CARGO)
        .args(["build", "--release"])
        .current_dir(workspace)
        .status()
        .expect("Failed to execute cargo build");

    if !status.success() {
        panic!("Build failed: {status}");
    }
}

fn stop_process(name: &str) -> bool {
    println!("Stopping process: {name}");

    let mut want_restart = false;
    let mut system = System::new_all().unwrap();
    system.refresh_processes(sysinfo::ProcessesToUpdate::All, true);

    // Terminate all processes with matching executable name.
    for process in system.processes().values() {
        if process.name().to_string_lossy().eq_ignore_ascii_case(name) {
            if process.kill() {
                println!("Terminated PID {}", process.pid());
            } else {
                panic!("Failed to terminate PID {}", process.pid());
            }
            want_restart = true;
        }
    }

    // Wait until all matching processes exit.
    let deadline = Instant::now() + Duration::from_secs(10);

    loop {
        system.refresh_processes(sysinfo::ProcessesToUpdate::All, true);

        let running = system
            .processes()
            .values()
            .any(|process| process.name().to_string_lossy().eq_ignore_ascii_case(name));

        if !running {
            break;
        }

        if Instant::now() >= deadline {
            panic!("Timed out waiting for process termination");
        }

        thread::sleep(Duration::from_millis(100));
    }
    want_restart
}

fn deploy(source_dir: &PathBuf, destination_dir: &PathBuf, binary: &str) {
    println!("Deploying...");

    let source = source_dir.join(&binary);
    if !source.exists() {
        panic!("Binary not found: {}", source.display());
    }

    fs::create_dir_all(destination_dir).expect("Failed to create destination directory");

    let destination = destination_dir.join(&binary);
    fs::copy(source, destination).expect("Failed to copy binary");
}

fn launch(destination_dir: &PathBuf, binary: &str) {
    println!("Launching...");

    let executable = destination_dir.join(&binary);
    Command::new(&executable)
        .current_dir(&executable.parent().unwrap())
        .spawn()
        .expect("Failed to launch application");
}
