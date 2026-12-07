//! `aak-order-keygen` — CLI harness for the order protection key format.
//!
//! The desktop helper uses the same library. The CLI is intentionally small and prints no
//! secret: the generated password is only written to `recovery.json`.

use std::path::PathBuf;
use std::process::ExitCode;

use aak_order_keygen::{generate_order_key, write_recovery_bundle, OrderKeygenError};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(OrderKeygenError::Usage) => {
            print_usage();
            ExitCode::from(2)
        }
        Err(error) => {
            eprintln!("aak-order-keygen: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), OrderKeygenError> {
    let mut arguments = std::env::args().skip(1);
    let command = arguments.next().ok_or(OrderKeygenError::Usage)?;
    if matches!(command.as_str(), "--help" | "-h") {
        print_usage();
        return Ok(());
    }
    if command != "generate" {
        return Err(OrderKeygenError::Usage);
    }

    let mut order_id = None;
    let mut output = PathBuf::from(".");
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--order-id" => order_id = arguments.next(),
            "--out" => output = PathBuf::from(arguments.next().ok_or(OrderKeygenError::Usage)?),
            "--help" | "-h" => {
                print_usage();
                return Ok(());
            }
            _ => return Err(OrderKeygenError::Usage),
        }
    }

    let order_id = order_id.ok_or(OrderKeygenError::Usage)?;
    let key = generate_order_key()?;
    let paths = write_recovery_bundle(&output, &order_id, &key)?;

    println!("public key: {}", key.public_key);
    println!("recovery: {}", paths.recovery.display());
    println!("identity: {}", paths.identity.display());
    println!("Keep recovery.json offline: it contains the order password.");
    Ok(())
}

fn print_usage() {
    eprintln!("usage: aak-order-keygen generate --order-id <id> [--out <dir>]");
    eprintln!();
    eprintln!("Writes order-public.age, order-identity.age, and recovery.json.");
    eprintln!("The generated password is only written to recovery.json.");
}
