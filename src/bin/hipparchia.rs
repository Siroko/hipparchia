//! Run any example sketch by name:
//!
//! ```text
//! hipparchia rectangle          # after cargo install --path .
//! cargo run --bin hipparchia -- rectangle   # from the repo
//! hipparchia --list             # show all available sketches
//! ```
//!
//! Every file in examples/*.rs is embedded as a module (see build.rs) and its
//! `main()` is called for the matching name.

mod sketches {
    include!(concat!(env!("OUT_DIR"), "/sketches.rs"));
}

fn main() {
    let arg = std::env::args().nth(1);
    match arg.as_deref() {
        Some("--list") | Some("-l") => {
            for n in sketches::names() {
                println!("{n}");
            }
        }
        Some("--help") | Some("-h") => {
            eprintln!("usage: hipparchia <sketch>\n       hipparchia --list");
        }
        Some(name) => {
            // so exported GIFs are named after the sketch, not after this binary
            std::env::set_var("HIPPARCHIA_SKETCH_NAME", name);
            if !sketches::run(name) {
                eprintln!("unknown sketch: {name}\navailable sketches:");
                for n in sketches::names() {
                    eprintln!("  {n}");
                }
                std::process::exit(1);
            }
        }
        None => {
            eprintln!("usage: hipparchia <sketch>\n       hipparchia --list");
            std::process::exit(2);
        }
    }
}
