//! Windows registry read helpers for Cinesamples Cinebrass Core Full.

pub const APP_KEY: &str = "Software\\Cinesamples\\Cinesamples Cinebrass Core Full";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cinesamples Cinebrass Core Full";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cinesamples Cinebrass Core Full") },
        RegValue { name: "Version",     value: String::from("v3.7.15") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cinesamples Cinebrass Core Full") },
        RegValue { name: "Publisher",       value: String::from("Cinesamples") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cinesamples Cinebrass Core Full\\uninstall.exe\"") },
    ]
}
