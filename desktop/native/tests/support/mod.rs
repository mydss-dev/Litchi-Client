use std::{
    io::{Read, Write},
    net::TcpStream,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
fn read_exact(socket: &mut TcpStream, count: usize) -> Vec<u8> {
    let mut b = vec![0; count];
    socket.read_exact(&mut b).unwrap();
    b
}
pub fn fixture(mut stream: TcpStream, delivered: Arc<AtomicBool>) {
    // Windows accepted sockets inherit the listener nonblocking mode.
    stream.set_nonblocking(false).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    stream
        .set_write_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let mut hello = [0; 2];
    if stream.read_exact(&mut hello).is_err() {
        return;
    }
    if hello[0] != 5 {
        return;
    }
    read_exact(&mut stream, hello[1] as usize);
    stream.write_all(&[5, 0]).unwrap();
    let header = read_exact(&mut stream, 4);
    let host = match header[3] {
        1 => read_exact(&mut stream, 4),
        3 => {
            let len = read_exact(&mut stream, 1)[0] as usize;
            read_exact(&mut stream, len)
        }
        4 => read_exact(&mut stream, 16),
        _ => return,
    };
    let port = read_exact(&mut stream, 2);
    if (host != [203, 0, 113, 44] && host != b"203.0.113.44") || port != [0, 80] {
        return;
    }
    stream.write_all(&[5, 0, 0, 1, 127, 0, 0, 1, 0, 0]).unwrap();
    let mut request = vec![];
    while !request.ends_with(b"\r\n\r\n") && request.len() < 8192 {
        request.extend(read_exact(&mut stream, 1));
    }
    if !request.starts_with(b"GET /litchi-native-smoke ") {
        return;
    }
    delivered.store(true, Ordering::SeqCst);
    stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 20\r\nConnection: close\r\n\r\nlitchi-real-core-ok!").unwrap();
}
