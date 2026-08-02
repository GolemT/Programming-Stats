use crate::scanners::{Scanner, Scanners, get_scanner};

mod scanners;

fn main() {
    println!("Starting process");

    let scanner = get_scanner(Scanners::Biome).unwrap();

    let result = scanner.run().unwrap();

    dbg!(result);
}
