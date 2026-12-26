//! Windows registry read helpers for Tresorit Desktop Business.

pub const APP_KEY: &str = "Software\\Tresorit\\Tresorit Desktop Business";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tresorit Desktop Business";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tresorit Desktop Business") },
        RegValue { name: "Version",     value: String::from("v2.3.29") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tresorit Desktop Business") },
        RegValue { name: "Publisher",       value: String::from("Tresorit") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tresorit Desktop Business\\uninstall.exe\"") },
    ]
}
