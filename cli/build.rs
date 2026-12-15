#![forbid(unsafe_code)]
use std::path::{Path, PathBuf};

fn collect_rerun(dir: &Path) {
    println!("cargo:rerun-if-changed={}", dir.display());
    if let Ok(rd) = std::fs::read_dir(dir) {
        let mut entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
        entries.sort();
        for p in entries {
            if p.is_dir() {
                collect_rerun(&p);
            } else {
                println!("cargo:rerun-if-changed={}", p.display());
            }
        }
    }
}

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let root = manifest.parent().expect("workspace root").to_path_buf();
    let corpus = root.join("corpus");
    collect_rerun(&corpus);
    println!("cargo:rerun-if-changed=harnesses.json");
    println!("cargo:rerun-if-changed=templates");

    // Fail-closed: an invalid corpus cannot be compiled into a binary (DELIVERY.md §1).
    let blob = match lucid_core::pack::build_corpus(&corpus) {
        Ok(b) => b,
        Err(errs) => {
            for e in &errs {
                eprintln!("lucid build: corpus gate failed: {}", e);
            }
            panic!(
                "embedded corpus failed the gate ({} error(s)); fix the store before building",
                errs.len()
            );
        }
    };
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    std::fs::write(out.join("corpus.bin"), &blob).expect("write corpus.bin");
    println!(
        "cargo:rerun-if-changed={}",
        out.join("corpus.bin").display()
    );
}
