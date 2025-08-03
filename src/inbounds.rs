use serde::{Deserialize, Serialize};

// #[derive(Debug, Serialize, Deserialize)]
// pub struct Inbounds {
//     pub r#type: Option<InboundType>,
//     pub tag: Option<String>,
// }

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Inbound {
    Direct(Direct),
    Mixed(Mixed),
    // Socks,
    // Http,
    // Shadowsocks,
    // Vmess,
    // Trojan,
    // Naive,
    // Hysteria,
    // Shadowtls,
    // Tuic,
    // Hysteria2,
    // Vless,
    // Anytls,
    Tun(Tun),
    // Redirect,
    // Tproxy,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Direct {
    pub tag: Option<String>,

    #[serde(flatten)]
    pub listen: Option<ListenFields>,

    pub network: Option<Network>,
    pub override_address: Option<String>,
    pub override_port: Option<u16>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Network {
    Tcp,
    Udp,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Mixed {
    pub tag: Option<String>,

    #[serde(flatten)]
    pub listen: Option<ListenFields>,

    pub users: Option<Vec<Users>>,
    pub set_system_proxy: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Users {
    pub username: Option<String>,
    pub password: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Tun {
    pub tag: Option<String>,
    pub interface_name: Option<String>,
    pub address: Option<Vec<String>>,
    pub mtu: Option<usize>,
    pub auto_route: Option<bool>,
    pub iproute2_table_index: Option<usize>,
    pub iproute2_rule_index: Option<usize>,
    #[cfg(target_os = "linux")]
    pub auto_redirect: Option<bool>,
    pub auto_redirect_input_mark: Option<String>,
    pub auto_redirect_output_mark: Option<String>,
    pub loopback_address: Option<Vec<String>>,
    pub strict_route: Option<bool>,
    pub route_address: Option<Vec<String>>,
    pub route_exclude_address: Option<Vec<String>>,
    #[cfg(target_os = "linux")]
    pub route_address_set: Option<Vec<String>>,
    #[cfg(target_os = "linux")]
    pub route_exclude_address_set: Option<Vec<String>>,
    pub endpoint_independent_nat: Option<bool>,
    pub udp_timeout: Option<bool>,
    pub stack: Option<Stack>,
    #[cfg(target_os = "linux")]
    pub include_interface: Option<Vec<String>>,
    pub exclude_interface: Option<Vec<String>>,
    #[cfg(target_os = "linux")]
    pub include_uid: Option<Vec<usize>>,
    pub include_uid_range: Option<Vec<String>>,
    pub exclude_uid: Option<Vec<usize>>,
    pub exclude_uid_range: Option<Vec<String>>,
    #[cfg(target_os = "android")]
    pub include_android_user: Option<Vec<usize>>,
    pub include_package: Option<Vec<String>>,
    pub exclude_package: Option<Vec<String>>,
    pub platform: Option<HttpProxy>,
    #[serde(flatten)]
    pub listen: Option<ListenFields>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct HttpProxy {
    pub enabled: Option<bool>,
    pub server: String,
    pub server_port: u16,
    pub bypass_domain: Option<Vec<String>>,
    #[cfg(target_os = "ios")]
    #[cfg(target_os = "macos")]
    pub match_domain: Option<Vec<String>>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stack {
    System,
    Gvisor,
    Mixed,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ListenFields {
    pub listen: String,
    pub listen_port: Option<u16>,
    pub bind_interface: Option<String>,
    #[cfg(target_os = "linux")]
    pub routing_mark: usize,
    pub reuse_addr: Option<bool>,
    #[cfg(target_os = "linux")]
    pub netns: Option<String>,
    pub tcp_fast_open: Option<bool>,
    pub tcp_multi_path: Option<bool>,
    pub udp_fragment: Option<bool>,
    pub udp_timeout: Option<String>,
    pub detour: Option<String>,
}
