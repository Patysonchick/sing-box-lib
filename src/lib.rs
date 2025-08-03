mod dns;
mod inbounds;
mod log;
mod shared;

use crate::dns::Dns;
use crate::inbounds::Inbound;
use crate::log::Log;
use serde::{Deserialize, Serialize};

/// Не все поля реализованы
#[derive(Debug, Serialize, Deserialize, Default)]
pub struct Config {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log: Option<Log>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns: Option<Dns>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbounds: Option<Vec<Inbound>>,
}

// "inbounds": [],
// "outbounds": [],
// "route": {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dns::Server;
    use crate::log::Level::Info;

    #[test]
    fn log() {
        let conf = Config {
            log: Some(Log {
                disabled: Some(false),
                level: Some(Info),
                output: Some("box.log".to_string()),
                timestamp: Some(true),
            }),
            ..Default::default()
        };

        let serialized = serde_json::to_string(&conf).unwrap();
        println!("{serialized}");

        assert_eq!(
            serialized,
            r#"{"log":{"disabled":false,"level":"info","output":"box.log","timestamp":true}}"#
        );
    }

    #[test]
    fn dns() {
        let conf = Config {
            dns: Some(Dns {
                servers: Some(vec![Server::Tls(dns::Tls {
                    tag: Some("google".to_string()),
                    server: "8.8.8.8".to_string(),
                    ..Default::default()
                })]),
            }),
            ..Default::default()
        };

        let serialized = serde_json::to_string(&conf).unwrap();
        println!("{serialized}");
    }

    // TODO полностью дотестировать
}
