//! Windows registry read helpers for Gforce String Machine.

pub const APP_KEY: &str = "Software\\Gforce\\Gforce String Machine";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Gforce String Machine";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Gforce String Machine") },
        RegValue { name: "Version",     value: String::from("v4.1.22") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Gforce String Machine") },
        RegValue { name: "Publisher",       value: String::from("Gforce") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Gforce String Machine\\uninstall.exe\"") },
    ]
}
