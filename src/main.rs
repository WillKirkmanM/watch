use std::env;
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::Duration;

fn main() {
    // 1. Parse command line arguments (skipping the program name itself)
    let args: Vec<String> = env::args().skip(1).collect();
    
    if args.is_empty() {
        eprintln!("Usage: watch <command>");
        std::process::exit(1);
    }

    // 2. Setup the interval and the command
    let interval = Duration::from_secs(2);
    // Join arguments so things like `watch ls -l | grep foo` work naturally
    let command_string = args.join(" ");

    loop {
        // 3. Clear the terminal screen and move the cursor to the top-left (1,1)
        // \x1B[2J clears the entire screen
        // \x1B[1;1H moves the cursor to row 1, column 1
        print!("\x1B[2J\x1B[1;1H");
        
        // 4. Print the header
        println!("Every {:.1}s: {}\n", interval.as_secs_f32(), command_string);

        // 5. Execute the command
        // We use `sh -c` so that shell built-ins and pipes work correctly
        let mut child = match Command::new("sh")
            .arg("-c")
            .arg(&command_string)
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .spawn()
        {
            Ok(child) => child,
            Err(e) => {
                eprintln!("Failed to start command: {}", e);
                sleep(interval);
                continue;
            }
        };

        // Wait for the command to finish before sleeping
        let _ = child.wait();

        // 6. Wait for the next tick
        sleep(interval);
    }
}