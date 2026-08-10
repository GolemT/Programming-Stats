use std::path::PathBuf;

use crate::scanners::{Issue, Scanner};

pub struct TscScanner {}

impl TscScanner {
    pub fn new() -> Self {
        Self {}
    }
}

impl Scanner for TscScanner {
    fn run(&self) -> Result<Vec<Issue>, anyhow::Error> {
        let dir = std::env::current_dir()?;
        let mut configs: Vec<PathBuf> = vec![];
        let path_to_config = dir.try_exists()?;
        let output = std::process::Command::new("tsc")
            .args(["--noEmit", "--pretty", "false"])
            .output()?;

        let collected_output = String::from_utf8(output.stdout)?;

        let findings = collected_output
            .lines()
            .map(|f| Issue {
                scanner: self.get_scanner_name(),
                message: String::from(""),
                problem_id: String::from(""),
                column: 0,
                file: PathBuf::from(""),
                line: 0,
            })
            .collect();

        Ok(findings)
    }

    fn get_scanner_name(&self) -> super::Scanners {
        super::Scanners::Tsc
    }
}
