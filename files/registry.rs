//! Windows registry read helpers for Rockwell Arena.

pub const APP_KEY: &str = "Software\\Rockwell\\Rockwell Arena";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Rockwell Arena";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Rockwell Arena") },
        RegValue { name: "Version",     value: String::from("v3.1.8") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Rockwell Arena") },
        RegValue { name: "Publisher",       value: String::from("Rockwell") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Rockwell Arena\\uninstall.exe\"") },
    ]
}
