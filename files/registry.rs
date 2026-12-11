//! Windows registry read helpers for Uad Teletronix La 2A.

pub const APP_KEY: &str = "Software\\Uad\\Uad Teletronix La 2A";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Uad Teletronix La 2A";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Uad Teletronix La 2A") },
        RegValue { name: "Version",     value: String::from("v2.5.16") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Uad Teletronix La 2A") },
        RegValue { name: "Publisher",       value: String::from("Uad") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Uad Teletronix La 2A\\uninstall.exe\"") },
    ]
}
