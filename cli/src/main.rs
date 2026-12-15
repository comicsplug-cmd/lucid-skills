#![forbid(unsafe_code)]

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = lucid::run(&args);
    std::process::exit(code);
}
