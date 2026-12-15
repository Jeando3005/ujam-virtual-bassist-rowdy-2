//! Windows registry read helpers for Ujam Virtual Bassist Rowdy 2.

pub const APP_KEY: &str = "Software\\Ujam\\Ujam Virtual Bassist Rowdy 2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ujam Virtual Bassist Rowdy 2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ujam Virtual Bassist Rowdy 2") },
        RegValue { name: "Version",     value: String::from("v1.9.10") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ujam Virtual Bassist Rowdy 2") },
        RegValue { name: "Publisher",       value: String::from("Ujam") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ujam Virtual Bassist Rowdy 2\\uninstall.exe\"") },
    ]
}
