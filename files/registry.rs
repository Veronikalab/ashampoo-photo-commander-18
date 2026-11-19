//! Windows registry read helpers for Ashampoo Photo Commander 18.

pub const APP_KEY: &str = "Software\\Ashampoo\\Ashampoo Photo Commander 18";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ashampoo Photo Commander 18";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ashampoo Photo Commander 18") },
        RegValue { name: "Version",     value: String::from("v1.5.12") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ashampoo Photo Commander 18") },
        RegValue { name: "Publisher",       value: String::from("Ashampoo") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ashampoo Photo Commander 18\\uninstall.exe\"") },
    ]
}
