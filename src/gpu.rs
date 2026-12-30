//! Sensores de la tarjeta NVIDIA mediante NVML, que viene con el driver.
use crate::Lectura;
use std::ptr::null_mut;

#[repr(C)]
#[derive(Default)]
struct Uso {
    gpu: u32,
    memoria: u32,
}

#[link(name = "nvml", kind = "raw-dylib")]
unsafe extern "C" {
    fn nvmlInit_v2() -> i32;
    fn nvmlDeviceGetHandleByIndex_v2(indice: u32, tarjeta: *mut *mut u8) -> i32;
    fn nvmlDeviceGetTemperature(tarjeta: *mut u8, sensor: u32, grados: *mut u32) -> i32;
    fn nvmlDeviceGetUtilizationRates(tarjeta: *mut u8, uso: *mut Uso) -> i32;
    fn nvmlDeviceGetPowerUsage(tarjeta: *mut u8, milivatios: *mut u32) -> i32;
    fn nvmlDeviceGetClockInfo(tarjeta: *mut u8, reloj: u32, megahercios: *mut u32) -> i32;
}

pub struct Gpu(*mut u8);

fn comprobar(codigo: i32) -> Result<(), String> {
    if codigo == 0 { Ok(()) } else { Err(texto!("No pude leer la GPU (error {codigo} de NVML).", "Could not read the GPU (NVML error {codigo}).")) }
}

impl Gpu {
    pub fn abrir() -> Result<Self, String> {
        let mut tarjeta = null_mut();
        comprobar(unsafe { nvmlInit_v2() })?;
        comprobar(unsafe { nvmlDeviceGetHandleByIndex_v2(0, &mut tarjeta) })?;
        Ok(Gpu(tarjeta))
    }

    pub fn leer(&self) -> Result<Lectura, String> {
        let (mut grados, mut milivatios, mut megahercios, mut uso) = (0, 0, 0, Uso::default());
        comprobar(unsafe { nvmlDeviceGetTemperature(self.0, 0, &mut grados) })?;
        comprobar(unsafe { nvmlDeviceGetUtilizationRates(self.0, &mut uso) })?;
        comprobar(unsafe { nvmlDeviceGetPowerUsage(self.0, &mut milivatios) })?;
        comprobar(unsafe { nvmlDeviceGetClockInfo(self.0, 0, &mut megahercios) })?;
        Ok(Lectura {
            grados: grados as f32,
            uso: uso.gpu as u8,
            vatios: (milivatios / 1000) as u16,
            megahercios: megahercios as u16,
        })
    }
}
