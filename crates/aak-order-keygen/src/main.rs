//! `aak-order-keygen` — CLI harness for the order protection key format.
//!
//! The desktop helper uses the same library. The CLI is intentionally small and prints no
//! secret: the generated password is only written to `recovery.json`.

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use aak_order_keygen::{
    encrypt_order_for_public_key, generate_order_key, write_recovery_bundle, OrderKeygenError,
};

const MAX_PAYLOAD_BYTES: usize = 1024 * 1024;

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
    match command.as_str() {
        "generate" => generate(arguments),
        "encrypt" => encrypt(arguments),
        "--help" | "-h" => {
            print_usage();
            Ok(())
        }
        _ => Err(OrderKeygenError::Usage),
    }
}

fn generate(mut arguments: impl Iterator<Item = String>) -> Result<(), OrderKeygenError> {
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

fn encrypt(mut arguments: impl Iterator<Item = String>) -> Result<(), OrderKeygenError> {
    let mut public_key = None;
    let mut public_key_file = None;
    let mut input = None;
    let mut output = None;
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--public-key" => public_key = arguments.next(),
            "--public-key-file" => public_key_file = arguments.next(),
            "--in" => input = arguments.next(),
            "--out" => output = arguments.next(),
            "--help" | "-h" => {
                print_usage();
                return Ok(());
            }
            _ => return Err(OrderKeygenError::Usage),
        }
    }

    if public_key.is_some() && public_key_file.is_some() {
        return Err(OrderKeygenError::Usage);
    }
    let public_key = match (public_key, public_key_file) {
        (Some(value), None) => value,
        (None, Some(path)) => fs::read_to_string(path)?.trim().to_owned(),
        _ => return Err(OrderKeygenError::Usage),
    };
    let input = PathBuf::from(input.ok_or(OrderKeygenError::Usage)?);
    let output = PathBuf::from(output.ok_or(OrderKeygenError::Usage)?);

    let payload = fs::read(&input)?;
    if payload.len() > MAX_PAYLOAD_BYTES {
        return Err(OrderKeygenError::PayloadTooLarge);
    }
    let ciphertext = encrypt_order_for_public_key(&public_key, &payload)?;
    fs::write(&output, ciphertext)?;
    println!("encrypted: {}", output.display());
    Ok(())
}

fn print_usage() {
    eprintln!("usage:");
    eprintln!("  aak-order-keygen generate --order-id <id> [--out <dir>]");
    eprintln!(
        "  aak-order-keygen encrypt (--public-key <age1...> | --public-key-file <path>) --in <commande.json> --out <commande.age>"
    );
    eprintln!();
    eprintln!("generate writes order-public.age, order-identity.age, and recovery.json.");
    eprintln!("The generated password is only written to recovery.json.");
    eprintln!("encrypt is used by the build pipeline; it needs only the public key.");
}
