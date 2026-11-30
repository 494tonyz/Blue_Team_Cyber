
use std::io::{self, Write};
use std::process::Command;
use std::{thread, time::Duration};

fn main() {
    println!("==============================================");
    println!("       BLUE TEAM - WINDOWS PORT MONITOR");
    println!("==============================================");

    println!("Monitoring TCP LISTENING ports...");
    println!("Press ENTER to stop.\n");

    loop {
        print!("\x1B[2J\x1B[H");

        println!("==============================================");
        println!("             TCP PORT MONITOR");
        println!("==============================================");

        let output = Command::new("netstat")
            .args(["-ano", "-p", "tcp"])
            .output();

        match output {
            Ok(result) => {
                let data = String::from_utf8_lossy(&result.stdout);

                println!(
                    "{:<25} {:<10} {:<15} {:<10}",
                    "LOCAL ADDRESS", "PORT", "STATE", "PID"
                );

                println!("{}", "-".repeat(65));

                for line in data.lines() {
                    let parts: Vec<&str> = line.split_whitespace().collect();

                    if parts.len() >= 5 && parts[3] == "LISTENING" {
                        let local = parts[1];
                        let state = parts[3];
                        let pid = parts[4];

                        let port = local
                            .rsplit(':')
                            .next()
                            .unwrap_or("UNKNOWN");

                        println!(
                            "{:<25} {:<10} {:<15} {:<10}",
                            local, port, state, pid
                        );
                    }
                }
            }

            Err(error) => {
                println!("Error: {}", error);
            }
        }

        println!("\nRefresh interval: 3 seconds");
        println!("Press ENTER to exit.");

        io::stdout().flush().unwrap();

        thread::sleep(Duration::from_secs(3));
    }
}
