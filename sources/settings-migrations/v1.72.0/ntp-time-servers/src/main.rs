use migration_helpers::{migrate, Migration, MigrationData, Result};
use serde_json::Value;
use std::process;

const SERVERS: &str = "settings.ntp.time-servers";
const OPTIONS: &str = "settings.ntp.options";

/// Upgrade makes no change. On rollback, a list of addresses stays as it is,
/// because older releases read it. Any other value of `time-servers`, such as
/// a list of server objects, cannot be read by older releases. The rollback
/// then removes `time-servers` and `options`, so the older release restores
/// its default time servers and options.
pub struct NtpTimeServersMigration;

impl Migration for NtpTimeServersMigration {
    fn forward(&mut self, input: MigrationData) -> Result<MigrationData> {
        Ok(input)
    }

    fn backward(&mut self, mut input: MigrationData) -> Result<MigrationData> {
        let legacy = match input.data.get(SERVERS) {
            None => true,
            Some(Value::Array(servers)) => servers.iter().all(Value::is_string),
            Some(_) => false,
        };
        if legacy {
            return Ok(input);
        }

        println!(
            "{SERVERS} uses server objects, which older releases cannot read; removing {SERVERS} and {OPTIONS} so the defaults apply"
        );
        for key in [SERVERS, OPTIONS] {
            input.data.remove(key);
            input.metadata.remove(key);
        }
        Ok(input)
    }
}

fn main() {
    if let Err(error) = migrate(NtpTimeServersMigration) {
        eprintln!("{error}");
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use maplit::hashmap;
    use serde_json::json;
    use std::collections::HashMap;

    fn strong() -> HashMap<String, Value> {
        hashmap! {"strength".into() => json!("strong")}
    }

    fn input(servers: Option<Value>) -> MigrationData {
        let mut data = hashmap! {
            OPTIONS.into() => json!(["iburst", "minpoll 6"]),
            "settings.motd".into() => json!("hello"),
        };
        let mut metadata = hashmap! { OPTIONS.into() => strong() };
        if let Some(servers) = servers {
            data.insert(SERVERS.into(), servers);
            metadata.insert(SERVERS.into(), strong());
        }
        MigrationData { data, metadata }
    }

    #[test]
    fn forward_makes_no_change() {
        for servers in [
            None,
            Some(json!([])),
            Some(json!(["a.example"])),
            Some(json!([{"address":"a.example"}])),
        ] {
            let input = input(servers);
            assert_eq!(
                NtpTimeServersMigration.forward(input.clone()).unwrap(),
                input
            );
        }
    }

    #[test]
    fn rollback_keeps_address_lists_and_empty_lists() {
        for servers in [
            None,
            Some(json!([])),
            Some(json!(["169.254.169.123", "2.amazon.pool.ntp.org"])),
        ] {
            let input = input(servers);
            assert_eq!(
                NtpTimeServersMigration.backward(input.clone()).unwrap(),
                input
            );
        }
    }

    #[test]
    fn rollback_removes_server_objects_and_options() {
        for servers in [
            json!([
                {"address":"169.254.169.123","class":"server","options":["prefer"]},
                {"address":"time.aws.com","class":"pool"}
            ]),
            json!(["a.example", {"address":"b.example"}]),
            json!([{"class":"pool"}]),
            json!([null]),
            json!({}),
            json!(false),
        ] {
            let output = NtpTimeServersMigration
                .backward(input(Some(servers)))
                .unwrap();
            assert_eq!(
                output.data,
                hashmap! {"settings.motd".into() => json!("hello")}
            );
            assert!(output.metadata.is_empty(), "{:?}", output.metadata);
        }
    }

    #[test]
    fn rollback_of_an_options_only_transaction_makes_no_change() {
        let input = MigrationData {
            data: hashmap! { OPTIONS.into() => json!(["minpoll", "6"]) },
            metadata: hashmap! {
                OPTIONS.into() => hashmap! {"strength".into() => json!("weak")},
            },
        };
        assert_eq!(
            NtpTimeServersMigration.backward(input.clone()).unwrap(),
            input
        );
    }
}
