use std::{env::args, io::{self, BufRead, BufReader, Write}, net::{TcpListener, TcpStream}};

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
        Ok((socket, addr)) => {
            let mut socket2 = socket.try_clone().unwrap();
            println!("new client: {addr:?}");
            let mut reader = BufReader::new(socket);
            let mut line = String::new();
            loop {
                line.clear();
                let n = reader.read_line(&mut line).unwrap();
                if line.trim() == "/exit" || n == 0 {
                    println!("client exited");
                    break;
                }
                println!("got: {line}");
            }
        },
        Err(e) => println!("unable to connect: {e:?}")
    }
}

fn connect() {
    if let Ok(mut stream) = TcpStream::connect("127.0.0.1:7870") {
        println!("connected to the host");
        loop {
            let mut message = String::new();
            io::stdin().read_line(&mut message).unwrap();
            println!("you typed: {message}");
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

