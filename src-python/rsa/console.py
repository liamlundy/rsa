import click

from .rsa import decrypt_bytes, encrypt_bytes
from .rsa import generate_keys as gen_keys


def write_key(path: str, header: str, key: int, n: int) -> None:
    with open(path, "w") as f:
        f.write(f"{header}\n{key}\n{n}\n")


def read_key(path: str) -> tuple[int, int]:
    """Read a key file written by 'write_key'. Returns (exponent, modulus)."""
    with open(path) as f:
        f.readline()  # header line ("Public Key" / "Private Key")
        key = int(f.readline().strip())
        n = int(f.readline().strip())
    return key, n


@click.group()
def cli():
    pass


@cli.command("generate-keys")
@click.option("-e", default=65537, help="Public exponent (default: 65537)", type=int)
@click.option(
    "--key-size", default=2048, help="Key size in bits (default: 2048)", type=int
)
@click.option(
    "--key-name",
    default="rsa_key",
    help="Output filename prefix for keys (default: rsa_key)",
)
def generate_keys(e: int, key_size: int, key_name: str):
    try:
        public_key, private_key, n = gen_keys(e=e, key_size=key_size)
    except ValueError as err:
        raise click.BadParameter(str(err)) from err
    write_key(f"{key_name}.public", "Public Key", public_key, n)
    write_key(f"{key_name}.private", "Private Key", private_key, n)
    click.echo(f"Keys generated and saved to {key_name}")


@cli.command("encrypt-file")
@click.option("--input-file", required=True, help="Input file to encrypt")
@click.option(
    "--output-file", default="encrypted.txt", help="Output file for encrypted data"
)
@click.option(
    "--public-key-file", "-k", required=True, help="Public key file for encryption"
)
def encrypt_file(input_file: str, output_file: str, public_key_file: str):
    click.echo(f"Encrypting {input_file} and saving to {output_file}")
    public_key, n = read_key(public_key_file)
    with open(input_file, "rb") as f:
        plain_bytes = f.read()
    with open(output_file, "wb") as f:
        f.write(encrypt_bytes(plain_bytes, public_key, n))


@cli.command("decrypt-file")
@click.option("--input-file", required=True, help="Input file to decrypt")
@click.option(
    "--output-file", default="decrypted.txt", help="Output file for decrypted data"
)
@click.option(
    "--private-key-file", "-k", required=True, help="Private key file for decryption"
)
def decrypt_file(input_file: str, output_file: str, private_key_file: str):
    click.echo(f"Decrypting {input_file} and saving to {output_file}")
    private_key, n = read_key(private_key_file)
    with open(input_file, "rb") as f:
        encrypted = f.read()
    try:
        decrypted = decrypt_bytes(encrypted, private_key, n)
    except ValueError as err:
        raise click.ClickException(str(err)) from err
    with open(output_file, "wb") as f:
        f.write(decrypted)


if __name__ == "__main__":
    cli()
