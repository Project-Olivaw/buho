//! # buho: the computer side of the desk robot
//!
//! One program: the daemon that owns the robot, the simulator, and the command line that talks to the daemon.

mod claude;
mod cli;
mod client;
mod daemon;
mod home;
mod login;
mod run;

use std::process::ExitCode;

use clap::Parser as _;

fn main() -> ExitCode {
    match cli::Cli::parse().run() {
        Ok(code) => code,
        Err(e) => {
            eprintln!("buho: {e:#}");
            ExitCode::from(3)
        }
    }
}
