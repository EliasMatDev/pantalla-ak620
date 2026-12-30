//! Activa o desactiva el arranque al iniciar sesión.
//! Solo cambia el desencadenante: la tarea sigue activa porque el acceso directo la necesita.
use crate::ventana::NOMBRE;
use std::{os::windows::process::CommandExt, process::Command};

const SIN_CONSOLA: u32 = 0x0800_0000;
/// Ruta completa: el programa corre como administrador y no debe buscarlo en el PATH.
const POWERSHELL: &str = r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe";

pub fn estaActivo() -> bool {
    Command::new("schtasks")
        .args(["/query", "/tn", NOMBRE, "/xml"])
        .creation_flags(SIN_CONSOLA)
        .output()
        .is_ok_and(|salida| salida.status.success() && leerXml(&String::from_utf8_lossy(&salida.stdout)))
}

pub fn cambiar(activo: bool) -> Result<(), String> {
    let orden = format!(
        "$ErrorActionPreference='Stop'; $t=Get-ScheduledTask -TaskName '{NOMBRE}'; \
         $t.Triggers[0].Enabled=${activo}; $t | Set-ScheduledTask"
    );
    let salida = Command::new(POWERSHELL)
        .args(["-NoProfile", "-NonInteractive", "-Command", &orden])
        .creation_flags(SIN_CONSOLA)
        .output();
    if salida.is_ok_and(|s| s.status.success()) && estaActivo() == activo {
        Ok(())
    } else {
        Err(texto!(
            "No pude cambiar el inicio con la PC. Vuelve a ejecutar instalar.ps1 como administrador.",
            "Could not change the start with the PC. Run instalar.ps1 again as administrator."
        ))
    }
}

/// Windows omite `Enabled` cuando vale true, y la tarea tiene otro `Enabled` fuera del desencadenante.
fn leerXml(xml: &str) -> bool {
    xml.split_once("<LogonTrigger>")
        .and_then(|(_, resto)| resto.split_once("</LogonTrigger>"))
        .is_some_and(|(desencadenante, _)| !desencadenante.contains("<Enabled>false</Enabled>"))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn leeSoloElDesencadenante() {
        let tarea = |dentro: &str, fuera: &str| {
            leerXml(&format!("<Triggers><LogonTrigger>{dentro}</LogonTrigger></Triggers><Settings>{fuera}</Settings>"))
        };
        assert!(tarea("<Delay>PT10S</Delay>", ""));
        assert!(tarea("<Enabled>true</Enabled>", "<Enabled>false</Enabled>"));
        assert!(!tarea("<Enabled>false</Enabled>", "<Enabled>true</Enabled>"));
        assert!(!leerXml("<Triggers />"));
    }
}
