use nvml_wrapper::Nvml;
use nvml_wrapper::enum_wrappers::device::TemperatureSensor;
use peekoro_core::vitals::{Gpu, GpuKind};

pub struct Nvidia(Nvml);

impl Nvidia {
    pub fn open() -> Option<Self> {
        let nvml = Nvml::init().ok()?;
        nvml.device_by_index(0).ok()?;
        Some(Self(nvml))
    }

    pub fn read(&self) -> Option<Gpu> {
        let device = self.0.device_by_index(0).ok()?;
        Some(Gpu::Awake {
            load: device.utilization_rates().ok().map(|u| u.gpu as f32),
            temp: device
                .temperature(TemperatureSensor::Gpu)
                .ok()
                .map(|t| t as f32),
            kind: Some(GpuKind::Discrete),
        })
    }
}
