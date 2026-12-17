use std::io::{self, Write};
use std::process::ExitCode;

use clap::Parser;

use mazo::cli::Cli;

fn main() -> ExitCode {
    let cli = Cli::parse();
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(err) => {
            let _ = writeln!(
                io::stderr(),
                "error[io]: cannot determine current directory: {err}"
            );
            return ExitCode::from(1);
        }
    };

    let output = mazo::execute(&cli, &cwd);

    if !output.stdout.is_empty() {
        let mut stdout = io::stdout().lock();
        if let Err(err) = stdout
            .write_all(output.stdout.as_bytes())
            .and_then(|()| stdout.flush())
        {
            if err.kind() == io::ErrorKind::BrokenPipe {
                return ExitCode::from(0);
            }
            let _ = writeln!(io::stderr(), "error[io]: cannot write to stdout: {err}");
            return ExitCode::from(1);
        }
    }

    if !output.stderr.is_empty() {
        let mut stderr = io::stderr().lock();
        let _ = stderr
            .write_all(output.stderr.as_bytes())
            .and_then(|()| stderr.flush());
    }

    ExitCode::from(output.code)
}
