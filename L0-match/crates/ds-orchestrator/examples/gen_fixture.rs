//! Writes the seed-42 fixture used by the trace regression.

use ds_fixtures::match_fixture;
use std::fs::File;
use std::io::BufWriter;

fn main() {
    let m = match_fixture(42).expect("fixture");
    let file = File::create("fixture_42.json").expect("create file");
    let writer = BufWriter::new(file);
    serde_json::to_writer_pretty(writer, &m).expect("serialize");
    println!("Written fixture_42.json");
}
