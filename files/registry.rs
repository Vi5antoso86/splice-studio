//! Windows registry read helpers for Splice Studio.

pub const APP_KEY: &str = "Software\\Splice\\Splice Studio";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Splice Studio";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Splice Studio") },
        RegValue { name: "Version",     value: String::from("v1.9.20") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Splice Studio") },
        RegValue { name: "Publisher",       value: String::from("Splice") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Splice Studio\\uninstall.exe\"") },
    ]
}
