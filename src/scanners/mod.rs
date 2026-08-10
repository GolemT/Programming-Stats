use anyhow::Ok;
use biome::BiomeScanner;
use std::path::PathBuf;
use tsc::TscScanner;

mod biome;
mod tsc;

pub trait Scanner {
    fn run(&self) -> Result<Vec<Issue>, anyhow::Error>;
    fn get_scanner_name(&self) -> Scanners;
}

#[derive(Debug)]
pub struct Issue {
    scanner: Scanners,
    message: String,
    problem_id: String,
    file: PathBuf,
    line: u64,
    column: u64,
}

#[derive(Debug)]
pub enum Scanners {
    Biome,
    Tsc,
}

pub fn get_scanner(scanner_name: Scanners) -> Result<Box<dyn Scanner>, anyhow::Error> {
    match scanner_name {
        Scanners::Biome => Ok(Box::new(BiomeScanner::new()?)),
        Scanners::Tsc => Ok(Box::new(TscScanner::new())),
    }
}
