pub mod dns;
pub mod inbounds;
pub mod log;
pub mod outbounds;
pub mod route;
pub mod shared;

use crate::dns::Dns;
use crate::inbounds::Inbound;
use crate::log::Log;
use crate::outbounds::Outbound;
use crate::route::Route;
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbounds: Option<Vec<Outbound>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub route: Option<Route>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dns::Server;
    use crate::inbounds::Tun;
    use crate::log::Level::Info;
    use crate::outbounds::Direct;
    use crate::route::{Action, Sniff};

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
        println!("{}", serde_json::to_string_pretty(&conf).unwrap());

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
        println!("{}", serde_json::to_string_pretty(&conf).unwrap());

        assert_eq!(
            serialized,
            r#"{"dns":{"servers":[{"type":"tls","tag":"google","server":"8.8.8.8"}]}}"#
        );
    }

    #[test]
    fn inbounds() {
        let conf = Config {
            inbounds: Some(vec![Inbound::Tun(Tun {
                tag: Some("tun-in".to_string()),
                address: Some(vec![
                    "172.19.0.1/30".to_string(),
                    "fdfe:dcba:9876::1/126".to_string(),
                ]),
                auto_route: Some(true),
                auto_redirect: Some(true),
                strict_route: Some(true),
                ..Default::default()
            })]),
            ..Default::default()
        };

        let serialized = serde_json::to_string(&conf).unwrap();
        println!("{}", serde_json::to_string_pretty(&conf).unwrap());

        assert_eq!(
            serialized,
            r#"{"inbounds":[{"type":"tun","tag":"tun-in","address":["172.19.0.1/30","fdfe:dcba:9876::1/126"],"auto_route":true,"auto_redirect":true,"strict_route":true}]}"#
        );
    }

    #[test]
    fn outbounds() {
        let conf = Config {
            outbounds: Some(vec![Outbound::Direct(Direct {
                tag: Some("direct".to_string()),
                ..Default::default()
            })]),
            ..Default::default()
        };

        let serialized = serde_json::to_string(&conf).unwrap();
        println!("{}", serde_json::to_string_pretty(&conf).unwrap());

        assert_eq!(
            serialized,
            r#"{"outbounds":[{"type":"direct","tag":"direct"}]}"#
        );
    }

    #[test]
    fn route() {
        let conf = Config {
            route: Some(Route {
                rules: Some(vec![route::Rule {
                    action: Some(Action::Sniff(Sniff {
                        ..Default::default()
                    })),
                    ..Default::default()
                }]),
                ..Default::default()
            }),
            ..Default::default()
        };

        let serialized = serde_json::to_string(&conf).unwrap();
        println!("{}", serde_json::to_string_pretty(&conf).unwrap());

        assert_eq!(serialized, r#"{"route":{"rules":[{"action":"sniff"}]}}"#);
    }
}
