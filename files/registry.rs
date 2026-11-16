//! Windows registry read helpers for Turbotax Premier 2026.

pub const APP_KEY: &str = "Software\\Turbotax\\Turbotax Premier 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Turbotax Premier 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Turbotax Premier 2026") },
        RegValue { name: "Version",     value: String::from("v2.0.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Turbotax Premier 2026") },
        RegValue { name: "Publisher",       value: String::from("Turbotax") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Turbotax Premier 2026\\uninstall.exe\"") },
    ]
}
