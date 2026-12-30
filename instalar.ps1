#Requires -RunAsAdministrator
# Instala o actualiza el programa. Antes: cargo build --release
$ErrorActionPreference = 'Stop'
$nombre = 'Pantalla AK620'
# En Archivos de programa solo escribe un administrador: nadie puede cambiar el exe que arranca con permisos.
$destino = Join-Path $env:ProgramFiles 'PantallaAK620'
$exe = Join-Path $destino 'pantalla-ak620.exe'

Get-Process pantalla-ak620 -ErrorAction SilentlyContinue | Stop-Process -Force -PassThru | Wait-Process
New-Item -ItemType Directory -Force $destino | Out-Null
# Windows puede tardar un poco en soltar el exe recien cerrado.
for ($intento = 1; ; $intento++) {
    try {
        Copy-Item "$PSScriptRoot\target\release\pantalla-ak620.exe", "$PSScriptRoot\AMDFamily17.bin" $destino -Force
        break
    } catch [IO.IOException] {
        if ($intento -eq 20) { throw }
        Start-Sleep -Milliseconds 500
    }
}

$usuario = [Security.Principal.WindowsIdentity]::GetCurrent().Name
$inicio = New-ScheduledTaskTrigger -AtLogOn -User $usuario
$inicio.Delay = 'PT10S'
# Al actualizar se respeta si el inicio con la PC estaba desactivado desde el menu.
$anterior = Get-ScheduledTask $nombre -ErrorAction SilentlyContinue
if ($anterior) { $inicio.Enabled = $anterior.Triggers[0].Enabled }
$tarea = @{
    TaskName  = $nombre
    Action    = New-ScheduledTaskAction -Execute $exe
    Trigger   = $inicio
    Principal = New-ScheduledTaskPrincipal -UserId $usuario -LogonType Interactive -RunLevel Highest
    # Sin limite de tiempo: Windows cierra las tareas a los 3 dias por defecto.
    Settings  = New-ScheduledTaskSettingsSet -ExecutionTimeLimit 0 -MultipleInstances IgnoreNew -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries
}
Register-ScheduledTask @tarea -Force | Out-Null

# El acceso directo abre el menu; si hace falta, arranca la tarea sin el aviso de administrador.
$consola = New-Object -ComObject WScript.Shell
foreach ($carpeta in 'CommonDesktopDirectory', 'CommonPrograms') {
    $acceso = $consola.CreateShortcut((Join-Path ([Environment]::GetFolderPath($carpeta)) "$nombre.lnk"))
    $acceso.TargetPath = $exe
    $acceso.Arguments = '--abrir'
    $acceso.IconLocation = "$exe,0"
    $acceso.Description = 'Muestra CPU y GPU en la pantalla del disipador'
    $acceso.Save()
}
Start-ScheduledTask $nombre
