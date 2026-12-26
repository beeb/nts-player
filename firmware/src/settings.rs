use anyhow::Result;
use esp_idf_svc::nvs::{EspDefaultNvsPartition, EspNvs};

use crate::{led::RING_LEDS, stream::STATION_COUNT};

const NAMESPACE: &str = "settings";

/// Volume step, from 0 (mute) to [`Volume::MAX`], one LED per step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Volume(u8);

impl Volume {
    pub const MAX: Self = Self(RING_LEDS);

    const DEFAULT: Self = Self(Self::MAX.0 / 2);

    /// Create a volume from `step`, stopping at [`Volume::MAX`].
    pub fn new(step: u8) -> Self {
        Self(step.min(Self::MAX.0))
    }

    /// Builds the volume step closest to `value`, clamped to the allowed range.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the value is rounded and clamped to the volume range first"
    )]
    pub fn from_f32(value: f32) -> Self {
        Self::new(value.round().clamp(0.0, f32::from(Self::MAX.0)) as u8)
    }

    /// One step louder, stopping at [`Volume::MAX`].
    pub fn up(self) -> Self {
        Self::new(self.0.saturating_add(1))
    }

    /// One step quieter, stopping at 0.
    pub fn down(self) -> Self {
        Self(self.0.saturating_sub(1))
    }

    pub fn get(self) -> u8 {
        self.0
    }
}

/// The power state we persist to be able to restore it after power loss.
///
/// The values are stored in NVS.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Power {
    On = 0,

    /// Turned off from HA, wifi stays on.
    Standby = 1,

    /// Deep sleep after a long press.
    Sleep = 2,
}

/// User settings saved in NVS.
#[derive(Clone, Copy)]
pub struct Settings {
    /// Index into [`STATIONS`](crate::stream::STATIONS).
    pub station: u8,

    pub volume: Volume,

    pub power: Power,
}

impl Settings {
    /// Load the settings from NVS, using defaults for missing or out-of-range values.
    pub fn load(nvs: EspDefaultNvsPartition) -> Result<Self> {
        let nvs = EspNvs::new(nvs, NAMESPACE, true)?;
        let station = nvs
            .get_u8("station")?
            .filter(|&s| s < STATION_COUNT)
            .unwrap_or(0);
        let volume = nvs.get_u8("volume")?.map_or(Volume::DEFAULT, Volume::new);
        let power = match nvs.get_u8("power")? {
            Some(1) => Power::Standby,
            Some(2) => Power::Sleep,
            _ => Power::On,
        };
        Ok(Self {
            station,
            volume,
            power,
        })
    }

    pub fn save(self, nvs: EspDefaultNvsPartition) -> Result<()> {
        let nvs = EspNvs::new(nvs, NAMESPACE, true)?;
        nvs.set_u8("station", self.station)?;
        nvs.set_u8("volume", self.volume.get())?;
        nvs.set_u8("power", self.power as u8)?;
        Ok(())
    }
}
