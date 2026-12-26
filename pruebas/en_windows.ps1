# Usa la app en un Windows de verdad y le saca fotos. Lo corre GitHub en equipos que se borran al terminar.
param([string]$Instalador = 'Instalar-RUSTLEEN.exe', [string]$Fotos = 'fotos')

if (-not $env:GITHUB_ACTIONS) { throw 'Esta prueba borra los ajustes de RUSTLEEN y la desinstala. No la corras en tu equipo.' }
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -TypeDefinition @'
using System; using System.Collections.Generic; using System.Runtime.InteropServices; using System.Text;
public static class Ventanas {
    delegate bool Cada(IntPtr v, IntPtr l);
    struct Lugar { public int X0, Y0, X1, Y1; }
    [DllImport("user32.dll")] static extern bool EnumWindows(Cada c, IntPtr l);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr v);
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr v, out Lugar r);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassNameW(IntPtr v, StringBuilder s, int n);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindowW(string clase, string titulo);
    [DllImport("user32.dll")] static extern IntPtr PostMessageW(IntPtr v, uint m, IntPtr w, IntPtr l);
    public static string[] DeLaApp() {
        var lista = new List<string>();
        EnumWindows((v, l) => {
            var s = new StringBuilder(80); GetClassNameW(v, s, 80); Lugar r; GetWindowRect(v, out r);
            if (s.ToString().StartsWith("Rustleen") && IsWindowVisible(v)) lista.Add(s + " (" + r.X0 + ", " + r.Y0 + ") " + (r.X1 - r.X0) + " x " + (r.Y1 - r.Y0));
            return true;
        }, IntPtr.Zero);
        return lista.ToArray();
    }
    // Responde un aviso de Windows: aprieta Sí, o lo cierra si solo tiene Aceptar.
    public static bool Responder(string titulo, bool si) {
        var v = FindWindowW("#32770", titulo);
        if (v != IntPtr.Zero) PostMessageW(v, si ? 0x111u : 0x10u, (IntPtr)(si ? 6 : 0), IntPtr.Zero);
        return v != IntPtr.Zero;
    }
}
'@

$programa = "$env:LOCALAPPDATA\Programs\RUSTLEEN\RUSTLEEN.exe"
$carpeta = "$env:APPDATA\RUSTLEEN"
$registro = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\RUSTLEEN'
$accesos = "$([Environment]::GetFolderPath('Desktop'))\RUSTLEEN.lnk", "$([Environment]::GetFolderPath('Programs'))\RUSTLEEN.lnk"
$fallas = @()

function Comprobar([string]$que, [bool]$bien) {
    if ($bien) { Write-Host "  bien  $que" } else { Write-Host "  MAL   $que"; $script:fallas += $que }
}
function Abiertos { @(Get-Process RUSTLEEN -ErrorAction SilentlyContinue).Count }
function Foto([string]$nombre) {
    $p = [System.Windows.Forms.SystemInformation]::VirtualScreen
    $imagen = [System.Drawing.Bitmap]::new($p.Width, $p.Height)
    [System.Drawing.Graphics]::FromImage($imagen).CopyFromScreen($p.Location, [System.Drawing.Point]::Empty, $p.Size)
    $imagen.Save((Join-Path (Resolve-Path $Fotos) "$nombre.png"))
    [Ventanas]::DeLaApp() | ForEach-Object { Write-Host "        $_" }
}
function Cerrar {
    Start-Process $programa '--cerrar' -Wait
    Start-Sleep 1
    Comprobar 'se cierra cuando se le pide' ((Abiertos) -eq 0)
}
function Ajustar([string[]]$lineas) { [IO.File]::WriteAllLines("$carpeta\ajustes.txt", $lineas) }
function Medir([string]$situacion) {
    $antes = Get-Process RUSTLEEN | Measure-Object CPU -Sum
    Start-Sleep 30
    $despues = Get-Process RUSTLEEN | Measure-Object CPU -Sum
    $privada = Get-CimInstance Win32_PerfRawData_PerfProc_Process -Filter "Name LIKE 'RUSTLEEN%'" | Measure-Object WorkingSetPrivate -Sum
    $script:procesador = ($despues.Sum - $antes.Sum) / 30 * 100
    Write-Host ('        {0}: {1:N2} % de un núcleo, {2:N1} MB de memoria privada, {3} proceso(s)' -f $situacion, $procesador, ($privada.Sum / 1MB), $despues.Count)
}

New-Item $Fotos -ItemType Directory -Force | Out-Null
if (Get-Command Set-DisplayResolution -ErrorAction SilentlyContinue) { Set-DisplayResolution -Width 1920 -Height 1080 -Force -WarningAction SilentlyContinue }
Start-Sleep 2
$so = Get-CimInstance Win32_OperatingSystem
Write-Host "== $($so.Caption) $($so.Version), $env:PROCESSOR_ARCHITECTURE, pantalla de $([System.Windows.Forms.SystemInformation]::PrimaryMonitorSize)"
(New-Object -ComObject Shell.Application).MinimizeAll()

Write-Host '== Instalar'
Start-Process $Instalador
Start-Sleep 12
Foto '1 recien instalada'
Comprobar 'quedó instalada' (Test-Path $programa)
Comprobar 'quedó abierta' ((Abiertos) -eq 1)
Comprobar 'dejó los dos accesos directos' (@($accesos | Where-Object { Test-Path $_ }).Count -eq 2)
Comprobar 'dejó la licencia junto al programa' (Test-Path "$(Split-Path $programa)\Licencia.txt")
Comprobar 'aparece entre las apps de Windows' ((Get-ItemProperty $registro -ErrorAction SilentlyContinue).DisplayName -eq 'RUSTLEEN')
Cerrar

Write-Host '== Con widgets, sin fondo'
$base = 'esconder_barra = no', 'esconder_dock = no', 'pausar_bateria = no', 'barra_derecha = clima | peso | red | volumen | bateria | avisos'
Ajustar $base
Copy-Item "$PSScriptRoot\widgets.txt" "$carpeta\widgets.txt" -Force
Start-Process $programa '--inicio'
Start-Sleep 25
Foto '2 widgets'
Comprobar 'sigue abierta' ((Abiertos) -eq 1)
Comprobar 'se ven la barra, el dock y seis widgets' (@([Ventanas]::DeLaApp() | Where-Object { $_ -match '^Rustleen(Barra|Dock|Widget)' }).Count -eq 8)
Medir 'quieta, con seis widgets'
Comprobar 'descansa cuando no cambia nada' ($procesador -lt 5)
(New-Object -ComObject Shell.Application).ToggleDesktop()
Start-Sleep 3
Foto '3 mostrar el escritorio'
Cerrar

Write-Host '== Con fondo animado'
Ajustar ($base + 'fondo = animado aurora')
Start-Process $programa '--inicio'
Start-Sleep 20
Foto '4 fondo animado'
Comprobar 'el fondo se abre en su propio proceso' ((Abiertos) -eq 2)
Medir 'con el fondo animado'
Comprobar 'el fondo no se come el procesador, aunque aquí no haya tarjeta de video' ($procesador -lt 60)
Cerrar

Write-Host '== Con los ajustes dañados'
Copy-Item "$carpeta\ajustes.txt" "$carpeta\ajustes.anterior" -Force
[IO.File]::WriteAllBytes("$carpeta\ajustes.txt", [byte[]](, 0 * 900))
Start-Process $programa '--inicio'
Start-Sleep 15
Comprobar 'recupera los de antes' ((Abiertos) -eq 2)

Write-Host '== Instalar encima, con la app abierta'
$antes = (Get-FileHash "$carpeta\widgets.txt").Hash
Start-Process $Instalador
Start-Sleep 15
Foto '5 instalada encima'
Comprobar 'quedó abierta, con su fondo' ((Abiertos) -eq 2)
Comprobar 'conservó los widgets' ((Get-FileHash "$carpeta\widgets.txt").Hash -eq $antes)

Write-Host '== Quitar'
Start-Process $programa '--desinstalar'
Start-Sleep 3
Comprobar 'pregunta antes de quitarla' ([Ventanas]::Responder('RUSTLEEN', $true))
Start-Sleep 6
Comprobar 'avisa que la quitó' ([Ventanas]::Responder('RUSTLEEN', $false))
Start-Sleep 8
Foto '6 quitada'
Comprobar 'no queda abierta' ((Abiertos) -eq 0)
Comprobar 'no deja archivos, accesos ni registro' (@($accesos + $carpeta + (Split-Path $programa) + $registro | Where-Object { Test-Path $_ }).Count -eq 0)

$caidas = @(Get-WinEvent -FilterHashtable @{ LogName = 'Application'; ProviderName = 'Application Error' } -ErrorAction SilentlyContinue | Where-Object Message -Match 'RUSTLEEN')
Comprobar 'Windows no anotó ninguna caída' ($caidas.Count -eq 0)
$caidas | ForEach-Object { Write-Host $_.Message }
if ($fallas) { throw "Fallaron $($fallas.Count): $($fallas -join '; ')" }
