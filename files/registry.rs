//! Windows registry read helpers for Thinkbox Deadline 10.

pub const APP_KEY: &str = "Software\\Thinkbox\\Thinkbox Deadline 10";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Thinkbox Deadline 10";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Thinkbox Deadline 10") },
        RegValue { name: "Version",     value: String::from("v1.4.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Thinkbox Deadline 10") },
        RegValue { name: "Publisher",       value: String::from("Thinkbox") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Thinkbox Deadline 10\\uninstall.exe\"") },
    ]
}
