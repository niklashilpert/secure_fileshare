use std::{io::BufReader, net::{TcpListener, TcpStream}, sync::{mpsc::{self, Receiver, Sender}, Arc, Mutex}, thread};

use crate::{packet::{self, Packet}};

pub fn start(port: u16, file_directory: String) {
    // ToDo: Read existing files 
    _ = file_directory;

    let listener = TcpListener::bind(format!("0.0.0.0:{}", port)).unwrap();
        
    let blocked_files: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));

    for connection_attempt in listener.incoming() {
        if let Ok(stream) = connection_attempt {
            let blocked_files_ref = blocked_files.clone(); 
            let _ = thread::spawn(move || { process_client(stream, blocked_files_ref); });
        }
    }
}

fn process_client(stream: TcpStream, blocked_files: Arc<Mutex<Vec<String>>>) {
    println!("[I]: Reading thread started");
    let mut reader = BufReader::new(&stream);
    loop  {
        let _ = blocked_files;
        let packet = packet::read_packet(&mut reader);
        println!("[I]: Packet received: {:?}", packet);
        if matches!(packet, Packet::Terminate) { break; }
    }
    let _ = stream.shutdown(std::net::Shutdown::Both);
    println!("[I]: Reading thread stopped");
}