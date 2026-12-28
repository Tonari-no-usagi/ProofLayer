use std::process::ExitCode;

fn main() -> ExitCode {
    if std::env::args_os().len() > 1 {
        eprintln!("ProofLayer does not support commands or options yet.");
        return ExitCode::FAILURE;
    }

    println!("ProofLayer {} (prototype)", env!("CARGO_PKG_VERSION"));
    ExitCode::SUCCESS
}
