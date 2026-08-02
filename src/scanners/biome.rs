use std::{path::PathBuf, process::Stdio, thread::sleep, time::Duration};

use anyhow::Ok;
use serde::Deserialize;

use super::{Issue, Scanner, Scanners};

#[derive(Deserialize)]
struct BiomeOutput {
    diagnostics: Vec<Diagnostic>,
}

#[derive(Deserialize)]
struct Diagnostic {
    location: Location,
    message: String,
    category: String,
}

#[derive(Deserialize)]
struct Location {
    path: PathBuf,
    start: Position,
}

#[derive(Deserialize)]
struct Position {
    line: u64,
    column: u64,
}

pub struct BiomeScanner {
    config: Option<BiomeScannerConfig>,
}

pub struct BiomeScannerConfig {}

impl BiomeScanner {
    pub fn new() -> Result<Self, anyhow::Error> {
        std::process::Command::new("biome")
            .arg("start")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;

        for _ in 1..=5 {
            sleep(Duration::from_millis(100));
            let check = std::process::Command::new("biome")
                .args(["check", "--use-server"])
                .output()?;
            if !check.stdout.is_empty() {
                return Ok(Self { config: None });
            }
        }
        Err(anyhow::Error::msg("Biome Daemon failed to start"))
    }

    pub fn configure(&mut self, config: BiomeScannerConfig) {
        self.config = Some(config);
    }
}

impl Scanner for BiomeScanner {
    fn run(&self) -> Result<Vec<Issue>, anyhow::Error> {
        let process_output = std::process::Command::new("biome")
            .args([
                "check",
                "--use-server",
                "--reporter=json",
                "--max-diagnostics=none",
            ])
            .current_dir(std::env::current_dir()?)
            .output()?;

        let output: BiomeOutput = serde_json::from_slice(&process_output.stdout)?;

        let issues: Vec<Issue> = output
            .diagnostics
            .into_iter()
            .map(|f| Issue {
                scanner: self.get_scanner_name(),
                problem_id: f.category,
                message: f.message,
                file: f.location.path,
                line: f.location.start.line,
                column: f.location.start.column,
            })
            .collect();

        Ok(issues)
    }

    fn get_scanner_name(&self) -> Scanners {
        Scanners::Biome
    }
}
