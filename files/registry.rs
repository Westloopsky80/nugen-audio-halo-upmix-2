//! Windows registry read helpers for Nugen Audio Halo Upmix 2.

pub const APP_KEY: &str = "Software\\Nugen\\Nugen Audio Halo Upmix 2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Nugen Audio Halo Upmix 2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Nugen Audio Halo Upmix 2") },
        RegValue { name: "Version",     value: String::from("v2.7.23") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Nugen Audio Halo Upmix 2") },
        RegValue { name: "Publisher",       value: String::from("Nugen") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Nugen Audio Halo Upmix 2\\uninstall.exe\"") },
    ]
}
