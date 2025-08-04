use crate::shared::{Multiplex, TlsOutbound};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Outbound {
    Direct(Direct),
    Vless(Vless),
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct Direct {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    // #[serde(flatten)]
    // #[serde(skip_serializing_if = "Option::is_none")]
    // pub dial: Option<DialFields>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct Vless {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,

    pub server: String,
    pub server_port: u16,
    pub uuid: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flow: Option<Flow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network: Option<Network>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tls: Option<TlsOutbound>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub packet_encoding: Option<PacketEncoding>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multiplex: Option<Multiplex>,
    // #[serde(skip_serializing_if = "Option::is_none")]
    // "transport": {},

    // #[serde(skip_serializing_if = "Option::is_none")]
    // pub dial: Option<DialFields>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Flow {
    XtlsRprxVision,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Network {
    Tcp,
    Udp,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PacketEncoding {
    Packetaddr,
    Xudp,
}
