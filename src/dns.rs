use serde::{Deserialize, Serialize};

/// Не все поля реализованы
#[derive(Debug, Serialize, Deserialize)]
pub struct Dns {
    pub servers: Option<Vec<Server>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Server {
    pub r#type: Option<ServerType>,
    pub tag: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ServerType {
    Local,
    Hosts,
    Tcp,
    Udp,
    Tls,
    Quic,
    Https,
    H3,
    Dhcp,
    Fakeip,
    Tailscale,
    Resolved,
}
