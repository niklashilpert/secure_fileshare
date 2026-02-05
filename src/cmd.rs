
use clap::{arg, command, Args, Parser};

#[derive(Parser)]
#[command(name = "sfs")]
pub struct SecureFileShare {
    #[command(subcommand)]
    pub command: Option<Command>
}

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub enum Command {
    /// Starts a SFS server
    #[command(name = "server")]
    Server(ServerArgs),

    /// Tries to send a file to a SFS server
    #[command(name = "send")]
    Send(FileArgs),

    /// Tries to receive a file from a SFS server
    #[command(name = "recv")]
    Recv(FileArgs),
}


#[derive(Args)]
pub struct ServerArgs {
    /// The port the server should run on
    #[arg(short, long)]
    pub port: u16,

    /// The directory where the sent files will be stored
    #[arg(short, long)]
    pub directory: String
}

#[derive(Args)]
pub struct FileArgs {
    /// Address of the server (<ip>:<port>)
    #[arg(short, long)]
    pub address: String,
    
    /// The file to be sent
    #[arg(short, long)]
    pub file: String,

    /// The password used for symmetric encryption
    #[arg(short, long)]
    pub password: String,
}