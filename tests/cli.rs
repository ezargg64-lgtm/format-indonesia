//! Adversarial CLI tests from the 2026-12-12 audit findings.
use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_formatid"))
        .args(args)
        .output()
        .expect("run formatid")
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn terbilang_extremes_do_not_crash() {
    let out = run(&["terbilang", "1000000000000000000"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(stdout(&out).contains("Satu kuintiliun"), "{}", stdout(&out));

    let out = run(&["terbilang", "-9223372036854775808"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(stdout(&out).starts_with("Minus sembilan kuintiliun"));
}

#[test]
fn terbilang_grouping_is_validated() {
    for bad in ["1.5", "12.34", "_1000", "1__000", "-.5"] {
        let out = run(&["terbilang", bad]);
        assert_eq!(out.status.code(), Some(2), "{bad} must be a usage error");
    }
    for (input, expect) in [
        ("1.000.000", "Satu juta rupiah"),
        ("1_000_000", "Satu juta rupiah"),
        ("150000", "Seratus lima puluh ribu rupiah"),
        ("-2.500", "Minus dua ribu lima ratus rupiah"),
    ] {
        let out = run(&["terbilang", input]);
        assert_eq!(out.status.code(), Some(0), "{input}");
        assert_eq!(stdout(&out).trim(), expect);
    }
}

#[test]
fn nik_province_20_rejected() {
    let out = run(&["nik", "2001011708450001"]);
    assert_eq!(out.status.code(), Some(1));
    let out = run(&["nik", "2101011708450001"]);
    assert_eq!(out.status.code(), Some(0));
}

#[test]
fn npwp_output_distinguishes_15_and_16() {
    let out = run(&["npwp", "12.345.678.9-012.345"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(stdout(&out).contains("15-digit"), "{}", stdout(&out));

    let out = run(&["npwp", "1234567890123456"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(stdout(&out).contains("16-digit"), "{}", stdout(&out));

    // Zero KPP / branch on legacy NPWP.
    assert_eq!(
        run(&["npwp", "12.345.678.9-000.345"]).status.code(),
        Some(1)
    );
    assert_eq!(
        run(&["npwp", "12.345.678.9-012.000"]).status.code(),
        Some(1)
    );
}

#[test]
fn mobile_trunk_zero_reason_and_parentheses() {
    let out = run(&["mobile", "+62 0812-3456-7890"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stdout(&out).contains("trunk 0"), "{}", stdout(&out));
    assert_eq!(run(&["mobile", "(0812) 3456-7890"]).status.code(), Some(1));
}

#[test]
fn help_with_extra_args_is_usage_error() {
    assert_eq!(run(&["--help"]).status.code(), Some(0));
    assert_eq!(run(&["--help", "extra"]).status.code(), Some(2));
    assert_eq!(run(&["--version", "extra"]).status.code(), Some(2));
    assert_eq!(
        run(&["nik", "3201011708450001", "extra"]).status.code(),
        Some(2)
    );
}

#[test]
fn control_characters_sanitized_in_echo() {
    let out = run(&["\u{1b}[31mred\u{7}"]);
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!stderr.contains('\u{1b}'), "ESC leaked: {stderr:?}");
    assert!(!stderr.contains('\u{7}'), "BEL leaked: {stderr:?}");
}

#[cfg(unix)]
#[test]
fn non_utf8_arg_is_usage_error_not_panic() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    let out = Command::new(env!("CARGO_BIN_EXE_formatid"))
        .arg(OsString::from_vec(vec![0xff, 0xfe]))
        .output()
        .expect("run formatid");
    assert_eq!(out.status.code(), Some(2));
}
