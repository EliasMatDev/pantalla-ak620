//! Opciones del menú, guardadas en un archivo junto al programa.
use std::{fs, io, path::PathBuf};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Vista {
    Alternar,
    Cpu,
    Gpu,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ajustes {
    pub vista: Vista,
    pub segundos: u32,
    pub enFahrenheit: bool,
    pub enIngles: bool,
}

const INICIALES: Ajustes = Ajustes { vista: Vista::Alternar, segundos: 5, enFahrenheit: false, enIngles: false };

fn obtenerRuta() -> io::Result<PathBuf> {
    Ok(std::env::current_exe()?.with_file_name("ajustes.txt"))
}

impl Ajustes {
    pub fn cargar() -> Self {
        obtenerRuta().and_then(fs::read_to_string).map_or(INICIALES, |texto| Self::leerTexto(&texto))
    }

    pub fn guardar(&self) -> Result<(), String> {
        obtenerRuta()
            .and_then(|ruta| fs::write(ruta, self.escribirTexto()))
            .map_err(|e| texto!(
                "El cambio funciona, pero no pude guardarlo para la próxima vez.\n\n{e}",
                "The change works, but I could not save it for next time.\n\n{e}"
            ))
    }

    /// Lo que falte o no se entienda queda con su valor inicial.
    fn leerTexto(texto: &str) -> Self {
        let mut ajustes = INICIALES;
        for (clave, valor) in texto.lines().filter_map(|linea| linea.split_once('=')) {
            match (clave, valor) {
                ("vista", "cpu") => ajustes.vista = Vista::Cpu,
                ("vista", "gpu") => ajustes.vista = Vista::Gpu,
                ("segundos", _) => ajustes.segundos = valor.parse().ok().filter(|s| *s > 0).unwrap_or(INICIALES.segundos),
                ("fahrenheit", _) => ajustes.enFahrenheit = valor == "si",
                ("idioma", _) => ajustes.enIngles = valor == "en",
                _ => {}
            }
        }
        ajustes
    }

    fn escribirTexto(&self) -> String {
        let vista = match self.vista {
            Vista::Alternar => "alternar",
            Vista::Cpu => "cpu",
            Vista::Gpu => "gpu",
        };
        let fahrenheit = if self.enFahrenheit { "si" } else { "no" };
        let idioma = if self.enIngles { "en" } else { "es" };
        format!("vista={vista}\nsegundos={}\nfahrenheit={fahrenheit}\nidioma={idioma}\n", self.segundos)
    }

    pub fn tocaCpu(&self, segundo: u32) -> bool {
        match self.vista {
            Vista::Alternar => (segundo / self.segundos).is_multiple_of(2),
            Vista::Cpu => true,
            Vista::Gpu => false,
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn guardaYRecuperaLosAjustes() {
        for vista in [Vista::Alternar, Vista::Cpu, Vista::Gpu] {
            let ajustes = Ajustes { vista, segundos: 10, enFahrenheit: true, enIngles: true };
            assert_eq!(Ajustes::leerTexto(&ajustes.escribirTexto()), ajustes);
        }
        assert_eq!(Ajustes::leerTexto("vista=xyz\nsegundos=0\nbasura"), INICIALES);
    }

    #[test]
    fn eligeLaVista() {
        let ver = |vista| {
            let ajustes = Ajustes { vista, segundos: 2, enFahrenheit: false, enIngles: false };
            (0..5).map(|s| ajustes.tocaCpu(s)).collect::<Vec<_>>()
        };
        assert_eq!(ver(Vista::Alternar), [true, true, false, false, true]);
        assert_eq!(ver(Vista::Cpu), [true; 5]);
        assert_eq!(ver(Vista::Gpu), [false; 5]);
    }
}
