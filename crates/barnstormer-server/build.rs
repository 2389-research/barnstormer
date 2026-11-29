// ABOUTME: Tracks the web assets embedded by the standalone server.
// ABOUTME: Directory tracking makes Cargo rebuild when files are added or removed.

fn main() {
    println!("cargo:rerun-if-changed=../../static");
}
