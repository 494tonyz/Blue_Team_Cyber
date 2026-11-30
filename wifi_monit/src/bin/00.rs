
use std::io::{self, Write};
use std::process::Command;
use std::{thread, time::Duration};

fn main() {
    println!("==========================================");
    println!("          BLUE TEAM - WIFI MONITOR");
    println!("==========================================");
    println!("Press ENTER to stop monitoring.");

    loop {
        print!("\x1B[2J\x1B[H");

        println!("==========================================");
        println!("              WIFI MONITOR");
        println!("==========================================");

        let output = Command::new("netsh")
            .args(["wlan", "show", "interfaces"])
            .output();

        match output {
            Ok(result) => {
                let data = String::from_utf8_lossy(&result.stdout);

                if !result.status.success() {
                    println!("Unable to read WiFi information.");
                } else {
                    for line in data.lines() {
                        let line = line.trim();

                        if line.starts_with("Name")
                            || line.starts_with("Description")
                            || line.starts_with("State")
                            || line.starts_with("SSID")
                            || line.starts_with("BSSID")
                            || line.starts_with("Signal")
                            || line.starts_with("Radio type")
                            || line.starts_with("Channel")
                            || line.starts_with("Receive rate")
                            || line.starts_with("Transmit rate")
                        {
                            println!("{}", line);
                        }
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
