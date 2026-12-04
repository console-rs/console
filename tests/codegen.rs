#![cfg(not(target_family = "wasm"))]

use std::fs;
use std::process::Command;

use windows_bindgen::Bindgen;

#[test]
#[cfg_attr(
    target_arch = "x86",
    ignore = "spawning rustfmt from 32-bit processes fails on Ubuntu 26.04 runners"
)]
fn gen_bindings() {
    let output = "src/windows_term/bindings.rs";
    let existing = fs::read_to_string(output).unwrap();

    Bindgen::new()
        .filter("ENABLE_PROCESSED_INPUT")
        .filter("ENABLE_VIRTUAL_TERMINAL_PROCESSING")
        .filter("FileNameInfo")
        .filter("FillConsoleOutputAttribute")
        .filter("FillConsoleOutputCharacterA")
        .filter("FOREGROUND_BLUE")
        .filter("FOREGROUND_GREEN")
        .filter("FOREGROUND_INTENSITY")
        .filter("FOREGROUND_RED")
        .filter("GetConsoleCursorInfo")
        .filter("GetConsoleMode")
        .filter("GetConsoleScreenBufferInfo")
        .filter("GetFileInformationByHandleEx")
        .filter("GetNumberOfConsoleInputEvents")
        .filter("GetStdHandle")
        .filter("INVALID_HANDLE_VALUE")
        .filter("KEY_EVENT")
        .filter("MAX_PATH")
        .filter("ReadConsoleInputW")
        .filter("SetConsoleCursorInfo")
        .filter("SetConsoleCursorPosition")
        .filter("SetConsoleMode")
        .filter("SetConsoleTextAttribute")
        .filter("SetConsoleTitleW")
        .filter("STD_ERROR_HANDLE")
        .filter("STD_INPUT_HANDLE")
        .filter("STD_OUTPUT_HANDLE")
        .filter("VK_BACK")
        .filter("VK_DELETE")
        .filter("VK_DOWN")
        .filter("VK_END")
        .filter("VK_ESCAPE")
        .filter("VK_HOME")
        .filter("VK_LEFT")
        .filter("VK_MENU")
        .filter("VK_RETURN")
        .filter("VK_RIGHT")
        .filter("VK_SHIFT")
        .filter("VK_TAB")
        .filter("VK_UP")
        .output(output)
        .sys()
        .dead_code()
        .write();

    let out = Command::new("rustfmt")
        .arg("--edition=2021")
        .arg(output)
        .output()
        .unwrap();
    assert!(out.status.success());

    // Check the output is the same as before.
    // Depending on the git configuration the file may have been checked out with `\r\n` newlines or
    // with `\n`. Compare line-by-line to ignore this difference.
    let mut new = fs::read_to_string(output).unwrap();
    if existing.contains("\r\n") && !new.contains("\r\n") {
        new = new.replace("\n", "\r\n");
    } else if !existing.contains("\r\n") && new.contains("\r\n") {
        new = new.replace("\r\n", "\n");
    }

    similar_asserts::assert_eq!(existing, new);
}
