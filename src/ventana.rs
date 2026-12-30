//! Icono junto al reloj y menú de opciones.
use crate::{Estado, aUtf16, ajustes::{Ajustes, Vista}, idioma, inicio};
use std::{
    cell::{Cell, RefCell},
    mem::zeroed,
    os::windows::process::CommandExt,
    process::Command,
    ptr::{null, null_mut},
    thread::sleep,
    time::Duration,
};

/// Debe coincidir con la tarea que crea instalar.ps1.
pub const NOMBRE: &str = "Pantalla AK620";
const CLASE: &str = "PantallaAK620";
const SEGUNDOS_A_ELEGIR: [u32; 4] = [3, 5, 10, 30];

const OPCION_ALTERNAR: usize = 1;
const OPCION_CPU: usize = 2;
const OPCION_GPU: usize = 3;
const OPCION_FAHRENHEIT: usize = 4;
const OPCION_SALIR: usize = 5;
const OPCION_INICIO: usize = 6;
const OPCION_ESPANOL: usize = 7;
const OPCION_INGLES: usize = 8;
const OPCION_SEGUNDOS: usize = 100;

const WM_DESTROY: u32 = 0x0002;
const WM_NULL: u32 = 0;
const WM_TIMER: u32 = 0x0113;
const WM_LBUTTONUP: isize = 0x0202;
const WM_RBUTTONUP: isize = 0x0205;
const MSG_BANDEJA: u32 = 0x8001;
const MSG_ABRIR_MENU: u32 = 0x8002;

type Manejador = *mut u8;

#[repr(C)]
struct Clase {
    estilo: u32,
    procesar: unsafe extern "system" fn(Manejador, u32, usize, isize) -> isize,
    extraClase: i32,
    extraVentana: i32,
    programa: Manejador,
    icono: Manejador,
    cursor: Manejador,
    fondo: Manejador,
    menu: *const u16,
    nombre: *const u16,
}

#[repr(C)]
struct Punto {
    x: i32,
    y: i32,
}

#[repr(C)]
struct Mensaje {
    ventana: Manejador,
    mensaje: u32,
    w: usize,
    l: isize,
    hora: u32,
    punto: Punto,
}

/// NOTIFYICONDATAW
#[repr(C)]
struct Icono {
    largo: u32,
    ventana: Manejador,
    id: u32,
    campos: u32,
    mensaje: u32,
    icono: Manejador,
    texto: [u16; 128],
    estado: u32,
    mascaraEstado: u32,
    aviso: [u16; 256],
    version: u32,
    tituloAviso: [u16; 64],
    opcionesAviso: u32,
    guid: [u32; 4],
    iconoAviso: Manejador,
}

#[link(name = "user32", kind = "raw-dylib")]
unsafe extern "system" {
    fn MessageBoxW(ventana: Manejador, texto: *const u16, titulo: *const u16, tipo: u32) -> i32;
    fn SetProcessDpiAwarenessContext(contexto: isize) -> i32;
    fn RegisterClassW(clase: *const Clase) -> u16;
    fn RegisterWindowMessageW(nombre: *const u16) -> u32;
    fn CreateWindowExW(
        estiloExtra: u32, clase: *const u16, titulo: *const u16, estilo: u32, x: i32, y: i32, ancho: i32, alto: i32,
        padre: Manejador, menu: Manejador, programa: Manejador, datos: *const u8,
    ) -> Manejador;
    fn DefWindowProcW(ventana: Manejador, mensaje: u32, w: usize, l: isize) -> isize;
    fn DestroyWindow(ventana: Manejador) -> i32;
    fn GetMessageW(mensaje: *mut Mensaje, ventana: Manejador, minimo: u32, maximo: u32) -> i32;
    fn DispatchMessageW(mensaje: *const Mensaje) -> isize;
    fn PostMessageW(ventana: Manejador, mensaje: u32, w: usize, l: isize) -> i32;
    fn PostQuitMessage(codigo: i32);
    fn ChangeWindowMessageFilterEx(ventana: Manejador, mensaje: u32, accion: u32, estado: *mut u8) -> i32;
    fn SetTimer(ventana: Manejador, id: usize, milisegundos: u32, funcion: *const u8) -> usize;
    fn KillTimer(ventana: Manejador, id: usize) -> i32;
    fn LoadImageW(programa: Manejador, nombre: *const u16, tipo: u32, ancho: i32, alto: i32, opciones: u32) -> Manejador;
    fn GetSystemMetrics(indice: i32) -> i32;
    fn CreatePopupMenu() -> Manejador;
    fn AppendMenuW(menu: Manejador, opciones: u32, id: usize, texto: *const u16) -> i32;
    fn DestroyMenu(menu: Manejador) -> i32;
    fn TrackPopupMenu(menu: Manejador, opciones: u32, x: i32, y: i32, cero: i32, ventana: Manejador, area: *const u8) -> i32;
    fn GetCursorPos(punto: *mut Punto) -> i32;
    fn SetForegroundWindow(ventana: Manejador) -> i32;
    fn FindWindowW(clase: *const u16, titulo: *const u16) -> Manejador;
    fn GetWindowThreadProcessId(ventana: Manejador, proceso: *mut u32) -> u32;
    fn AllowSetForegroundWindow(proceso: u32) -> i32;
}

#[link(name = "shell32", kind = "raw-dylib")]
unsafe extern "system" {
    fn Shell_NotifyIconW(accion: u32, icono: *const Icono) -> i32;
}

#[link(name = "kernel32", kind = "raw-dylib")]
unsafe extern "system" {
    fn GetModuleHandleW(nombre: *const u16) -> Manejador;
}

thread_local! {
    static ESTADO: RefCell<Option<Estado>> = const { RefCell::new(None) };
    static MSG_BARRA_CREADA: Cell<u32> = const { Cell::new(0) };
}

/// No mostrar ventanas ni menús dentro de `accion`: atienden el temporizador y pedirían el estado otra vez.
fn conEstado<T>(accion: impl FnOnce(&mut Estado) -> T) -> T {
    ESTADO.with_borrow_mut(|estado| accion(estado.as_mut().expect("el estado se crea antes que la ventana")))
}

pub fn mostrarError(error: &str) {
    const ICONO_ERROR: u32 = 0x10;
    unsafe { MessageBoxW(null_mut(), aUtf16(error).as_ptr(), aUtf16(NOMBRE).as_ptr(), ICONO_ERROR) };
}

pub fn correr(estado: Estado) -> Result<(), String> {
    const PERMITIR: u32 = 1;
    const DPI_POR_MONITOR: isize = -4;
    ESTADO.set(Some(estado));
    let nombre = aUtf16(CLASE);
    unsafe {
        SetProcessDpiAwarenessContext(DPI_POR_MONITOR);
        MSG_BARRA_CREADA.set(RegisterWindowMessageW(aUtf16("TaskbarCreated").as_ptr()));
        let programa = GetModuleHandleW(null());
        let clase = Clase {
            estilo: 0,
            procesar,
            extraClase: 0,
            extraVentana: 0,
            programa,
            icono: null_mut(),
            cursor: null_mut(),
            fondo: null_mut(),
            menu: null(),
            nombre: nombre.as_ptr(),
        };
        RegisterClassW(&clase);
        let ventana = CreateWindowExW(
            0, nombre.as_ptr(), aUtf16(NOMBRE).as_ptr(), 0, 0, 0, 0, 0, null_mut(), null_mut(), programa, null(),
        );
        if ventana.is_null() {
            return Err(texto!("No pude crear el menú.", "Could not create the menu."));
        }
        // El programa corre como administrador: sin esto Windows descarta los mensajes del escritorio.
        for mensaje in [MSG_BANDEJA, MSG_ABRIR_MENU, MSG_BARRA_CREADA.get()] {
            ChangeWindowMessageFilterEx(ventana, mensaje, PERMITIR, null_mut());
        }
        ponerIcono(ventana);
        SetTimer(ventana, 1, 1000, null());

        let mut mensaje: Mensaje = zeroed();
        while GetMessageW(&mut mensaje, null_mut(), 0, 0) > 0 {
            DispatchMessageW(&mensaje);
        }
    }
    Ok(())
}

unsafe extern "system" fn procesar(ventana: Manejador, mensaje: u32, w: usize, l: isize) -> isize {
    match mensaje {
        WM_TIMER => {
            if let Err(error) = conEstado(Estado::actualizar) {
                unsafe { KillTimer(ventana, 1) };
                mostrarError(&error);
                unsafe { DestroyWindow(ventana) };
            }
        }
        MSG_BANDEJA if matches!(l, WM_LBUTTONUP | WM_RBUTTONUP) => abrirMenu(ventana),
        MSG_ABRIR_MENU => abrirMenu(ventana),
        WM_DESTROY => unsafe {
            quitarIcono(ventana);
            PostQuitMessage(0);
        },
        // El Explorador se reinició y perdió los iconos.
        _ if mensaje == MSG_BARRA_CREADA.get() => ponerIcono(ventana),
        _ => return unsafe { DefWindowProcW(ventana, mensaje, w, l) },
    }
    0
}

fn describirIcono(ventana: Manejador) -> Icono {
    let mut icono: Icono = unsafe { zeroed() };
    icono.largo = size_of::<Icono>() as u32;
    icono.ventana = ventana;
    icono.id = 1;
    icono
}

fn ponerIcono(ventana: Manejador) {
    const AGREGAR: u32 = 0;
    const CON_MENSAJE_ICONO_Y_TEXTO: u32 = 1 | 2 | 4;
    const TIPO_ICONO: u32 = 1;
    const ANCHO_CHICO: i32 = 49;
    const ALTO_CHICO: i32 = 50;
    let mut icono = describirIcono(ventana);
    icono.campos = CON_MENSAJE_ICONO_Y_TEXTO;
    icono.mensaje = MSG_BANDEJA;
    let texto = aUtf16(NOMBRE);
    icono.texto[..texto.len()].copy_from_slice(&texto);
    unsafe {
        let logo = 1 as *const u16;
        icono.icono = LoadImageW(GetModuleHandleW(null()), logo, TIPO_ICONO, GetSystemMetrics(ANCHO_CHICO), GetSystemMetrics(ALTO_CHICO), 0);
        Shell_NotifyIconW(AGREGAR, &icono);
    }
}

fn quitarIcono(ventana: Manejador) {
    const QUITAR: u32 = 2;
    unsafe { Shell_NotifyIconW(QUITAR, &describirIcono(ventana)) };
}

fn abrirMenu(ventana: Manejador) {
    const MARCADA: u32 = 0x8;
    const APAGADA: u32 = 0x1;
    const SUBMENU: u32 = 0x10;
    const SEPARADOR: u32 = 0x800;
    const DEVOLVER_OPCION: u32 = 0x100;

    let ajustes = conEstado(|estado| estado.ajustes);
    let iniciaConLaPc = inicio::estaActivo();
    let marcar = |activa| if activa { MARCADA } else { 0 };
    let opcion = unsafe {
        let agregar = |menu, opciones, id, texto: &str| AppendMenuW(menu, opciones, id, aUtf16(texto).as_ptr());
        let menu = CreatePopupMenu();
        agregar(menu, marcar(ajustes.vista == Vista::Alternar), OPCION_ALTERNAR, &texto!("&Alternar CPU y GPU", "&Alternate CPU and GPU"));
        agregar(menu, marcar(ajustes.vista == Vista::Cpu), OPCION_CPU, &texto!("Solo &CPU", "&CPU only"));
        agregar(menu, marcar(ajustes.vista == Vista::Gpu), OPCION_GPU, &texto!("Solo &GPU", "&GPU only"));
        agregar(menu, SEPARADOR, 0, "");
        let tiempos = CreatePopupMenu();
        for segundos in SEGUNDOS_A_ELEGIR {
            let id = OPCION_SEGUNDOS + segundos as usize;
            agregar(tiempos, marcar(ajustes.segundos == segundos), id, &texto!("{segundos} segundos", "{segundos} seconds"));
        }
        let apagada = if ajustes.vista == Vista::Alternar { 0 } else { APAGADA };
        agregar(menu, SUBMENU | apagada, tiempos as usize, &texto!("Cambiar cada", "Change every"));
        agregar(menu, marcar(ajustes.enFahrenheit), OPCION_FAHRENHEIT, &texto!("Usar &Fahrenheit", "Use &Fahrenheit"));
        agregar(menu, marcar(iniciaConLaPc), OPCION_INICIO, &texto!("&Iniciar con la PC", "&Start with the PC"));
        let idiomas = CreatePopupMenu();
        agregar(idiomas, marcar(!ajustes.enIngles), OPCION_ESPANOL, "E&spañol");
        agregar(idiomas, marcar(ajustes.enIngles), OPCION_INGLES, "&English");
        agregar(menu, SUBMENU, idiomas as usize, "Idioma / &Language");
        agregar(menu, SEPARADOR, 0, "");
        agregar(menu, 0, OPCION_SALIR, &texto!("&Salir", "E&xit"));

        let mut punto = Punto { x: 0, y: 0 };
        GetCursorPos(&mut punto);
        // Sin estar al frente, el menú no se cerraría al hacer clic fuera.
        SetForegroundWindow(ventana);
        let opcion = TrackPopupMenu(menu, DEVOLVER_OPCION, punto.x, punto.y, 0, ventana, null());
        PostMessageW(ventana, WM_NULL, 0, 0);
        DestroyMenu(menu);
        opcion as usize
    };

    match opcion {
        0 => {}
        OPCION_SALIR => {
            unsafe { DestroyWindow(ventana) };
        }
        OPCION_INICIO => {
            if let Err(error) = inicio::cambiar(!iniciaConLaPc) {
                mostrarError(&error);
            }
        }
        _ => {
            let guardado = conEstado(|estado| {
                aplicarOpcion(&mut estado.ajustes, opcion);
                idioma::usarIngles(estado.ajustes.enIngles);
                estado.segundo = 0;
                estado.ajustes.guardar()
            });
            if let Err(error) = guardado {
                mostrarError(&error);
            }
        }
    }
}

fn aplicarOpcion(ajustes: &mut Ajustes, opcion: usize) {
    match opcion {
        OPCION_ALTERNAR => ajustes.vista = Vista::Alternar,
        OPCION_CPU => ajustes.vista = Vista::Cpu,
        OPCION_GPU => ajustes.vista = Vista::Gpu,
        OPCION_FAHRENHEIT => ajustes.enFahrenheit = !ajustes.enFahrenheit,
        OPCION_ESPANOL => ajustes.enIngles = false,
        OPCION_INGLES => ajustes.enIngles = true,
        _ => ajustes.segundos = (opcion - OPCION_SEGUNDOS) as u32,
    }
}

/// Lo usa el acceso directo: arranca el programa si hace falta y abre su menú.
pub fn abrirMenuDelPrograma() -> Result<(), String> {
    const SIN_CONSOLA: u32 = 0x0800_0000;
    let clase = aUtf16(CLASE);
    let buscar = || unsafe { FindWindowW(clase.as_ptr(), null()) };

    let mut ventana = buscar();
    if ventana.is_null() {
        // La tarea ya tiene permisos de administrador, así no aparece el aviso de Windows.
        let salida = Command::new("schtasks").args(["/run", "/tn", NOMBRE]).creation_flags(SIN_CONSOLA).output();
        if !salida.is_ok_and(|s| s.status.success()) {
            return Err(texto!(
                "No pude iniciar el programa. Vuelve a ejecutar instalar.ps1 como administrador.",
                "Could not start the program. Run instalar.ps1 again as administrator."
            ));
        }
        for _ in 0..50 {
            sleep(Duration::from_millis(100));
            ventana = buscar();
            if !ventana.is_null() {
                break;
            }
        }
    }
    // Si no apareció, el propio programa ya mostró el motivo.
    if !ventana.is_null() {
        let mut proceso = 0;
        unsafe {
            GetWindowThreadProcessId(ventana, &mut proceso);
            AllowSetForegroundWindow(proceso);
            PostMessageW(ventana, MSG_ABRIR_MENU, 0, 0);
        }
    }
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lasEstructurasMidenLoQueEsperaWindows() {
        assert_eq!(size_of::<Icono>(), 976);
        assert_eq!(size_of::<Clase>(), 72);
        assert_eq!(size_of::<Mensaje>(), 48);
    }

    #[test]
    fn aplicaCadaOpcion() {
        let mut ajustes = Ajustes { vista: Vista::Alternar, segundos: 5, enFahrenheit: false, enIngles: false };
        aplicarOpcion(&mut ajustes, OPCION_GPU);
        aplicarOpcion(&mut ajustes, OPCION_SEGUNDOS + 30);
        aplicarOpcion(&mut ajustes, OPCION_FAHRENHEIT);
        aplicarOpcion(&mut ajustes, OPCION_INGLES);
        assert_eq!(ajustes, Ajustes { vista: Vista::Gpu, segundos: 30, enFahrenheit: true, enIngles: true });
        aplicarOpcion(&mut ajustes, OPCION_FAHRENHEIT);
        aplicarOpcion(&mut ajustes, OPCION_CPU);
        aplicarOpcion(&mut ajustes, OPCION_ESPANOL);
        assert_eq!(ajustes, Ajustes { vista: Vista::Cpu, segundos: 30, enFahrenheit: false, enIngles: false });
    }
}
