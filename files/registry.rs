//! Windows registry read helpers for Autodesk Bim Collaborate Pro.

pub const APP_KEY: &str = "Software\\Autodesk\\Autodesk Bim Collaborate Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Autodesk Bim Collaborate Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Autodesk Bim Collaborate Pro") },
        RegValue { name: "Version",     value: String::from("v2.0.17") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Autodesk Bim Collaborate Pro") },
        RegValue { name: "Publisher",       value: String::from("Autodesk") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Autodesk Bim Collaborate Pro\\uninstall.exe\"") },
    ]
}
