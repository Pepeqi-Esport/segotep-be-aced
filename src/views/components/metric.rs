//! Display metrics selectable on the Home page.

use crate::app::utils::i18n::Language;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Metric {
    CpuTemp = 1,
    CpuLoad = 2,
    CpuClock = 3,
    CpuPower = 4,
    GpuTemp = 5,
    GpuLoad = 6,
    GpuClock = 7,
    GpuPower = 8,
}

impl Metric {
    pub fn all() -> [Metric; 8] {
        [
            Self::CpuTemp,
            Self::CpuLoad,
            Self::CpuClock,
            Self::CpuPower,
            Self::GpuTemp,
            Self::GpuLoad,
            Self::GpuClock,
            Self::GpuPower,
        ]
    }

    pub fn bit(self) -> u8 {
        1 << (self as u8 - 1)
    }

    pub fn label(self, language: Language) -> &'static str {
        let t = language.t();
        match self {
            Self::CpuTemp => t.cpu_temp,
            Self::CpuLoad => t.cpu_load,
            Self::CpuClock => t.cpu_clock,
            Self::CpuPower => t.cpu_power,
            Self::GpuTemp => t.gpu_temp,
            Self::GpuLoad => t.gpu_load,
            Self::GpuClock => t.gpu_clock,
            Self::GpuPower => t.gpu_power,
        }
    }

    pub fn short(self, language: Language) -> &'static str {
        let t = language.t();
        match self {
            Self::CpuTemp | Self::GpuTemp => t.short_temp,
            Self::CpuLoad | Self::GpuLoad => t.short_load,
            Self::CpuClock | Self::GpuClock => t.short_clock,
            Self::CpuPower | Self::GpuPower => t.short_power,
        }
    }

    pub fn group(self) -> &'static str {
        match self {
            Self::CpuTemp | Self::CpuLoad | Self::CpuClock | Self::CpuPower => "CPU",
            _ => "GPU",
        }
    }
}
