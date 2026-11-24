//! The Open Architect desktop executable. See the library for details.

// Release builds are GUI applications without a console window on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    open_architect_desktop::run();
}
