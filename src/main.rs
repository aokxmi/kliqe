use std::{env::args, io::{self, BufRead, BufReader, Read, Write}, net::{TcpListener, TcpStream}, thread};

fn main() {
    let arg: Vec<String> = args().collect();

    if arg.len() < 2 {
        println!("usage: {} <arg 1>", arg[0]);
        std::process::exit(1);
    }
   
    match arg[1].as_str() {
        "host" => host(),
        "connect" => connect(),
        _ => {
            println!("usage: {} <arg 1>", arg[0]);
            std::process::exit(1)
        }
    }
}


fn host() {
    let listener = TcpListener::bind("127.0.0.1:7870").unwrap();
    match listener.accept() {
        Ok((mut socket, addr)) => {
            println!("connected to {addr:?}");
            chat(socket.try_clone().unwrap());
            loop {
                let mut message = String::new();
                io::stdin().read_line(&mut message).unwrap();
                println!("sent: {message}");
                writeln!(socket,"{}",message.trim()).unwrap();
                if message.trim() == "/exit" {
                    println!("quitting");
                    break;
                }
            }
        },
        Err(e) => println!("unable to connect: {e:?}")
    }
}

fn connect() {
    if let Ok(mut stream) = TcpStream::connect("127.0.0.1:7870") {
        println!("connected to the host");
        chat(stream.try_clone().unwrap());
        loop {
            let mut message = String::new();
            io::stdin().read_line(&mut message).unwrap();
            println!("sent: {message}");
            writeln!(stream,"{}",message.trim()).unwrap();
            if message.trim() == "/exit" {
                println!("quitting");
                break;
            }
        }
    } else {
        println!("Couldn't connect to server...");
    }
}


fn chat(stream: TcpStream) {
    let stream_second = stream.try_clone().unwrap();
    thread::spawn( move || {
        let mut reader = BufReader::new(stream_second);
        let mut line = String::new();
        loop {
            line.clear();
            let n = reader.read_line(&mut line).unwrap();
            if line.trim() == "/exit" || n == 0 {
                println!("client exited");
                std::process::exit(1);
            }
            println!("received: {line}");
        }
    });
}

fn send_msg(stream: &mut TcpStream, msg: &[u8]) {
    let len = msg.len() as u32;
    stream.write_all(&len.to_be_bytes()).unwrap();
    stream.write_all(msg).unwrap();
}

fn rec_msg(stream: &mut TcpStream) -> Option<Vec<u8>> {
    
    
    let mut len_buf = [0u8; 4];
    if stream.read_exact(&mut len_buf).is_err() {
        return None;
    }
    let len = u32::from_be_bytes(len_buf) as usize;

    let mut len_final = vec![0u8; len];
    if stream.read_exact(&mut len_final).is_err() {
        return None;
    }
    return Some(len_final);

}
