// Generates the sketch registry for src/bin/hipparchia.rs: one module per
// examples/*.rs (include!) plus a name -> main() dispatch table.
use std::env;
use std::fs;
use std::path::Path;

fn main() {
    let manifest = env::var("CARGO_MANIFEST_DIR").unwrap();
    let exdir = Path::new(&manifest).join("examples");
    let mut names: Vec<String> = fs::read_dir(&exdir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".rs"))
        .map(|n| n[..n.len() - 3].to_string())
        .collect();
    names.sort();

    let outdir = env::var("OUT_DIR").unwrap();
    let srcdir = Path::new(&outdir).join("sketch_src");
    fs::create_dir_all(&srcdir).unwrap();

    let mut mods = String::new();
    let mut arms = String::new();
    for n in &names {
        // `//!` inner doc comments are not allowed through include! inside a
        // mod block — rewrite them to plain `//` comments in the copied source
        let src = fs::read_to_string(exdir.join(format!("{n}.rs"))).unwrap();
        let src = src
            .lines()
            .map(|l| {
                if l.trim_start().starts_with("//!") {
                    l.replacen("//!", "//", 1)
                } else if l.contains("fn main(") {
                    l.replacen("fn main(", "pub fn main(", 1)
                } else {
                    l.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        let copy = srcdir.join(format!("{n}.rs"));
        fs::write(&copy, src).unwrap();
        mods.push_str(&format!(
            "pub mod {n} {{ include!(\"{}\"); }}\n",
            copy.display()
        ));
        arms.push_str(&format!("        \"{n}\" => {{ self::{n}::main(); true }},\n"));
    }
    let names_arr = names
        .iter()
        .map(|n| format!("\"{n}\""))
        .collect::<Vec<_>>()
        .join(", ");
    let out = format!(
        "{mods}\npub fn names() -> &'static [&'static str] {{ &[{names_arr}] }}\n\n\
         pub fn run(name: &str) -> bool {{\n    match name {{\n{arms}        _ => false,\n    }}\n}}\n"
    );
    fs::write(Path::new(&outdir).join("sketches.rs"), out).unwrap();
    println!("cargo:rerun-if-changed=examples");
}
