mod dns;
mod inbounds;
mod log;

use crate::dns::Dns;
use crate::inbounds::Inbound;
use crate::log::Log;
use serde::{Deserialize, Serialize};

/// Не все поля реализованы
#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub log: Option<Log>,
    pub dns: Option<Dns>,
    pub inbounds: Option<Vec<Inbound>>,
}

// "inbounds": [],
// "outbounds": [],
// "route": {}
