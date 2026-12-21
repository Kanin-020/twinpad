//! Permisos de administrador en Windows (SPEC-010 W11, CR-230).
//!
//! `install-viiper.ps1` muestra primero un aviso claro con el editor
//! «Kanin». Si el usuario acepta, eleva el propio `twinpad-server.exe` con
//! `--install-viiper <instalador> <script>` para que el aviso de Windows
//! (UAC) muestre el nombre y el editor del ejecutable de Twinpad, no el de
//! Windows PowerShell. Este módulo interpreta ese subcomando y ejecuta el
//! script ya elevado.

use std::path::PathBuf;
use std::process::Command;

/// Subcomando interno que usa el script de instalación al elevar permisos.
pub const INSTALL_FLAG: &str = "--install-viiper";

/// Rutas que necesita el subcomando elevado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallRequest {
    /// Instalador `viiper.exe` incluido en el paquete.
    pub installer: PathBuf,
    /// Script `install-viiper.ps1` que completa la instalación.
    pub script: PathBuf,
}

/// Reconoce `--install-viiper <instalador> <script>` al inicio de los
/// argumentos. Devuelve `None` si no es ese subcomando, o el resultado del
/// análisis si lo es.
pub fn parse_install_request(args: &[String]) -> Option<Result<InstallRequest, String>> {
    if args.first().map(String::as_str) != Some(INSTALL_FLAG) {
        return None;
    }
    let Some(installer) = args.get(1) else {
        return Some(Err(
            "falta la ruta del instalador de VIIPER para --install-viiper".to_string(),
        ));
    };
    let Some(script) = args.get(2) else {
        return Some(Err(
            "falta la ruta de install-viiper.ps1 para --install-viiper".to_string(),
        ));
    };
    Some(Ok(InstallRequest {
        installer: PathBuf::from(installer),
        script: PathBuf::from(script),
    }))
}

/// Ejecuta `install-viiper.ps1 -InstallerPath <instalador> -FromElevatedServer`
/// con Windows PowerShell. El script omite el aviso y la elevación porque ya
/// se mostraron y elevaron antes de llegar aquí.
pub fn run_install(request: &InstallRequest) -> Result<(), String> {
    if !request.installer.is_file() {
        return Err(format!(
            "no se encontró el instalador de VIIPER: {}",
            request.installer.display()
        ));
    }
    if !request.script.is_file() {
        return Err(format!(
            "no se encontró el script de instalación: {}",
            request.script.display()
        ));
    }
    let powershell = std::env::var_os("SystemRoot")
        .map(|root| {
            PathBuf::from(root)
                .join("System32")
                .join("WindowsPowerShell")
                .join("v1.0")
                .join("powershell.exe")
        })
        .filter(|path| path.is_file())
        .unwrap_or_else(|| PathBuf::from("powershell.exe"));
    let status = Command::new(powershell)
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(&request.script)
        .arg("-InstallerPath")
        .arg(&request.installer)
        .arg("-FromElevatedServer")
        .status()
        .map_err(|error| format!("no se pudo ejecutar el instalador de VIIPER: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "el instalador de VIIPER terminó con código {}",
            status.code().unwrap_or(-1)
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_string()).collect()
    }

    /// TEST-0337 — verifies CR-230: el subcomando interno de instalación
    /// solo se activa con `--install-viiper` y exige instalador y script.
    #[test]
    fn install_request_parses_flag_and_paths() {
        assert_eq!(parse_install_request(&args(&["8420"])), None);
        assert_eq!(
            parse_install_request(&args(&["--install-viiper", "C:\\pkg\\viiper.exe"])),
            Some(Err(
                "falta la ruta de install-viiper.ps1 para --install-viiper".to_string()
            ))
        );
        assert_eq!(
            parse_install_request(&args(&["--install-viiper"])),
            Some(Err(
                "falta la ruta del instalador de VIIPER para --install-viiper".to_string()
            ))
        );
        assert_eq!(
            parse_install_request(&args(&[
                "--install-viiper",
                "C:\\pkg\\viiper.exe",
                "C:\\pkg\\install-viiper.ps1",
            ])),
            Some(Ok(InstallRequest {
                installer: PathBuf::from("C:\\pkg\\viiper.exe"),
                script: PathBuf::from("C:\\pkg\\install-viiper.ps1"),
            }))
        );
    }
}
