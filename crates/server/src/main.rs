//! The headless server program, built from the library `server`, which holds nothing else but its
//! own start (N-SERVER.001, N-SERVER.023).
//!
//! First version (task PP1-13): the program ends with the exit code 1 and writes nothing to its
//! standard output if it is started with more than one argument (part (c) of N-SERVER.023). The
//! start with no argument needs the network transport (`N3-network-online-services.md`), and the
//! start with the path of a match file needs the reading of a match file (A-CI.041) and the server
//! started without clients (A-CI.043); neither is built, so the program names the missing part on
//! its standard error and ends with the exit code 1.

use std::process::ExitCode;

/// Rule: N-SERVER.023
fn main() -> ExitCode {
    let arguments = std::env::args_os().skip(1).count();
    if arguments > 1 {
        return ExitCode::FAILURE;
    }
    if arguments == 0 {
        eprintln!("server: the network transport (N3-network-online-services.md) is not built yet");
    } else {
        eprintln!("server: the reading of a match file (A-CI.041, A-CI.043) is not built yet");
    }
    ExitCode::FAILURE
}
