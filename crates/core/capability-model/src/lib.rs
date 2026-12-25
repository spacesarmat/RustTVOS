//! Capability aggregation for platform-independent services.

use platform_contract::{Capability, CapabilityStatus};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceCapabilities {
    pub display: Capability<DisplayLimits>,
    pub audio: Capability<AudioLimits>,
    pub network: Capability<NetworkLimits>,
    pub media: Capability<MediaLimits>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayLimits {
    pub max_width: u32,
    pub max_height: u32,
    pub max_refresh_millihz: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioLimits {
    pub output_count: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkLimits {
    pub ethernet: bool,
    pub wifi: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaLimits {
    pub hardware_decode_codecs: Vec<String>,
}

pub fn is_confirmed_supported<T>(capability: &Capability<T>) -> bool {
    capability.status == CapabilityStatus::Supported && capability.evidence.verified
}
