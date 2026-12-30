//! Sensores de un Ryzen (familia 17h) mediante el driver firmado PawnIO. Solo lee, nunca escribe.
use crate::{Lectura, aUtf16};
use std::{
    ffi::CStr,
    mem::transmute,
    ptr::{null, null_mut},
    time::Instant,
};

const LIBRERIA: &str = r"C:\Program Files\PawnIO\PawnIOLib.dll";
const MODULO: &str = "AMDFamily17.bin";

const MSR_ESTADO_NUCLEO: u64 = 0xC001_0293;
const MSR_UNIDAD_ENERGIA: u64 = 0xC001_0299;
const MSR_ENERGIA: u64 = 0xC001_029B;
const SMN_TEMPERATURA: u64 = 0x0005_9800;

type Manejador = *mut u8;
type Abrir = unsafe extern "system" fn(*mut Manejador) -> i32;
type Cargar = unsafe extern "system" fn(Manejador, *const u8, usize) -> i32;
type Ejecutar = unsafe extern "system" fn(Manejador, *const i8, *const u64, usize, *mut u64, usize, *mut usize) -> i32;

#[link(name = "kernel32", kind = "raw-dylib")]
unsafe extern "system" {
    fn LoadLibraryW(ruta: *const u16) -> *mut u8;
    fn GetProcAddress(libreria: *mut u8, nombre: *const i8) -> *const u8;
    fn CreateMutexW(seguridad: *const u8, propio: i32, nombre: *const u16) -> *mut u8;
    fn WaitForSingleObject(objeto: *mut u8, milisegundos: u32) -> u32;
    fn ReleaseMutex(mutex: *mut u8) -> i32;
    fn GetCurrentThread() -> *mut u8;
    fn SetThreadAffinityMask(hilo: *mut u8, mascara: usize) -> usize;
    fn GetSystemTimes(inactivo: *mut u64, nucleo: *mut u64, usuario: *mut u64) -> i32;
}

struct Driver {
    manejador: Manejador,
    ejecutar: Ejecutar,
    turnoPci: *mut u8,
}

impl Driver {
    fn abrir() -> Result<Self, String> {
        let modulo = std::env::current_exe()
            .and_then(|exe| std::fs::read(exe.with_file_name(MODULO)))
            .map_err(|e| texto!("Falta {MODULO} junto al programa.\n\n{e}", "{MODULO} is missing next to the program.\n\n{e}"))?;
        let libreria = unsafe { LoadLibraryW(aUtf16(LIBRERIA).as_ptr()) };
        if libreria.is_null() {
            return Err(texto!("Falta el driver PawnIO (https://pawnio.eu).", "The PawnIO driver is missing (https://pawnio.eu)."));
        }
        let buscar = |nombre: &CStr| {
            let funcion = unsafe { GetProcAddress(libreria, nombre.as_ptr()) };
            if funcion.is_null() { Err(texto!("PawnIO no tiene {nombre:?}.", "PawnIO does not have {nombre:?}.")) } else { Ok(funcion) }
        };
        let abrir: Abrir = unsafe { transmute(buscar(c"pawnio_open")?) };
        let cargar: Cargar = unsafe { transmute(buscar(c"pawnio_load")?) };
        let ejecutar: Ejecutar = unsafe { transmute(buscar(c"pawnio_execute")?) };

        let mut manejador = null_mut();
        let codigo = unsafe { abrir(&mut manejador) };
        if codigo < 0 {
            return Err(texto!(
                "No pude abrir PawnIO ({codigo:#x}). Ejecuta el programa como administrador.",
                "Could not open PawnIO ({codigo:#x}). Run the program as administrator."
            ));
        }
        let codigo = unsafe { cargar(manejador, modulo.as_ptr(), modulo.len()) };
        if codigo < 0 {
            return Err(texto!("PawnIO rechazó {MODULO} ({codigo:#x}).", "PawnIO rejected {MODULO} ({codigo:#x})."));
        }
        // Nombre acordado entre monitores de hardware para no pisarse al leer por PCI.
        let turnoPci = unsafe { CreateMutexW(null(), 0, aUtf16(r"Global\Access_PCI").as_ptr()) };
        if turnoPci.is_null() {
            return Err(texto!(
                "No pude coordinarme con los otros monitores de hardware.",
                "Could not coordinate with the other hardware monitors."
            ));
        }
        Ok(Driver { manejador, ejecutar, turnoPci })
    }

    fn leer(&self, funcion: &CStr, direccion: u64) -> Result<u64, String> {
        let (mut valor, mut leidos) = (0, 0);
        let codigo = unsafe {
            (self.ejecutar)(self.manejador, funcion.as_ptr(), &direccion, 1, &mut valor, 1, &mut leidos)
        };
        if codigo < 0 || leidos != 1 {
            return Err(texto!(
                "No pude leer el sensor {direccion:#x} de la CPU ({codigo:#x}).",
                "Could not read CPU sensor {direccion:#x} ({codigo:#x})."
            ));
        }
        Ok(valor)
    }

    fn leerMsr(&self, registro: u64) -> Result<u64, String> {
        self.leer(c"ioctl_read_msr", registro)
    }

    fn leerTemperatura(&self) -> Result<f32, String> {
        const LIBRE: u32 = 0;
        const ABANDONADO: u32 = 0x80;
        if !matches!(unsafe { WaitForSingleObject(self.turnoPci, 500) }, LIBRE | ABANDONADO) {
            return Err(texto!(
                "Otro monitor de hardware tiene ocupado el sensor de temperatura.",
                "Another hardware monitor is keeping the temperature sensor busy."
            ));
        }
        let valor = self.leer(c"ioctl_read_smn", SMN_TEMPERATURA);
        unsafe { ReleaseMutex(self.turnoPci) };
        valor.map(convertirTemperatura)
    }

    /// Frecuencia del núcleo más rápido.
    // shortcut: solo cubre los primeros 64 hilos, usar grupos de procesadores si la CPU tiene más.
    fn leerFrecuencia(&self) -> Result<u16, String> {
        let hiloActual = unsafe { GetCurrentThread() };
        let hilos = std::thread::available_parallelism().map_or(1, |n| n.get().min(64));
        let mut maxima = Ok(0);
        let mut original = 0;
        for hilo in 0..hilos {
            let anterior = unsafe { SetThreadAffinityMask(hiloActual, 1 << hilo) };
            if anterior == 0 {
                continue;
            }
            if original == 0 {
                original = anterior;
            }
            match self.leerMsr(MSR_ESTADO_NUCLEO) {
                Ok(valor) => maxima = maxima.map(|m: u16| m.max(convertirFrecuencia(valor))),
                Err(error) => {
                    maxima = Err(error);
                    break;
                }
            }
        }
        if original != 0 {
            unsafe { SetThreadAffinityMask(hiloActual, original) };
        }
        maxima
    }
}

pub struct Cpu {
    driver: Driver,
    juliosPorUnidad: f64,
    energia: u32,
    momento: Instant,
    tiempos: (u64, u64),
}

impl Cpu {
    pub fn abrir() -> Result<Self, String> {
        let driver = Driver::abrir()?;
        let unidad = driver.leerMsr(MSR_UNIDAD_ENERGIA)?;
        Ok(Cpu {
            juliosPorUnidad: 0.5f64.powi((unidad >> 8 & 0x1F) as i32),
            energia: driver.leerMsr(MSR_ENERGIA)? as u32,
            momento: Instant::now(),
            tiempos: leerTiempos(),
            driver,
        })
    }

    pub fn leer(&mut self) -> Result<Lectura, String> {
        let grados = self.driver.leerTemperatura()?;
        let energia = self.driver.leerMsr(MSR_ENERGIA)? as u32;
        let segundos = self.momento.elapsed().as_secs_f64();
        // El contador es de 32 bits y da la vuelta.
        let julios = energia.wrapping_sub(self.energia) as f64 * self.juliosPorUnidad;
        (self.energia, self.momento) = (energia, Instant::now());

        let tiempos = leerTiempos();
        let uso = calcularUso(self.tiempos, tiempos);
        self.tiempos = tiempos;

        let megahercios = self.driver.leerFrecuencia()?;
        Ok(Lectura { grados, uso, vatios: (julios / segundos).round() as u16, megahercios })
    }
}

/// Devuelve (inactivo, total).
fn leerTiempos() -> (u64, u64) {
    let (mut inactivo, mut nucleo, mut usuario) = (0, 0, 0);
    unsafe { GetSystemTimes(&mut inactivo, &mut nucleo, &mut usuario) };
    // El tiempo de núcleo ya incluye el inactivo.
    (inactivo, nucleo + usuario)
}

fn calcularUso(antes: (u64, u64), ahora: (u64, u64)) -> u8 {
    let total = ahora.1.saturating_sub(antes.1);
    if total == 0 {
        return 0;
    }
    let inactivo = ahora.0.saturating_sub(antes.0).min(total);
    ((total - inactivo) as f64 * 100.0 / total as f64).round() as u8
}

fn convertirTemperatura(valor: u64) -> f32 {
    const RANGO_DESPLAZADO: u64 = 0x8_0000;
    let grados = (valor >> 21 & 0x7FF) as f32 * 0.125;
    if valor & RANGO_DESPLAZADO != 0 { grados - 49.0 } else { grados }
}

fn convertirFrecuencia(valor: u64) -> u16 {
    let (multiplicador, divisor) = (valor & 0xFF, valor >> 8 & 0x3F);
    (200 * multiplicador).checked_div(divisor).unwrap_or(0) as u16
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn convierteLosRegistros() {
        assert_eq!(convertirTemperatura(880 << 21 | 0x8_0000), 61.0);
        assert_eq!(convertirTemperatura(488 << 21), 61.0);
        assert_eq!(convertirFrecuencia(8 << 8 | 172), 4300);
        assert_eq!(convertirFrecuencia(0), 0);
    }

    #[test]
    fn calculaElUso() {
        assert_eq!(calcularUso((0, 0), (75, 100)), 25);
        assert_eq!(calcularUso((50, 100), (50, 200)), 100);
        assert_eq!(calcularUso((5, 5), (5, 5)), 0);
    }

    /// Necesita permisos de administrador: cargo test -- --ignored
    #[test]
    #[ignore]
    fn leeLosSensores() {
        let mut cpu = Cpu::abrir().unwrap();
        for _ in 0..8 {
            std::thread::sleep(std::time::Duration::from_secs(1));
            let lectura = cpu.leer().unwrap();
            println!("{lectura:?}");
            assert!((10.0..100.0).contains(&lectura.grados));
            assert!((5..300).contains(&lectura.vatios));
            assert!((500..5000).contains(&lectura.megahercios));
        }
    }
}
