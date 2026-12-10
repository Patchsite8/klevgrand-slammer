//! Windows registry read helpers for Klevgrand Slammer.

pub const APP_KEY: &str = "Software\\Klevgrand\\Klevgrand Slammer";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Klevgrand Slammer";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Klevgrand Slammer") },
        RegValue { name: "Version",     value: String::from("v3.4.4") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Klevgrand Slammer") },
        RegValue { name: "Publisher",       value: String::from("Klevgrand") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Klevgrand Slammer\\uninstall.exe\"") },
    ]
}
