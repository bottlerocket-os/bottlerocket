use migration_helpers::{migrate, Migration, MigrationData, Result};
use std::process;

const PREFIX: &str = "settings.kubelet-dra-drivers";

/// Only the NVIDIA variants modeled settings.kubelet-dra-drivers before this
/// release, so only they can load the subtree after a downgrade.
fn is_nvidia_variant(input: &MigrationData) -> bool {
    input
        .data
        .get("os.variant_id")
        .and_then(|v| v.as_str())
        .is_some_and(|v| v.contains("-nvidia"))
}

fn in_subtree(key: &str) -> bool {
    key == PREFIX || key.starts_with(&format!("{PREFIX}."))
}

/// Removes every data and metadata key under settings.kubelet-dra-drivers.
fn remove_subtree(input: &mut MigrationData) {
    let data_keys: Vec<String> = input
        .data
        .keys()
        .filter(|k| in_subtree(k))
        .cloned()
        .collect();
    for key in data_keys {
        if let Some(value) = input.data.remove(&key) {
            println!("Removed {key}, which was set to '{value}'");
        }
    }
    let metadata_keys: Vec<String> = input
        .metadata
        .keys()
        .filter(|k| in_subtree(k))
        .cloned()
        .collect();
    for key in metadata_keys {
        input.metadata.remove(&key);
        println!("Removed metadata for {key}");
    }
}

pub struct KubeletDraDriversNonNvidia;

impl Migration for KubeletDraDriversNonNvidia {
    /// The key and its data do not change on upgrade. Non-NVIDIA variants get
    /// the settings from their new defaults.
    fn forward(&mut self, input: MigrationData) -> Result<MigrationData> {
        println!("KubeletDraDriversNonNvidia has no work to do on upgrade.");
        Ok(input)
    }

    /// Check the node's own variant to decide whether to drop the subtree.
    /// NVIDIA variants modeled it before this release, so keep the user's
    /// values. Other variants did not, and the old settings model would reject
    /// the keys, so drop them. If the variant is unknown, drop them: the old
    /// version's defaults fill the subtree back in on a variant that models it.
    fn backward(&mut self, mut input: MigrationData) -> Result<MigrationData> {
        if is_nvidia_variant(&input) {
            println!("NVIDIA variant, keeping {PREFIX}");
        } else {
            remove_subtree(&mut input);
        }
        Ok(input)
    }
}

/// We added settings.kubelet-dra-drivers.net to the non-NVIDIA aws-k8s
/// variants, through a net-only model at the same key the NVIDIA variants use.
fn run() -> Result<()> {
    migrate(KubeletDraDriversNonNvidia)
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
mod test_kubelet_dra_drivers_non_nvidia {
    use super::KubeletDraDriversNonNvidia;
    use maplit::hashmap;
    use migration_helpers::{Migration, MigrationData};

    fn data(variant: Option<&str>) -> MigrationData {
        let mut data = hashmap! {
            "settings.kubelet-dra-drivers.net.enabled".into() => true.into(),
            "settings.kubelet-dra-drivers.net.bind-address".into() => "127.0.0.1:9177".into(),
            "settings.kubelet-dra-drivers.net.advertised-devices".into() => "efa".into(),
            "settings.kubelet-dra-drivers-other.enabled".into() => true.into(),
            "settings.kubernetes.cluster-name".into() => "test".into(),
        };
        if let Some(variant) = variant {
            data.insert("os.variant_id".into(), variant.into());
        }
        MigrationData {
            data,
            metadata: hashmap! {
                "settings.kubelet-dra-drivers.net".into() => hashmap! {
                    "affected-services".into() => vec!["dranet"].into(),
                },
                "settings.kubernetes".into() => hashmap! {
                    "affected-services".into() => vec!["kubernetes"].into(),
                },
            },
        }
    }

    #[test]
    fn forward_is_a_no_op() {
        for variant in [Some("aws-k8s-1.36"), Some("aws-k8s-1.36-nvidia"), None] {
            let input = data(variant);
            assert_eq!(
                KubeletDraDriversNonNvidia.forward(input.clone()).unwrap(),
                input
            );
        }
    }

    #[test]
    fn backward_keeps_the_subtree_on_nvidia() {
        for variant in ["aws-k8s-1.35-nvidia", "aws-k8s-1.37-nvidia-fips"] {
            let input = data(Some(variant));
            assert_eq!(
                KubeletDraDriversNonNvidia.backward(input.clone()).unwrap(),
                input
            );
        }
    }

    #[test]
    fn backward_drops_the_subtree_on_non_nvidia_and_unknown() {
        for variant in [Some("aws-k8s-1.35"), Some("aws-k8s-1.37-fips"), None] {
            let result = KubeletDraDriversNonNvidia.backward(data(variant)).unwrap();
            for key in result.data.keys().chain(result.metadata.keys()) {
                assert!(
                    !key.starts_with("settings.kubelet-dra-drivers."),
                    "{variant:?} kept {key}"
                );
            }
            // Keys outside the subtree stay, including a similarly named sibling.
            assert!(result
                .data
                .contains_key("settings.kubelet-dra-drivers-other.enabled"));
            assert!(result.data.contains_key("settings.kubernetes.cluster-name"));
            assert!(result.metadata.contains_key("settings.kubernetes"));
        }
    }
}
