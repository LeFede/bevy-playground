use colored::*;

pub fn log_ok(message: &str) {
    println!("{}", format!("🔹{}", message).green().italic());
}

pub fn log_err(message: &str) {
    println!("{}", format!("🔹{}", message).red().italic());
}

pub fn log_warn(message: &str) {
    println!("{}", format!("🔹{}", message).yellow().italic());
}
