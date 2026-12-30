//! Idioma de los textos: español o inglés.
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

static EN_INGLES: AtomicBool = AtomicBool::new(false);

pub fn usarIngles(activo: bool) {
    EN_INGLES.store(activo, Relaxed);
}

pub fn estaEnIngles() -> bool {
    EN_INGLES.load(Relaxed)
}

/// Como `format!`, con el texto en español y en inglés.
macro_rules! texto {
    ($espanol:literal, $ingles:literal) => {
        if crate::idioma::estaEnIngles() { format!($ingles) } else { format!($espanol) }
    };
}
