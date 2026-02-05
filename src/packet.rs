use std::{io::{BufRead, BufReader, Write}, net::TcpStream};

use serde::{Deserialize, Serialize};


#[derive(Serialize, Deserialize, Debug)]
pub enum Packet {
    Terminate,
    IllegalPacket,
}


pub fn read_packet(reader: &mut BufReader<&TcpStream>) -> Packet {
    let mut buf: String = String::new();
    let _ = reader.read_line(&mut buf);
    
    serde_json::from_str(buf.trim()).unwrap_or(Packet::Terminate)
}

pub fn write_packet(stream: &mut TcpStream, packet: &Packet) -> Result<(), std::io::Error> {
    stream.write_all(format!("{}\n", serde_json::to_string(packet).unwrap()).as_bytes())
}