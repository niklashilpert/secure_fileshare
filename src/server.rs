use std::{io::{BufRead, BufReader, Error, ErrorKind, Read}, net::{TcpListener, TcpStream}, sync::{Arc, Mutex}, thread};

use chrono::Utc;

const SENDER_PREFIX: u8 = 0xA1;
const RECEIVER_PREFIX: u8 = 0xB2;

const BUFFER_SIZE: usize = 1024; 

enum ClientType {
    Sender,
    Receiver
}

struct SendHeader {
    filename: String,
    expiry: chrono::DateTime<Utc>,
    length: u64,
}

struct RecvHeader {
    filename: String,
}

/// Starts a SFS server on the given port.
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

/// Processes the client after it was accepted by the socket.
fn process_client(stream: TcpStream, blocked_files: Arc<Mutex<Vec<String>>>) {
    let mut reader = BufReader::new(&stream);

    let header_type_result = extract_client_type(&mut reader);

    match header_type_result {
        Ok(header_type) => {
            match header_type {
                ClientType::Sender => process_sender(reader, blocked_files),
                ClientType::Receiver => process_receiver(reader, blocked_files),
            }
        },
        Err(e) => println!("{}", e),
    }

    let _ = stream.shutdown(std::net::Shutdown::Both);
}

/// Checks whether the next bit in the stream is a client type and returns it if it is.
fn extract_client_type(reader: &mut BufReader<&TcpStream>) -> Result<ClientType, Error> {
    let mut header_type_buf: [u8; 1] = [0; 1];
    reader.read_exact(&mut header_type_buf)?;
    return match header_type_buf[0] {
        SENDER_PREFIX => Ok(ClientType::Sender),
        RECEIVER_PREFIX => Ok(ClientType::Receiver),
        _ => Err(Error::new(ErrorKind::InvalidData, "Client type could not be determined.")),
    }
}


/// Processes the client after it was determined that it wants to send a file.
fn process_sender(mut reader: BufReader<&TcpStream>, blocked_files: Arc<Mutex<Vec<String>>>) {
    let header_result = read_sender_header(&mut reader);
    if let Err(e) = header_result { 
        println!("{}", e); 
        return; 
    }
    let header = header_result.unwrap();

    // ToDo:: Implement file availability checks and transfer


}

/// Processes the client after it was determined that it wants to receive a file.
fn process_receiver(mut reader: BufReader<&TcpStream>, blocked_files: Arc<Mutex<Vec<String>>>) {
    let header_result = read_receiver_header(&mut reader);
    if let Err(e) = header_result { 
        println!("{}", e); 
        return; 
    }
    let header = header_result.unwrap();

    // ToDo:: Implement file availability checks and transfer

}

fn read_sender_header(reader: &mut BufReader<&TcpStream>) -> Result<SendHeader, Error> {
    let mut filename = String::new();
    let mut expiry_str = String::new();
    let mut length_str = String::new();
    reader.read_line(&mut filename)?;
    reader.read_line(&mut expiry_str)?;
    reader.read_line(&mut length_str)?;

    if let Ok(timestamp) = expiry_str.parse::<i64>() {
        if let Some(expiry) = chrono::DateTime::from_timestamp_millis(timestamp) {
            if let Ok(length) = length_str.parse::<u64>() {
                return Ok(SendHeader { filename, expiry, length })
            }
            return Err(Error::new(ErrorKind::InvalidData, "File length string is not a number."))
        }
        return Err(Error::new(ErrorKind::InvalidData, "Expiry timestamp is out of bounds."))
    }
    return Err(Error::new(ErrorKind::InvalidData, "Expiry string is not a unix timestamp."))
}

fn read_receiver_header(reader: &mut BufReader<&TcpStream>) -> Result<RecvHeader, Error> {
    let mut filename = String::new();
    reader.read_line(&mut filename)?;
    return Ok(RecvHeader { filename });
}