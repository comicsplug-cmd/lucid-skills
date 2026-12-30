use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .expect("runtime/tools/framework-codegen is three levels below repo root")
        .to_path_buf()
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = match args.as_slice() {
        [flag] if flag == "--write" => "write",
        [flag] if flag == "--check" => "check",
        [] => "write",
        _ => return Err("usage: lucid-framework-codegen [--write | --check]".to_string()),
    };
    let root = repo_root();
    let proto_path = root.join("schema/lucid.proto");
    let out_path = root.join("runtime/core/src/v1/generated.rs");
    let proto_bytes =
        std::fs::read(&proto_path).map_err(|e| format!("read {}: {e}", proto_path.display()))?;
    let generated = lucid_framework_codegen::generate_v1(&proto_bytes)?;
    match mode {
        "write" => {
            std::fs::write(&out_path, generated.as_bytes())
                .map_err(|e| format!("write {}: {e}", out_path.display()))?;
            println!("wrote {}", out_path.display());
        }
        "check" => {
            let current = std::fs::read_to_string(&out_path).map_err(|e| {
                format!(
                    "read {} (run lucid-framework-codegen --write): {e}",
                    out_path.display()
                )
            })?;
            if current != generated {
                return Err(format!(
                    "{} is out of sync with schema/lucid.proto; run `cargo run -p lucid-framework-codegen -- --write`",
                    out_path.display()
                ));
            }
            println!("codegen sync OK: {}", out_path.display());
        }
        _ => unreachable!(),
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("lucid-framework-codegen: {msg}");
            ExitCode::FAILURE
        }
    }
}
