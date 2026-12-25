//! Print what is in the fortune cookie bowl. `cargo run -p core --example bowl`
fn main() {
    for f in site_core::fortune::bowl() {
        println!("{:>3}  {}  [{}]", f.text.chars().count(), f.text, f.room.id);
    }
}
