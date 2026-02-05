use clap::Parser;

use crate::cmd::{SecureFileShare, Command};

mod server;
mod packet;
mod cmd;
mod send;
mod recv;


fn main() {
    let args = SecureFileShare::parse();
    match args.command {
        Some(cmd) => process_command(cmd),
        None => println!("Invalid commandline arguments. Try with --help."),
    }
}

/// Performs the action with is requested in the commandline arguments.
fn process_command(cmd: Command) {
    match cmd {
        Command::Server(server_args) => server::start(server_args.port, server_args.directory),
        Command::Send(file_args) => send::send(file_args.address, file_args.file, file_args.password),
        Command::Recv(file_args) => recv::receive(file_args.address, file_args.file, file_args.password),
    }
}
