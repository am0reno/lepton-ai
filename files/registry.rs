//! Windows registry read helpers for Lepton Ai.

pub const APP_KEY: &str = "Software\\Lepton\\Lepton Ai";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Lepton Ai";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Lepton Ai") },
        RegValue { name: "Version",     value: String::from("v3.9.23") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Lepton Ai") },
        RegValue { name: "Publisher",       value: String::from("Lepton") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Lepton Ai\\uninstall.exe\"") },
    ]
}
