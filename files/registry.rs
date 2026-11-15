//! Windows registry read helpers for Auslogics Boostspeed Pro.

pub const APP_KEY: &str = "Software\\Auslogics\\Auslogics Boostspeed Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Auslogics Boostspeed Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Auslogics Boostspeed Pro") },
        RegValue { name: "Version",     value: String::from("v3.2.23") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Auslogics Boostspeed Pro") },
        RegValue { name: "Publisher",       value: String::from("Auslogics") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Auslogics Boostspeed Pro\\uninstall.exe\"") },
    ]
}
