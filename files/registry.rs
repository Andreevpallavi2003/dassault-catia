//! Windows registry read helpers for Dassault Catia.

pub const APP_KEY: &str = "Software\\Dassault\\Dassault Catia";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Dassault Catia";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Dassault Catia") },
        RegValue { name: "Version",     value: String::from("v2.0.5") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Dassault Catia") },
        RegValue { name: "Publisher",       value: String::from("Dassault") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Dassault Catia\\uninstall.exe\"") },
    ]
}
