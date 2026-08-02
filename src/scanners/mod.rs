use biome::BiomeScanner;
use std::path::PathBuf;

mod biome;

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
}

pub fn get_scanner(scanner_name: Scanners) -> Result<impl Scanner, anyhow::Error> {
    match scanner_name {
        Scanners::Biome => Ok(BiomeScanner::new()?),
    }
}
