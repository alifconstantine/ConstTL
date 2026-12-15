//! Optional LAN/remote relay server, OBS `/overlay` broadcaster, and 1-to-N QR room host.
//!
//! Disabled by default in local-first Desktop/Mobile apps; opt-in authentication
//! (PIN / one-time token) activates only when remote exposure is explicitly enabled.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerConfig {
    pub bind_addr: String,
    pub enable_obs_overlay: bool,
    pub enable_lan_rooms: bool,
    pub require_access_pin: bool,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            bind_addr: "127.0.0.1:8788".to_string(),
            enable_obs_overlay: false,
            enable_lan_rooms: false,
            require_access_pin: true,
        }
    }
}
