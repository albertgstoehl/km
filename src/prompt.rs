use std::io::{self, Write};
use anyhow::Result;

/// Prompt user with a question and return their input
pub fn prompt_user(question: &str, default: Option<&str>) -> Result<String> {
    print!("{}", question);
    if let Some(def) = default {
        print!(" [default: {}]", def);
    }
    print!(": ");
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    let input = input.trim();

    if input.is_empty() {
        if let Some(def) = default {
            return Ok(def.to_string());
        }
    }

    Ok(input.to_string())
}

/// Prompt user for a choice from a list of options
pub fn prompt_choice(question: &str, options: &[&str]) -> Result<String> {
    loop {
        print!("{} [{}]: ", question, options.join("/"));
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let input = input.trim().to_lowercase();

        if options.iter().any(|&opt| opt.to_lowercase() == input) {
            return Ok(input);
        }

        println!("Invalid choice. Please enter one of: {}", options.join(", "));
    }
}

/// Expand tilde in path to home directory
pub fn expand_tilde(path: &str) -> String {
    if path.starts_with("~/") {
        if let Some(home) = dirs::home_dir() {
            return path.replacen("~", home.to_str().unwrap(), 1);
        }
    }
    path.to_string()
}
