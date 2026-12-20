use std::error::Error;
use std::fs;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use num_bigint::BigUint;

use rsa_rust::rsa::{decrypt_bytes, encrypt_bytes, generate_keys};

#[derive(Parser)]
#[command(name = "rsa-cli", about = "RSA encryption CLI")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    GenerateKeys {
        #[arg(short = 'e', default_value_t = 65537u64, help = "Public exponent")]
        e: u64,
        #[arg(long, default_value_t = 2048usize, help = "Key size in bits")]
        key_size: usize,
        #[arg(
            long,
            default_value = "rsa_key",
            help = "Output filename prefix for keys"
        )]
        key_name: String,
    },
    EncryptFile {
        #[arg(long, help = "Input file to encrypt")]
        input_file: String,
        #[arg(
            long,
            default_value = "encrypted.txt",
            help = "Output file for encrypted data"
        )]
        output_file: String,
        #[arg(long, short = 'k', help = "Public key file for encryption")]
        public_key_file: String,
    },
    DecryptFile {
        #[arg(long, help = "Input file to decrypt")]
        input_file: String,
        #[arg(
            long,
            default_value = "decrypted.txt",
            help = "Output file for decrypted data"
        )]
        output_file: String,
        #[arg(long, short = 'k', help = "Private key file for decryption")]
        private_key_file: String,
    },
}

fn write_key(path: &str, header: &str, key: &BigUint, n: &BigUint) -> Result<(), Box<dyn Error>> {
    fs::write(path, format!("{header}\n{key}\n{n}\n"))
        .map_err(|err| format!("failed to write key file {path}: {err}"))?;
    Ok(())
}

/// Read a key file written by [`write_key`]. Returns (exponent, modulus).
fn read_key(path: &str) -> Result<(BigUint, BigUint), Box<dyn Error>> {
    let content =
        fs::read_to_string(path).map_err(|err| format!("failed to read key file {path}: {err}"))?;
    let mut lines = content.lines().skip(1); // header line ("Public Key" / "Private Key")
    let mut next_number = |what: &str| -> Result<BigUint, Box<dyn Error>> {
        let line = lines
            .next()
            .ok_or_else(|| format!("key file {path} is missing the {what}"))?;
        line.trim()
            .parse()
            .map_err(|err| format!("key file {path} has an invalid {what}: {err}").into())
    };
    let key = next_number("exponent")?;
    let n = next_number("modulus")?;
    Ok((key, n))
}

fn run(cli: Cli) -> Result<(), Box<dyn Error>> {
    match cli.command {
        Commands::GenerateKeys {
            e,
            key_size,
            key_name,
        } => {
            if e < 3 || e % 2 == 0 {
                return Err("public exponent must be odd and at least 3".into());
            }
            if key_size < 32 {
                return Err("key size must be at least 32 bits".into());
            }
            let (e, d, n) = generate_keys(&BigUint::from(e), key_size);
            write_key(&format!("{key_name}.public"), "Public Key", &e, &n)?;
            write_key(&format!("{key_name}.private"), "Private Key", &d, &n)?;
            println!("Keys generated and saved to {key_name}");
        }

        Commands::EncryptFile {
            input_file,
            output_file,
            public_key_file,
        } => {
            println!("Encrypting {input_file} and saving to {output_file}");
            let (public_key, n) = read_key(&public_key_file)?;
            let plaintext = fs::read(&input_file)
                .map_err(|err| format!("failed to read {input_file}: {err}"))?;
            let encrypted = encrypt_bytes(&plaintext, &public_key, &n)?;
            fs::write(&output_file, encrypted)
                .map_err(|err| format!("failed to write {output_file}: {err}"))?;
        }

        Commands::DecryptFile {
            input_file,
            output_file,
            private_key_file,
        } => {
            println!("Decrypting {input_file} and saving to {output_file}");
            let (private_key, n) = read_key(&private_key_file)?;
            let encrypted = fs::read(&input_file)
                .map_err(|err| format!("failed to read {input_file}: {err}"))?;
            let decrypted = decrypt_bytes(&encrypted, &private_key, &n)?;
            fs::write(&output_file, decrypted)
                .map_err(|err| format!("failed to write {output_file}: {err}"))?;
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}
