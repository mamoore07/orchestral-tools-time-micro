//! Windows registry read helpers for Orchestral Tools Time Micro.

pub const APP_KEY: &str = "Software\\Orchestral\\Orchestral Tools Time Micro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Orchestral Tools Time Micro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Orchestral Tools Time Micro") },
        RegValue { name: "Version",     value: String::from("v2.8.11") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Orchestral Tools Time Micro") },
        RegValue { name: "Publisher",       value: String::from("Orchestral") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Orchestral Tools Time Micro\\uninstall.exe\"") },
    ]
}
