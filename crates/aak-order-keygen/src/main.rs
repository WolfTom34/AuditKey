//! `aak-order-keygen` — CLI harness for the order protection key format.
//!
//! The desktop helper uses the same library. The CLI is intentionally small and prints no
//! secret: the generated password is only written to `recovery.json`.

use std::fs;
use std::io::Read;
use std::path::PathBuf;
use std::process::ExitCode;

use aak_order_keygen::{
    decrypt_identity_with_password, decrypt_order_with_identity, encrypt_order_for_public_key,
    generate_order_key, write_recovery_bundle, OrderKeygenError,
};
use zeroize::Zeroizing;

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
        "decrypt" => decrypt(arguments),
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

fn decrypt(mut arguments: impl Iterator<Item = String>) -> Result<(), OrderKeygenError> {
    let mut identity_file = None;
    let mut input = None;
    let mut output = None;
    let mut password_stdin = false;
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--identity-file" => identity_file = arguments.next(),
            "--in" => input = arguments.next(),
            "--out" => output = arguments.next(),
            "--password-stdin" => password_stdin = true,
            "--help" | "-h" => {
                print_usage();
                return Ok(());
            }
            _ => return Err(OrderKeygenError::Usage),
        }
    }
    if !password_stdin {
        return Err(OrderKeygenError::Usage);
    }
    let identity_file = PathBuf::from(identity_file.ok_or(OrderKeygenError::Usage)?);
    let input = PathBuf::from(input.ok_or(OrderKeygenError::Usage)?);
    let output = PathBuf::from(output.ok_or(OrderKeygenError::Usage)?);

    let mut password = Zeroizing::new(String::new());
    std::io::stdin().read_to_string(&mut password)?;
    let password = Zeroizing::new(password.trim_end_matches(['\r', '\n']).to_owned());

    let encrypted_identity = fs::read(&identity_file)?;
    let identity = decrypt_identity_with_password(&encrypted_identity, password.as_str())?;
    let ciphertext = fs::read(&input)?;
    let plaintext = Zeroizing::new(decrypt_order_with_identity(&identity, &ciphertext)?);
    write_private_output(&output, plaintext.as_slice())?;
    println!(
        "decrypted: {} (0600; delete after verification)",
        output.display()
    );
    Ok(())
}

fn write_private_output(path: &std::path::Path, bytes: &[u8]) -> Result<(), OrderKeygenError> {
    use std::io::Write;
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    file.write_all(bytes)?;
    Ok(())
}

fn print_usage() {
    eprintln!("usage:");
    eprintln!("  aak-order-keygen generate --order-id <id> [--out <dir>]");
    eprintln!(
        "  aak-order-keygen encrypt (--public-key <age1...> | --public-key-file <path>) --in <commande.json> --out <commande.age>"
    );
    eprintln!(
        "  aak-order-keygen decrypt --identity-file <order-identity.age> --in <commande.age> --out <commande.json> --password-stdin"
    );
    eprintln!();
    eprintln!("generate writes order-public.age, order-identity.age, and recovery.json.");
    eprintln!("The generated password is only written to recovery.json.");
    eprintln!("encrypt is used by the build pipeline; it needs only the public key.");
    eprintln!("decrypt is a test/ops tool; the password is read from stdin.");
}
