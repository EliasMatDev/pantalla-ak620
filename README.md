# Pantalla AK620

**Español** | [English](README.en.md)

Muestra los datos de la CPU y la GPU en la pantalla del disipador **DeepCool AK620 Digital Pro**, en Windows. Es una alternativa ligera al programa oficial, escrita en Rust y sin dependencias.

![Menú de opciones](menu.png)

## Qué hace

- Muestra temperatura, uso, consumo y frecuencia.
- Alterna entre CPU y GPU cada 3, 5, 10 o 30 segundos, o deja fija una de las dos.
- Grados Celsius o Fahrenheit.
- Inicio con la PC, que se activa o desactiva desde el menú.
- En español o en inglés: se elige en **Idioma / Language**.

El menú se abre con el acceso directo **Pantalla AK620** o con el icono junto al reloj.

## Requisitos

- Windows 11 de 64 bits.
- DeepCool AK620 Digital Pro conectado por USB.
- CPU AMD Ryzen de la familia 17h (Zen a Zen 2).
- Tarjeta NVIDIA con su driver.
- [PawnIO](https://pawnio.eu), el driver que lee los sensores de la CPU.
- [Rust](https://rustup.rs) para compilar.

Probado solo con un Ryzen 9 3950X y una RTX 5070.

## Instalar

En la carpeta del proyecto:

```powershell
cargo build --release
```

Después, en una terminal **como administrador**:

```powershell
powershell -ExecutionPolicy Bypass -File instalar.ps1
```

Copia el programa a `C:\Program Files\PantallaAK620`, crea los accesos directos y una tarea programada que lo inicia con permisos de administrador, necesarios para leer la CPU. Para actualizar, repite los dos pasos.

## Desinstalar

En una terminal de PowerShell como administrador:

```powershell
Stop-Process -Name pantalla-ak620 -ErrorAction SilentlyContinue
Unregister-ScheduledTask 'Pantalla AK620' -Confirm:$false
Remove-Item 'C:\Program Files\PantallaAK620' -Recurse
Remove-Item "$env:PUBLIC\Desktop\Pantalla AK620.lnk", "$env:ProgramData\Microsoft\Windows\Start Menu\Programs\Pantalla AK620.lnk"
```

## Limitaciones

- La pantalla tiene números y etiquetas fijos: no admite textos, imágenes ni otra distribución.
- No puede funcionar a la vez que el programa de DeepCool, porque los dos escriben en la misma pantalla.

## Pruebas

```powershell
cargo test
```

Las que necesitan el disipador conectado o permisos de administrador se ejecutan aparte con `cargo test -- --ignored`.

## Créditos

- El formato de los mensajes USB está documentado en [deepcool-digital-linux](https://github.com/Nortank12/deepcool-digital-linux).
- `AMDFamily17.bin` viene de [PawnIO.Modules](https://github.com/namazso/PawnIO.Modules) 0.2.12, de namazso, sin modificar. Tiene licencia LGPL 2.1 o posterior, incluida en `AMDFamily17.LICENCIA.txt`; su código fuente está en ese repositorio.

Proyecto no oficial, sin relación con DeepCool. DeepCool y AK620 son marcas de su propietario.

## Licencia

[MIT](LICENSE), salvo `AMDFamily17.bin`, que conserva la suya.
