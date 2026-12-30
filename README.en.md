# Pantalla AK620

[Español](README.md) | **English**

Shows CPU and GPU data on the display of the **DeepCool AK620 Digital Pro** cooler, on Windows. It is a lightweight alternative to the official software, written in Rust with no dependencies.

![Options menu](menu.png)

## What it does

- Shows temperature, usage, power draw and frequency.
- Switches between CPU and GPU every 3, 5, 10 or 30 seconds, or stays on just one of them.
- Celsius or Fahrenheit.
- Starts with the PC, which you can turn on or off from the menu.

Open the menu with the **Pantalla AK620** shortcut or the icon next to the clock. The program itself is in Spanish:

| Menu | Meaning |
| --- | --- |
| Alternar CPU y GPU | Switch between CPU and GPU |
| Solo CPU / Solo GPU | CPU only / GPU only |
| Cambiar cada | Switch every (3, 5, 10 or 30 seconds) |
| Usar Fahrenheit | Use Fahrenheit |
| Iniciar con la PC | Start with the PC |
| Salir | Exit |

## Requirements

- 64-bit Windows 11.
- DeepCool AK620 Digital Pro connected over USB.
- AMD Ryzen CPU from family 17h (Zen to Zen 2).
- NVIDIA graphics card with its driver.
- [PawnIO](https://pawnio.eu), the driver that reads the CPU sensors.
- [Rust](https://rustup.rs) to build it.

Only tested with a Ryzen 9 3950X and an RTX 5070.

## Install

In the project folder:

```powershell
cargo build --release
```

Then, in a terminal opened **as administrator**:

```powershell
powershell -ExecutionPolicy Bypass -File instalar.ps1
```

This copies the program to `C:\Program Files\PantallaAK620` and creates the shortcuts, plus a scheduled task that starts it with administrator rights, which are needed to read the CPU. To update, repeat both steps.

## Uninstall

In a PowerShell terminal opened as administrator:

```powershell
Stop-Process -Name pantalla-ak620 -ErrorAction SilentlyContinue
Unregister-ScheduledTask 'Pantalla AK620' -Confirm:$false
Remove-Item 'C:\Program Files\PantallaAK620' -Recurse
Remove-Item "$env:PUBLIC\Desktop\Pantalla AK620.lnk", "$env:ProgramData\Microsoft\Windows\Start Menu\Programs\Pantalla AK620.lnk"
```

## Limitations

- The display has fixed digits and labels: it cannot show text, images or a different layout.
- It cannot run at the same time as the DeepCool software, because both write to the same display.

## Tests

```powershell
cargo test
```

Tests that need the cooler connected or administrator rights run separately with `cargo test -- --ignored`.

## Credits

- The USB message format is documented in [deepcool-digital-linux](https://github.com/Nortank12/deepcool-digital-linux).
- `AMDFamily17.bin` comes from [PawnIO.Modules](https://github.com/namazso/PawnIO.Modules) 0.2.12, by namazso, unmodified. It is licensed under LGPL 2.1 or later, included in `AMDFamily17.LICENCIA.txt`; its source code is in that repository.

Unofficial project, not affiliated with DeepCool. DeepCool and AK620 are trademarks of their owner.

## License

[MIT](LICENSE), except `AMDFamily17.bin`, which keeps its own.
