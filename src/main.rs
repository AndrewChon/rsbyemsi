use clap::Parser;
use std::{
    io,
    os::windows::process::CommandExt,
    process::{Command, exit},
    str::FromStr,
};
use thiserror::Error;
use uuid::Uuid;
use windows_registry::{Key, KeyIterator, LOCAL_MACHINE, ValueIterator};

const UPGRADE_CODES_PATH: &str =
    r"SOFTWARE\Microsoft\Windows\CurrentVersion\Installer\UpgradeCodes";

#[derive(Debug, Error)]
enum Error {
    #[error("failed to open registry key")]
    RegistryKeyOpen(#[source] windows_result::Error),

    #[error("failed to enumerate registry key contents")]
    RegistryEnumeration(#[source] windows_result::Error),

    #[error("failed to parse stored product code")]
    InvalidStoredProductCode(#[source] uuid::Error),

    #[error("failed to parse stored upgrade code")]
    InvalidStoredUpgradeCode(#[source] uuid::Error),

    #[error("failed to invoke uninstaller")]
    Invocation(#[source] io::Error),

    #[error("product not found")]
    NotFound(),
}

impl Error {
    pub fn print(&self) {
        eprintln!("\x1b[91merror:\x1b[0m {self}");
    }
}

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short = 'x', long, value_parser = Uuid::parse_str)]
    upgrade_code: Uuid,

    #[arg(short = 'v', long = "with")]
    custom_args: Vec<String>,
}

fn main() {
    let args: Args = Args::parse();

    let product_code: Uuid = match find_product_code(args.upgrade_code) {
        Ok(uuid) => uuid,
        Err(err) => {
            err.print();
            exit(1605);
        }
    };

    let exit_code: i32 = match uninstall(product_code, &args.custom_args) {
        Ok(n) => n,
        Err(err) => {
            err.print();
            exit(1603);
        }
    };

    exit(exit_code)
}

fn uninstall(product_code: Uuid, custom_args: &[String]) -> Result<i32, Error> {
    Command::new("msiexec.exe")
        .arg("/x")
        .arg(product_code.as_braced().to_string().to_uppercase())
        .arg("/quiet")
        .arg("/norestart")
        .args(custom_args)
        .creation_flags(0x0800_0000)
        .status()
        .map_err(Error::Invocation)
        .map(|es| es.code().unwrap_or(0))
}

fn find_product_code(upgrade_code: Uuid) -> Result<Uuid, Error> {
    let upgrade_code_encoded: Uuid = encode_uuid(upgrade_code);

    let upgrade_codes_key: Key = LOCAL_MACHINE
        .open(UPGRADE_CODES_PATH)
        .map_err(Error::RegistryKeyOpen)?;

    let key_names: KeyIterator<'_> = upgrade_codes_key
        .keys()
        .map_err(Error::RegistryEnumeration)?;

    for key_name in key_names {
        let key: Key = upgrade_codes_key
            .open(&key_name)
            .map_err(Error::RegistryKeyOpen)?;

        let key_upgrade_code: Uuid =
            Uuid::from_str(&key_name).map_err(Error::InvalidStoredUpgradeCode)?;
        if key_upgrade_code != upgrade_code_encoded {
            continue;
        }

        let mut values: ValueIterator<'_> = key.values().map_err(Error::RegistryEnumeration)?;
        let Some((value_name, _)) = values.next() else {
            continue;
        };

        let mut product_code: Uuid =
            Uuid::from_str(&value_name).map_err(Error::InvalidStoredProductCode)?;
        product_code = encode_uuid(product_code);

        return Ok(product_code);
    }

    Err(Error::NotFound())
}

fn encode_uuid(uuid: Uuid) -> Uuid {
    let mut uuid_bytes: [u8; 16] = uuid.into_bytes();

    for i in 0..uuid_bytes.len() {
        uuid_bytes[i] = uuid_bytes[i].rotate_right(4);
    }

    reverse_range(&mut uuid_bytes, 0, 4);
    reverse_range(&mut uuid_bytes, 4, 2);
    reverse_range(&mut uuid_bytes, 6, 2);

    Uuid::from_bytes(uuid_bytes)
}

fn reverse_range(range: &mut [u8; 16], start: usize, count: usize) {
    let mut left: usize = start;
    let mut right: usize = start + count - 1;

    while left < right {
        (range[left], range[right]) = (range[right], range[left]);
        left += 1;
        right -= 1;
    }
}
