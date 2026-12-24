use std::io::{self, Read};

fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();
    if buf.trim().is_empty() { return; }
    println!("| Kind | Path |\n| --- | --- |");
    for line in buf.lines().filter(|l| l.starts_with("+++ b/") || l.ends_with(".idx")) {
        println!("| entry | {} |", line.trim_start_matches("+++ b/"));
    }
}
#[allow(dead_code)]
fn is_flag(s: &str) -> bool { s.starts_with('-') }
