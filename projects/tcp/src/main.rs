use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

fn handle_clients(mut stream: TcpStream) {
    // This is a buffer to read data from the client
    let mut buffer = [0; 1024];
    // this line reads data from the stream and stores it in the buffer
    stream
        .read(&mut buffer).
        expect("Could not read from client");
    let request = String::from_utf8_lossy(&buffer[..]);
    println!("Received Request: {}", request);
    let response = "Hell"
}




fn main() {
    println!("Hello, world!");
}
