param(
    [string]$InstallerPath = "",
    [switch]$CheckOnly,
    [switch]$NoticeShown,
    [switch]$FromElevatedServer
)

$ErrorActionPreference = "Stop"
$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path

function Test-ViiperApi {
    try {
        $client = New-Object Net.Sockets.TcpClient
        $async = $client.BeginConnect("127.0.0.1", 3242, $null, $null)
        $connected = $async.AsyncWaitHandle.WaitOne(500)
        if (-not $connected) {
            $client.Close()
            return $false
        }
        $client.EndConnect($async)
        $client.Close()
        return $true
    } catch {
        return $false
    }
}

function Test-UsbipInstalled {
    $command = Get-Command "usbip.exe" -ErrorAction SilentlyContinue
    if ($null -ne $command) {
        return $true
    }
    $service = Get-Service -Name "usbip2_ude" -ErrorAction SilentlyContinue
    return ($null -ne $service)
}

function Test-Administrator {
    $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
    $principal = New-Object Security.Principal.WindowsPrincipal($identity)
    return $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
}

function Show-PermissionNotice {
    $title = "Twinpad - Permisos de administrador (Editor: Kanin)"
    $message = @"
Twinpad pide permisos de administrador para activar el mando virtual DualSense en Windows.

Editor / publisher: Kanin (Twinpad)

Que se instalara:
  - VIIPER v0.10.1 (viiper.exe): servidor local que crea el mando DualSense virtual.
  - usbip-win2: driver USB/IP que Windows necesita para conectar ese mando virtual.

A que accede y por que se piden permisos:
  - Instala un driver del kernel y un servicio de Windows (USB/IP y VIIPER). Windows exige permisos de administrador para instalar drivers.
  - Ejecuta el instalador de VIIPER con el parametro "install --no-update".
  - El servidor VIIPER escucha solo en 127.0.0.1:3242 (loopback) para recibir los datos del mando desde Twinpad.
  - Si usbip-win2 no esta instalado, el instalador puede descargarlo desde internet.
  - No accede a tus documentos, fotos, camara, microfono ni a otras redes.

Con estos permisos, Steam y los juegos veran el mando DualSense virtual (VID 054C:0CE6).
Si cancelas, Twinpad sigue funcionando pero sin mando virtual.

Quieres continuar y abrir el aviso de permisos de Windows (UAC)?
"@
    if ([Environment]::UserInteractive) {
        try {
            Add-Type -AssemblyName System.Windows.Forms
            $result = [System.Windows.Forms.MessageBox]::Show(
                $message,
                $title,
                [System.Windows.Forms.MessageBoxButtons]::YesNo,
                [System.Windows.Forms.MessageBoxIcon]::Warning)
            return ($result -eq [System.Windows.Forms.DialogResult]::Yes)
        } catch {
            # Sin ventanas disponibles: se usa la consola.
        }
    }
    Write-Host $message
    $answer = Read-Host "Escribe S para continuar o N para cancelar"
    return ($answer -match "^(s|si|sí|y|yes)$")
}

$apiRunning = Test-ViiperApi
$usbipInstalled = Test-UsbipInstalled
if ($apiRunning -and $usbipInstalled) {
    Write-Host "VIIPER y usbip-win2 ya estan disponibles. El mando virtual DualSense puede usarse."
    exit 0
}

if ($CheckOnly) {
    if (-not $usbipInstalled) {
        Write-Host "usbip-win2 no esta instalado."
    }
    if (-not $apiRunning) {
        Write-Host "VIIPER no esta en ejecucion (Twinpad puede iniciar viiper.exe si esta junto a twinpad-server.exe)."
    }
    exit 1
}

if ([string]::IsNullOrWhiteSpace($InstallerPath)) {
    foreach ($name in @("viiper.exe", "viiper-windows-amd64.exe")) {
        $candidate = Join-Path $scriptDir $name
        if (Test-Path -LiteralPath $candidate) {
            $InstallerPath = $candidate
            break
        }
    }
}

if ([string]::IsNullOrWhiteSpace($InstallerPath) -or -not (Test-Path -LiteralPath $InstallerPath)) {
    Write-Host "No se encontro viiper.exe en la carpeta del paquete."
    Write-Host "Descargalo desde https://github.com/Alia5/VIIPER/releases/tag/v0.10.1"
    Write-Host "y ejecuta: viiper-windows-amd64.exe install --no-update"
    exit 1
}

if (-not $FromElevatedServer -and -not $NoticeShown) {
    if (-not (Show-PermissionNotice)) {
        Write-Host "Instalacion cancelada por el usuario. Twinpad sigue funcionando sin mando virtual."
        exit 1
    }
}

$isAdmin = Test-Administrator
if (-not $isAdmin) {
    if ($FromElevatedServer) {
        Write-Host "Twinpad: este subcomando debe ejecutarse con permisos de administrador."
        exit 1
    }

    $serverExe = $null
    if (-not [string]::IsNullOrWhiteSpace($env:TWINPAD_SERVER_EXE) -and (Test-Path -LiteralPath $env:TWINPAD_SERVER_EXE)) {
        $serverExe = $env:TWINPAD_SERVER_EXE
    }
    if ($null -eq $serverExe) {
        $candidate = Join-Path $scriptDir "twinpad-server.exe"
        if (Test-Path -LiteralPath $candidate) {
            $serverExe = $candidate
        }
    }

    Write-Host "Se abrira el aviso de permisos de Windows (UAC) para Twinpad Servidor PC."
    Write-Host "Editor / publisher: Kanin. Acepta el aviso para instalar VIIPER y usbip-win2."
    try {
        if ($null -ne $serverExe) {
            # CR-230: se eleva el ejecutable de Twinpad para que UAC muestre
            # su icono, su nombre y su editor (Kanin si esta firmado).
            $arguments = "--install-viiper `"$InstallerPath`" `"$PSCommandPath`""
            $elevated = Start-Process -FilePath $serverExe -Verb RunAs -ArgumentList $arguments -Wait -PassThru
        } else {
            Write-Host "No se encontro twinpad-server.exe junto al script; se usara Windows PowerShell para elevar."
            $arguments = "-NoProfile -ExecutionPolicy Bypass -File `"$PSCommandPath`" -InstallerPath `"$InstallerPath`" -NoticeShown"
            $elevated = Start-Process -FilePath "powershell.exe" -Verb RunAs -ArgumentList $arguments -Wait -PassThru
        }
    } catch {
        Write-Host "No se pudo elevar el instalador de VIIPER: $($_.Exception.Message)"
        exit 1
    }
    if ($null -ne $elevated -and $elevated.ExitCode -ne 0) {
        Write-Host "El instalador de VIIPER termino con codigo $($elevated.ExitCode)."
        exit 1
    }
    exit 0
}

Write-Host "Instalando VIIPER y usbip-win2 (Editor: Kanin)..."
try {
    $process = Start-Process -FilePath $InstallerPath -ArgumentList @("install", "--no-update") -Wait -PassThru
} catch {
    Write-Host "No se pudo iniciar el instalador de VIIPER: $($_.Exception.Message)"
    exit 1
}
if ($null -ne $process -and $process.ExitCode -ne 0) {
    Write-Host "El instalador de VIIPER termino con codigo $($process.ExitCode)."
    exit 1
}

if (Test-UsbipInstalled) {
    Write-Host "usbip-win2 quedo instalado. Si Windows pidio reiniciar, reinicia y volve a iniciar Twinpad."
} else {
    Write-Host "El instalador termino. Si Windows pidio reiniciar, reinicia y volve a ejecutar install-viiper.cmd."
}
exit 0
