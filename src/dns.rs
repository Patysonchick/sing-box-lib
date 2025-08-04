use crate::shared::TlsOutbound;
use serde::{Deserialize, Serialize};

/// Не все поля реализованы
#[derive(Debug, Serialize, Deserialize, Default)]
pub struct Dns {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub servers: Option<Vec<Server>>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Server {
    // Local,
    // Hosts,
    // Tcp,
    Udp(Tls), // TODO изменить на udp
    Tls(Tls),
    // Quic,
    // Https,
    // H3,
    // Dhcp,
    // Fakeip,
    // Tailscale,
    // Resolved,
}

/// Не все поля реализованы
#[derive(Debug, Serialize, Deserialize, Default)]
pub struct Tls {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,

    pub server: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server_port: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tls: Option<TlsOutbound>,
    // #[serde(flatten)]
    // #[serde(skip_serializing_if = "Option::is_none")]
    // pub dial: Option<DialFields>,
}
