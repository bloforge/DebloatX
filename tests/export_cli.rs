//! Runs the real binary to write a patch file. Export never touches the registry,
//! so this runs on any system.

use debloatx::export::reg;
use std::process::Command;

#[test]
fn export_writes_a_readable_reg_file() {
    let out = std::env::temp_dir().join(format!("debloatx-export-{}.reg", std::process::id()));
    let status = Command::new(env!("CARGO_BIN_EXE_debloatx"))
        .args(["export", "--preset", "safe", "--out"])
        .arg(&out)
        .status()
        .expect("failed to run debloatx");
    assert!(status.success());

    let text = reg::read(&out).unwrap();
    assert!(text.starts_with("Windows Registry Editor Version 5.00"));
    assert!(text.contains("\"Hidden\"=dword:00000001"));
    let _ = std::fs::remove_file(&out);
}
