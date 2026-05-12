use std::io::{self, Write};

use utahclaw::AmbientAssistant;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let brain_path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "local_state.utah".to_string());

    let mut assistant = AmbientAssistant::spawn(&brain_path)?;
    println!("UtahClaw online. Brain: {brain_path}");
    println!("Prefix persona updates with: Core Directive Update:");
    println!("Type exit or Ctrl+C to quit.\n");

    loop {
        print!("> ");
        io::stdout().flush()?;
        let mut line = String::new();
        let n = io::stdin().read_line(&mut line)?;
        if n == 0 {
            break;
        }
        let line = line.trim_end();
        if line.eq_ignore_ascii_case("exit") || line.eq_ignore_ascii_case("quit") {
            break;
        }
        if line.is_empty() {
            continue;
        }
        match assistant.process_intent(line) {
            Ok(out) => println!("{out}\n"),
            Err(e) => eprintln!("error: {e}\n"),
        }
    }

    Ok(())
}
