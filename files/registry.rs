//! Windows registry read helpers for Magix Vegas Dvd Architect.

pub const APP_KEY: &str = "Software\\Magix\\Magix Vegas Dvd Architect";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Magix Vegas Dvd Architect";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Magix Vegas Dvd Architect") },
        RegValue { name: "Version",     value: String::from("v3.3.4") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Magix Vegas Dvd Architect") },
        RegValue { name: "Publisher",       value: String::from("Magix") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Magix Vegas Dvd Architect\\uninstall.exe\"") },
    ]
}
