extern crate core;

use colored::Colorize;
use core::fmt;
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};
use std::{fs, io, thread};
use sysinfo::{ProcessesToUpdate, System};

const DESTINATION: &str = r"C:\opt\lnkmenu";

fn main() {
    println!("Deploying release ...");

    let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();

    let package = cargo_toml::Manifest::from_path(workspace.join("Cargo.toml"))
        .unwrap()
        .package
        .unwrap()
        .name;

    let binary = format!("{package}.exe");
    let source_dir = workspace.join("target").join("release");
    let destination_dir = PathBuf::from(DESTINATION);

    build(&workspace).unwrap();
    let mut want_restart = stop_process(&binary).unwrap();
    deploy(&source_dir, &destination_dir, &binary);

    if !want_restart {
        let prompt = format!("Run `{binary}` process (y/n)? ").bright_blue();
        want_restart = read_input(prompt).eq_ignore_ascii_case("y");
    }

    if want_restart {
        launch(&destination_dir, &binary);
    }

    println!("{} `deploy`", "Finished".bright_green());
}

fn build(workspace: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    println!("Building ...");

    let cargo = PathBuf::from(env!("CARGO_HOME"))
        .join("bin")
        .join("cargo.exe");

    let status = Command::new(cargo)
        .args(["build", "--release"])
        .current_dir(workspace)
        .status()
        .expect("Failed to execute cargo build");

    if status.success() {
        Ok(())
    } else {
        Err(format!("Build failed: {status}").into())
    }
}

fn stop_process(name: &str) -> Result<bool, Box<dyn std::error::Error>> {
    let mut system = System::new()?;
    system.refresh_processes(ProcessesToUpdate::All, true);

    let processes: Vec<_> = system
        .processes()
        .values()
        .filter(|p| p.name().to_string_lossy().eq_ignore_ascii_case(name))
        .collect();

    if processes.is_empty() {
        return Ok(false);
    }

    println!("Stopping process: {name}");

    for process in processes {
        if !process.kill() {
            return Err(format!("Failed to terminate PID {}", process.pid()).into());
        }

        println!("    Terminated PID {}", process.pid());
    }

    let deadline = Instant::now() + Duration::from_secs(10);

    loop {
        system.refresh_processes(ProcessesToUpdate::All, true);

        if !system
            .processes()
            .values()
            .any(|p| p.name().to_string_lossy().eq_ignore_ascii_case(name))
        {
            return Ok(true);
        }

        if Instant::now() >= deadline {
            return Err("Timed out waiting for process termination".into());
        }

        thread::sleep(Duration::from_millis(100));
    }
}

fn deploy(source_dir: &PathBuf, destination_dir: &PathBuf, binary: &str) {
    println!("Deploying to: {}", destination_dir.display());

    let source = source_dir.join(&binary);
    if !source.exists() {
        panic!("Binary not found: {}", source.display());
    }

    fs::create_dir_all(destination_dir).expect("Failed to create destination directory");

    let destination = destination_dir.join(&binary);
    fs::copy(source, destination).expect("Failed to copy binary");
}

fn launch(destination_dir: &PathBuf, binary: &str) {
    println!("Launching: {}", binary);

    let executable = destination_dir.join(&binary);
    Command::new(&executable)
        .current_dir(&executable.parent().unwrap())
        .spawn()
        .expect("Failed to launch application");
}

fn read_input<T: fmt::Display>(prompt: T) -> String {
    print!("{prompt}");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    input.trim().to_string()
}
