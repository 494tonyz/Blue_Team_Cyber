
use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;
use std::time::Duration;

fn main() {
    println!("==========================================");
    println!("       BLUE TEAM - TCP CLIENT");
    println!("==========================================");

    // Server configuration
    let mut ip = String::new();
    let mut port = String::new();

    print!("Server IP   : ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut ip).unwrap();

    print!("Server Port : ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut port).unwrap();

    let address = format!(
        "{}:{}",
        ip.trim(),
        port.trim()
    );

    println!("\nConnecting to {} ...", address);

    // Connect to TCP server
    let stream = match TcpStream::connect(&address) {
        Ok(stream) => {
            println!("[CONNECTED] TCP connection established.");
            stream
        }
        Err(error) => {
            println!("[ERROR] Connection failed: {}", error);
            println!("\nPress ENTER to exit.");
            let mut wait = String::new();
            io::stdin().read_line(&mut wait).unwrap();
            return;
        }
    };

    // Configure timeout
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();

    // Clone connection for reading
    let read_stream = match stream.try_clone() {
        Ok(s) => s,
        Err(error) => {
            println!("[ERROR] Cannot clone stream: {}", error);
            return;
        }
    };

    let mut reader = BufReader::new(read_stream);
    let mut writer = stream;

    println!("\n==========================================");
    println!("             TCP CHAT MODE");
    println!("==========================================");
    println!("Type a message and press ENTER.");
    println!("Type 'exit' to disconnect.\n");

    let stdin = io::stdin();

    loop {
        let mut message = String::new();

        print!("CLIENT > ");
        io::stdout().flush().unwrap();

        if stdin.read_line(&mut message).is_err() {
            println!("[ERROR] Cannot read input.");
            break;
        }

        let message = message.trim();

        if message.is_empty() {
            continue;
        }

        if message.eq_ignore_ascii_case("exit") {
            println!("\n[DISCONNECTED] Closing TCP connection.");
            break;
        }

        // Send message to server
        if let Err(error) = writer.write_all(
            format!("{}\n", message).as_bytes()
        ) {
            println!("[ERROR] Send failed: {}", error);
            break;
        }

        // Receive server response
        let mut response = String::new();

        match reader.read_line(&mut response) {
            Ok(0) => {
                println!("[SERVER] Server closed the connection.");
                break;
            }

            Ok(_) => {
                println!("SERVER > {}", response.trim());
            }

            Err(error)
                if error.kind() == io::ErrorKind::TimedOut
                    || error.kind() == io::ErrorKind::WouldBlock =>
            {
                println!("[TIMEOUT] No server response within 5 seconds.");
            }

            Err(error) => {
                println!("[ERROR] Receive failed: {}", error);
                break;
            }
        }
    }

    println!("\nTCP CLIENT TERMINATED.");
    println!("Press ENTER to close.");

    let mut wait = String::new();
    io::stdin().read_line(&mut wait).unwrap();
}
