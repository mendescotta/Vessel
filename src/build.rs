// SPDX-License-Identifier: GPL-3.0-or-later
use crate::error::Error;
use std::io::{self, BufRead, BufReader};
use std::process::Command;

/// Runs a program to its end and reports each line that it prints.
pub fn run(command: Command, report: impl Fn(String)) -> Result<(), Error> {
    let program = command.get_program().to_string_lossy().into_owned();
    let result = follow(command, report);
    let status = result.map_err(|source| Error::Start { program, source })?;
    if status.success() {
        Ok(())
    } else {
        Err(Error::Exit(status.code()))
    }
}

fn follow(mut command: Command, report: impl Fn(String)) -> io::Result<std::process::ExitStatus> {
    let (output, writer) = io::pipe()?;
    let mut child = command.stdout(writer.try_clone()?).stderr(writer).spawn()?;
    // The output only ends when nobody can write to it any more.
    drop(command);
    let mut output = BufReader::new(output);
    let mut line = Vec::new();
    while output.read_until(b'\n', &mut line)? > 0 {
        report(String::from_utf8_lossy(&line).trim_end_matches('\n').into());
        line.clear();
    }
    child.wait()
}
