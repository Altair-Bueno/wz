use std::{
    io::Write,
    process::{Command, Stdio},
};

#[test]
fn uses_explicit_utf16_byte_order_for_stdin() {
    for (encoding, little_endian) in [("utf16le", true), ("utf16be", false)] {
        let input: Vec<_> = "山🙂\rwater plants"
            .encode_utf16()
            .flat_map(|unit| {
                if little_endian {
                    unit.to_le_bytes()
                } else {
                    unit.to_be_bytes()
                }
            })
            .collect();
        let mut child = Command::new(env!("CARGO_BIN_EXE_wz"))
            .args([
                "--encoding",
                encoding,
                "-n",
                "cr",
                "-lcwbL",
                "--output",
                "json",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(&input).unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(
            result["total"],
            serde_json::json!({"lines": 1, "words": 3, "characters": 15, "bytes": 32, "max": 12})
        );
    }
}
