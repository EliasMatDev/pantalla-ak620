//! Mensajes USB de la pantalla (AK500 / AK620 Digital Pro).
use crate::Lectura;
use std::{
    fs::{File, OpenOptions},
    io::Write,
    os::windows::fs::OpenOptionsExt,
    ptr::null,
};

const DISPOSITIVO: &str = "vid_3633&pid_0012";
const CLASE_HID: Guid = Guid(0x4d1e55b2, 0xf16f, 0x11cf, [0x88, 0xcb, 0, 0x11, 0x11, 0, 0, 0x30]);

#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);

#[link(name = "cfgmgr32", kind = "raw-dylib")]
unsafe extern "system" {
    fn CM_Get_Device_Interface_List_SizeW(largo: *mut u32, clase: *const Guid, id: *const u16, opciones: u32) -> u32;
    fn CM_Get_Device_Interface_ListW(clase: *const Guid, id: *const u16, lista: *mut u16, largo: u32, opciones: u32) -> u32;
}

fn buscarRuta() -> Option<String> {
    let mut largo = 0;
    if unsafe { CM_Get_Device_Interface_List_SizeW(&mut largo, &CLASE_HID, null(), 0) } != 0 {
        return None;
    }
    let mut lista = vec![0u16; largo as usize];
    if unsafe { CM_Get_Device_Interface_ListW(&CLASE_HID, null(), lista.as_mut_ptr(), largo, 0) } != 0 {
        return None;
    }
    String::from_utf16_lossy(&lista)
        .split('\0')
        .find(|ruta| ruta.to_lowercase().contains(DISPOSITIVO))
        .map(String::from)
}

pub fn abrir() -> Result<File, String> {
    let ruta = buscarRuta().ok_or_else(|| {
        texto!(
            "No encuentro el AK620 Digital Pro. Revisa su cable USB.",
            "Could not find the AK620 Digital Pro. Check its USB cable."
        )
    })?;
    // Compartir solo lectura impide que dos programas le escriban a la vez a la pantalla.
    const COMPARTIR_LECTURA: u32 = 1;
    OpenOptions::new()
        .write(true)
        .share_mode(COMPARTIR_LECTURA)
        .open(ruta)
        .map_err(|e| texto!(
            "No pude abrir la pantalla. ¿Está abierto DeepCool u otra copia de este programa?\n\n{e}",
            "Could not open the display. Is DeepCool or another copy of this program open?\n\n{e}"
        ))
}

pub fn enviar(pantalla: &mut Option<File>, lectura: &Lectura, enFahrenheit: bool) -> Result<(), String> {
    if pantalla.is_none() {
        *pantalla = Some(abrir()?);
    }
    let resultado = pantalla.as_mut().unwrap().write_all(&armarMensaje(lectura, enFahrenheit));
    if resultado.is_err() {
        *pantalla = None;
    }
    resultado.map_err(|e| texto!("La pantalla dejó de responder.\n\n{e}", "The display stopped responding.\n\n{e}"))
}

fn armarMensaje(lectura: &Lectura, enFahrenheit: bool) -> [u8; 64] {
    let grados = if enFahrenheit { lectura.grados * 1.8 + 32.0 } else { lectura.grados };
    let mut mensaje = [0; 64];
    mensaje[..8].copy_from_slice(&[16, 104, 1, 4, 13, 1, 2, 8]);
    mensaje[8..10].copy_from_slice(&lectura.vatios.to_be_bytes());
    mensaje[10] = enFahrenheit as u8;
    mensaje[11..15].copy_from_slice(&grados.to_be_bytes());
    mensaje[15] = lectura.uso;
    mensaje[16..18].copy_from_slice(&lectura.megahercios.to_be_bytes());
    mensaje[18] = mensaje[1..18].iter().fold(0, |suma: u8, byte| suma.wrapping_add(*byte));
    mensaje[19] = 22;
    mensaje
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const LECTURA: Lectura = Lectura { grados: 61.0, uso: 1, vatios: 76, megahercios: 4300 };

    #[test]
    fn armaElMensajeDocumentado() {
        let esperado = [16, 104, 1, 4, 13, 1, 2, 8, 0, 76, 0, 0x42, 0x74, 0, 0, 1, 0x10, 0xCC, 100, 22];
        let mensaje = armarMensaje(&LECTURA, false);
        assert_eq!(mensaje[..20], esperado);
        assert!(mensaje[20..].iter().all(|b| *b == 0));
    }

    #[test]
    fn convierteAFahrenheit() {
        let mensaje = armarMensaje(&Lectura { grados: 100.0, ..LECTURA }, true);
        assert_eq!(mensaje[10], 1);
        assert_eq!(mensaje[11..15], 212.0f32.to_be_bytes());
    }

    /// Necesita el disipador conectado y DeepCool cerrado: cargo test -- --ignored
    #[test]
    #[ignore]
    fn muestraLaGpuEnLaPantalla() {
        let gpu = crate::gpu::Gpu::abrir().unwrap();
        let mut pantalla = Some(abrir().unwrap());
        for _ in 0..10 {
            let lectura = gpu.leer().unwrap();
            println!("{lectura:?}");
            enviar(&mut pantalla, &lectura, false).unwrap();
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    }
}
