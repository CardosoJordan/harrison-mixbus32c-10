//! Windows registry read helpers for Harrison Mixbus32C 10.

pub const APP_KEY: &str = "Software\\Harrison\\Harrison Mixbus32C 10";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Harrison Mixbus32C 10";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Harrison Mixbus32C 10") },
        RegValue { name: "Version",     value: String::from("v3.5.16") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Harrison Mixbus32C 10") },
        RegValue { name: "Publisher",       value: String::from("Harrison") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Harrison Mixbus32C 10\\uninstall.exe\"") },
    ]
}
