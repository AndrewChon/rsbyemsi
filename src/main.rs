#![allow(clippy::multiple_crate_versions)]

use std::process::exit;

use clap::Parser;
use uuid::Uuid;

use crate::msi::{InteractivityOption, RebootOption, get_upgrade_code, uninstall_product};

mod error;
mod msi;

mod bindings {
    include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
}

/// rsbyemsi v0.2.0 - Copyright (C) 2026 Andrew Chon
#[derive(Debug, clap::Parser)]
struct Command {
    #[command(subcommand)]
    subcommand: Subcommands,
}

#[derive(Debug, clap::Subcommand)]
enum Subcommands {
    /// Uninstall package by upgrade code
    Uninstall(UninstallSubcommand),

    /// Obtain a package's upgrade code
    Inspect(InspectSubcommand),
}

#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, clap::Args)]
struct UninstallSubcommand {
    /// Upgrade code
    upgrade_code: Uuid,

    /// Display progress only
    #[arg(long, conflicts_with = "quiet")]
    passive: bool,

    /// Disable UI
    #[arg(long, short = 's', conflicts_with = "passive")]
    quiet: bool,

    /// Prevent reboot
    #[arg(long, conflicts_with_all = ["promptrestart", "forcerestart"])]
    norestart: bool,

    /// Prompt user to reboot
    #[arg(long, conflicts_with_all = ["forcerestart", "norestart"])]
    promptrestart: bool,

    /// Force reboot
    #[arg(long, conflicts_with_all = ["norestart", "promptrestart"])]
    forcerestart: bool,
}

#[derive(Debug, clap::Args)]
struct InspectSubcommand {
    /// Path to the package
    path: String,
}

fn main() {
    let cmd: Command = Command::parse();
    match cmd.subcommand {
        Subcommands::Uninstall(subcmd) => {
            let interactivity: InteractivityOption = if subcmd.quiet {
                InteractivityOption::Silent
            } else if subcmd.passive {
                InteractivityOption::Unattended
            } else {
                InteractivityOption::Attended
            };

            let reboot: RebootOption = if subcmd.norestart {
                RebootOption::Prevent
            } else if subcmd.promptrestart {
                RebootOption::Prompt
            } else if subcmd.forcerestart {
                RebootOption::Force
            } else {
                RebootOption::Defer
            };

            match uninstall_product(subcmd.upgrade_code, &interactivity, &reboot) {
                Ok(exit_code) => exit(exit_code),
                Err(err) => {
                    err.print();
                    exit(1603);
                }
            }
        }
        Subcommands::Inspect(subcmd) => match get_upgrade_code(&subcmd.path) {
            Ok(upgrade_code) => println!("{upgrade_code}"),
            Err(err) => {
                err.print();
                exit(1);
            }
        },
    }
}
