//! Muestra los datos de CPU y GPU en la pantalla del DeepCool AK620 Digital Pro.
#![allow(non_snake_case)]
#![windows_subsystem = "windows"]

#[macro_use]
mod idioma;
mod ajustes;
mod cpu;
mod gpu;
mod inicio;
mod pantalla;
mod ventana;

use std::fs::File;

const MAX_FALLOS_SEGUIDOS: u32 = 30;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lectura {
    pub grados: f32,
    pub uso: u8,
    pub vatios: u16,
    pub megahercios: u16,
}

pub fn aUtf16(texto: &str) -> Vec<u16> {
    texto.encode_utf16().chain([0]).collect()
}

pub struct Estado {
    ajustes: ajustes::Ajustes,
    cpu: cpu::Cpu,
    gpu: gpu::Gpu,
    pantalla: Option<File>,
    segundo: u32,
    fallos: u32,
}

impl Estado {
    fn abrir(ajustes: ajustes::Ajustes) -> Result<Self, String> {
        Ok(Estado {
            ajustes,
            cpu: cpu::Cpu::abrir()?,
            gpu: gpu::Gpu::abrir()?,
            pantalla: Some(pantalla::abrir()?),
            segundo: 0,
            fallos: 0,
        })
    }

    /// Se llama una vez por segundo.
    fn actualizar(&mut self) -> Result<(), String> {
        // La CPU se lee siempre: su contador de energía da la vuelta en minutos y falsearía los vatios.
        let lecturaCpu = self.cpu.leer();
        let lectura = if self.ajustes.tocaCpu(self.segundo) { lecturaCpu } else { self.gpu.leer() };
        self.segundo = self.segundo.wrapping_add(1);

        match lectura.and_then(|l| pantalla::enviar(&mut self.pantalla, &l, self.ajustes.enFahrenheit)) {
            Ok(()) => self.fallos = 0,
            // Al volver de suspensión el USB tarda unos segundos: se reintenta antes de rendirse.
            Err(_) if self.fallos < MAX_FALLOS_SEGUIDOS => self.fallos += 1,
            Err(error) => return Err(error),
        }
        Ok(())
    }
}

fn main() {
    let ajustes = ajustes::Ajustes::cargar();
    idioma::usarIngles(ajustes.enIngles);
    let resultado = if std::env::args().nth(1).as_deref() == Some("--abrir") {
        ventana::abrirMenuDelPrograma()
    } else {
        Estado::abrir(ajustes).and_then(ventana::correr)
    };
    if let Err(error) = resultado {
        ventana::mostrarError(&error);
        std::process::exit(1);
    }
}
