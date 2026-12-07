use migration_helpers::common_migrations::AddSettingsMigration;
use migration_helpers::{migrate, Result};
use std::process;

const SETTINGS: &[&str] = &[
    "settings.kubernetes.kubelet-protected-memory",
    "settings.container-runtime.protected-memory",
];

/// We added settings for the memory protected from reclaim:
/// - settings.kubernetes.kubelet-protected-memory
/// - settings.container-runtime.protected-memory
fn run() -> Result<()> {
    migrate(AddSettingsMigration(SETTINGS))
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

#[cfg(test)]
mod test {
    use super::SETTINGS;
    use maplit::hashmap;
    use migration_helpers::common_migrations::AddSettingsMigration;
    use migration_helpers::{Migration, MigrationData};
    use std::collections::HashMap;

    fn populated_data() -> MigrationData {
        MigrationData {
            data: hashmap! {
                "settings.kubernetes.kubelet-protected-memory".into() => "128Mi".into(),
                "settings.container-runtime.protected-memory".into() => "128Mi".into(),
                "settings.kubernetes.max-pods".into() => 29.into(),
                "settings.container-runtime.snapshotter".into() => "overlayfs".into(),
            },
            metadata: HashMap::new(),
        }
    }

    #[test]
    fn forward_keeps_every_setting() {
        let expected = populated_data().data;
        let result = AddSettingsMigration(SETTINGS)
            .forward(populated_data())
            .unwrap();
        assert_eq!(result.data, expected);
    }

    #[test]
    fn backward_removes_only_protected_memory() {
        let result = AddSettingsMigration(SETTINGS)
            .backward(populated_data())
            .unwrap();
        assert_eq!(
            result.data,
            hashmap! {
                "settings.kubernetes.max-pods".into() => 29.into(),
                "settings.container-runtime.snapshotter".into() => "overlayfs".into(),
            }
        );
    }

    #[test]
    fn backward_without_protected_memory_is_a_no_op() {
        let data = MigrationData {
            data: hashmap! {
                "settings.kubernetes.max-pods".into() => 29.into(),
            },
            metadata: HashMap::new(),
        };
        let expected = data.data.clone();
        let result = AddSettingsMigration(SETTINGS).backward(data).unwrap();
        assert_eq!(result.data, expected);
    }
}
