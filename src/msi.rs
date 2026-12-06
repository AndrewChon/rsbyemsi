use std::{os::windows::process::CommandExt, process::Command, str::FromStr};

use uuid::Uuid;
use windows_core::{HSTRING, PCWSTR, PWSTR, w};

use crate::{
    bindings::{self, LPDWORD, MSIHANDLE, MsiCloseHandle, MsiEnumRelatedProductsW},
    error::Error::{self},
};

#[derive(Debug, PartialEq)]
pub enum InteractivityOption {
    Attended,
    Unattended,
    Silent,
}

impl InteractivityOption {
    fn as_str(&self) -> &str {
        match self {
            InteractivityOption::Attended => "",
            InteractivityOption::Unattended => "/passive",
            InteractivityOption::Silent => "/quiet",
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum RebootOption {
    Defer,
    Prevent,
    Prompt,
    Force,
}

impl RebootOption {
    fn as_str(&self) -> &str {
        match self {
            RebootOption::Defer => "",
            RebootOption::Prevent => "/norestart",
            RebootOption::Prompt => "/promptrestart",
            RebootOption::Force => "/forcerestart",
        }
    }
}

pub fn get_upgrade_code(path: &str) -> Result<String, Error> {
    let mut database: MSIHANDLE = MSIHANDLE::default();
    let mut view: MSIHANDLE = MSIHANDLE::default();
    let mut record: MSIHANDLE = MSIHANDLE::default();
    let mut upgrade_code: [u16; 39] = [0; 39];
    let mut upgrade_code_len: u32 = 39;

    let mut return_code: u32;
    unsafe {
        return_code = bindings::MsiOpenDatabaseW(
            PCWSTR(HSTRING::from(path).as_ptr()),
            PCWSTR::null(),
            &raw mut database,
        );
        if return_code != 0 {
            return Err(Error::MsiOpen());
        }

        return_code = bindings::MsiDatabaseOpenViewW(
            database,
            w!("SELECT Value FROM Property WHERE Property='UpgradeCode'"),
            &raw mut view,
        );
        if return_code != 0 {
            MsiCloseHandle(database);
            match return_code {
                6 | 1609 => return Err(Error::MsiOpen()),
                1615 => return Err(Error::InvalidQuery()),
                _ => return Err(Error::MsiQuery()),
            }
        }

        return_code = bindings::MsiViewExecute(view, 0);
        if return_code != 0 {
            bindings::MsiViewClose(view);
            MsiCloseHandle(view);
            MsiCloseHandle(database);
            return Err(Error::MsiQuery());
        }

        return_code = bindings::MsiViewFetch(view, &raw mut record);
        if return_code != 0 {
            bindings::MsiViewClose(view);
            MsiCloseHandle(view);
            MsiCloseHandle(database);
            return Err(Error::MsiQuery());
        }

        return_code = bindings::MsiRecordGetStringW(
            record,
            1,
            PWSTR(upgrade_code.as_mut_ptr()),
            LPDWORD::from(&raw mut upgrade_code_len),
        );
        if return_code != 0 {
            MsiCloseHandle(record);
            bindings::MsiViewClose(view);
            MsiCloseHandle(view);
            MsiCloseHandle(database);
            match return_code {
                234 => return Err(Error::UpgradeCodeTooLong()),
                _ => return Err(Error::UnknownUpgradeCode()),
            }
        }

        MsiCloseHandle(record);
        bindings::MsiViewClose(view);
        MsiCloseHandle(view);
        MsiCloseHandle(database);
    }

    String::from_utf16(&upgrade_code).map_err(Error::WstrConversion)
}

pub fn uninstall_product(
    upgrade_code: Uuid,
    interactivity: &InteractivityOption,
    reboot: &RebootOption,
) -> Result<i32, Error> {
    let product_code: Uuid = find_product_code(upgrade_code)?;
    uninstall(product_code, interactivity, reboot)
}

fn uninstall(
    product_code: Uuid,
    interactivity: &InteractivityOption,
    reboot: &RebootOption,
) -> Result<i32, Error> {
    Command::new("msiexec.exe")
        .raw_arg("/uninstall")
        .arg(product_code.as_braced().to_string().to_uppercase())
        .raw_arg(interactivity.as_str())
        .raw_arg(reboot.as_str())
        .creation_flags(0x0800_0000)
        .status()
        .map_err(Error::Execution)
        .map(|es| es.code().unwrap_or(0))
}

fn find_product_code(upgrade_code: Uuid) -> Result<Uuid, Error> {
    let mut product_code = [0u16; 39];
    unsafe {
        let return_code: u32 = MsiEnumRelatedProductsW(
            PCWSTR(HSTRING::from(upgrade_code.as_braced().to_string().to_uppercase()).as_ptr()),
            0,
            0,
            PWSTR(product_code.as_mut_ptr()),
        );
        if return_code != 0 {
            match return_code {
                8 => return Err(Error::OutOfMemory()),
                259 => return Err(Error::UnknownUpgradeCode()),
                1610 => return Err(Error::InvalidProductData()),
                _ => return Err(Error::InvalidOperation()),
            }
        }

        let product_code_u8 = String::from_utf16(&product_code).map_err(Error::WstrConversion)?;
        Uuid::from_str(product_code_u8.trim_end_matches('\0')).map_err(Error::UuidParse)
    }
}
