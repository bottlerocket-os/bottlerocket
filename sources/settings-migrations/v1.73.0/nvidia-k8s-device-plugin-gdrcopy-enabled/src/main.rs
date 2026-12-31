use migration_helpers::common_migrations::AddSettingsMigration;
use migration_helpers::{migrate, Result};
use std::process;

/// We added a new setting to give containers that request GPUs access to the GDRCopy device
/// through the nvidia k8s device plugin:
/// - settings.kubelet-device-plugins.nvidia.gdrcopy-enabled
fn run() -> Result<()> {
    migrate(AddSettingsMigration(&[
        "settings.kubelet-device-plugins.nvidia.gdrcopy-enabled",
    ]))
}

// Returning a Result from main makes it print a Debug representation of the error, but with Snafu
// we have nice Display representations of the error, so we wrap "main" (run) and print any error.
// https://github.com/shepmaster/snafu/issues/110
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        process::exit(1);
    }
}
