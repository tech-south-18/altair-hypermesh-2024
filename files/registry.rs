//! Windows registry read helpers for Altair Hypermesh 2024.

pub const APP_KEY: &str = "Software\\Altair\\Altair Hypermesh 2024";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Altair Hypermesh 2024";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Altair Hypermesh 2024") },
        RegValue { name: "Version",     value: String::from("v3.0.28") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Altair Hypermesh 2024") },
        RegValue { name: "Publisher",       value: String::from("Altair") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Altair Hypermesh 2024\\uninstall.exe\"") },
    ]
}
