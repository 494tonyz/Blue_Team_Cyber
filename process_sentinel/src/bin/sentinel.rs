
use std::collections::HashMap;
use std::thread;
use std::time::Duration;

use sysinfo::System;

fn main() {
    let mut system = System::new_all()
    .expect("Failed to initialize system monitor");

    let mut previous_processes: HashMap<u32, String> = HashMap::new();
    let mut first_scan = true;

    println!("==============================================");
    println!("          PROCESS SENTINEL v1.0");
    println!("       WINDOWS ENDPOINT MONITOR");
    println!("==============================================");

    println!("[INFO] Initializing process monitor...");

    loop {
        // Refresh Windows process information
        system.refresh_all();

        // Collect current processes
        let mut current_processes: HashMap<u32, String> = HashMap::new();

        let mut process_list: Vec<(u32, String)> = system
            .processes()
            .iter()
            .map(|(pid, process)| {
                (
                    pid.as_u32(),
                    process.name().to_string_lossy().into_owned(),
                )
            })
            .collect();

        // Sort processes by PID
        process_list.sort_by_key(|process| process.0);

        for (pid, name) in &process_list {
            current_processes.insert(*pid, name.clone());
        }

        println!("\n==============================================");
        println!("[SCAN] Windows Process Monitoring");
        println!("[INFO] Total Processes: {}", process_list.len());
        println!("==============================================");

        println!("{:<12} {}", "PID", "PROCESS NAME");
        println!("----------------------------------------------");

        // Display all processes
        for (pid, name) in &process_list {
            println!("{:<12} {}", pid, name);
        }

        println!("----------------------------------------------");

        // Detect new processes
        if !first_scan {
            println!("\n[SECURITY EVENT] Process Changes:");

            let mut found_new = false;

            for (pid, name) in &current_processes {
                if !previous_processes.contains_key(pid) {
                    println!("[NEW PROCESS] PID: {} | {}", pid, name);
                    found_new = true;
                } else if previous_processes.get(pid) != Some(name) {
                    println!(
                        "[CHANGED] PID: {} | {}",
                        pid, name
                    );
                    found_new = true;
                }
            }

            if !found_new {
                println!("[NORMAL] No new processes detected.");
            }
        } else {
            println!("[INFO] Initial scan completed.");
            first_scan = false;
        }

        previous_processes = current_processes;

        println!("\n[STATUS] MONITORING ACTIVE");
        println!("[INFO] Next scan in 3 seconds.");
        println!("[INFO] Press CTRL+C to exit.");

        thread::sleep(Duration::from_secs(3));
    }
}
