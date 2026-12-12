use format_indonesia::*;
use std::process::ExitCode;

const USAGE: &str = "\
formatid — Indonesian format validators (structure only, no personal data)

USAGE:
    formatid npwp <number>       validate NPWP 16-digit (or legacy 15)
    formatid nik <number>        validate NIK structure
    formatid mobile <number>     validate + normalize Indonesian mobile
    formatid terbilang <amount>  rupiah amount to Indonesian words
                                 (grouping: 1.000.000 or 1_000_000)
    formatid --help | --version";

/// Echo user input safely: control characters (incl. ANSI escapes)
/// become '?', and the echo is length-capped.
fn sanitize(s: &str) -> String {
    s.chars()
        .take(64)
        .map(|c| if c.is_control() { '?' } else { c })
        .collect()
}

fn main() -> ExitCode {
    // args_os + explicit UTF-8 check: non-UTF8 input is a usage error
    // (exit 2), never a panic like std::env::args would cause.
    let mut args: Vec<String> = Vec::new();
    for arg in std::env::args_os().skip(1) {
        match arg.to_str() {
            Some(s) => args.push(s.to_string()),
            None => {
                eprintln!("error: arguments must be valid UTF-8\n\n{USAGE}");
                return ExitCode::from(2);
            }
        }
    }
    let (cmd, value) = match args.as_slice() {
        [c] if c == "--help" || c == "-h" => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        [c] if c == "--version" || c == "-V" => {
            println!("formatid {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        [c, ..] if c == "--help" || c == "-h" || c == "--version" || c == "-V" => {
            eprintln!(
                "error: '{}' takes no extra arguments\n\n{USAGE}",
                sanitize(c)
            );
            return ExitCode::from(2);
        }
        [c, v] => (c.as_str(), v.as_str()),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    let ok = match cmd {
        "npwp" => {
            if valid_npwp16(value) {
                // Info only: NIK-shaped or not says nothing about
                // validity (badan NPWP is not a NIK).
                let nik_note = if valid_nik(value) {
                    "; also valid NIK structure"
                } else {
                    ""
                };
                println!("OK   NPWP 16-digit structure{nik_note}");
                true
            } else if valid_npwp15(value) {
                println!("OK   NPWP 15-digit (legacy) structure");
                true
            } else {
                println!("FAIL NPWP structure");
                false
            }
        }
        "nik" => match parse_nik(value) {
            Some(info) => {
                println!(
                    "OK   NIK structure (province {}, born {:02}-{:02}-{:02}{})",
                    info.province_code,
                    info.birth_day,
                    info.birth_month,
                    info.birth_year_2digit,
                    if info.female { ", female" } else { "" }
                );
                true
            }
            None => {
                println!("FAIL NIK structure");
                false
            }
        },
        "mobile" => match normalize_mobile_id(value) {
            Some(normalized) => {
                println!("OK   {normalized}");
                true
            }
            None => {
                let reason = mobile_id_error(value).unwrap_or("not an Indonesian mobile number");
                println!("FAIL {reason}");
                false
            }
        },
        "terbilang" => match parse_amount_id(value) {
            Some(n) => {
                println!("{}", terbilang_rupiah(n));
                true
            }
            None => {
                eprintln!(
                    "error: amount must be an integer, optionally grouped \
                     as 1.000.000 or 1_000_000"
                );
                return ExitCode::from(2);
            }
        },
        other => {
            eprintln!("error: unknown command '{}'\n\n{USAGE}", sanitize(other));
            return ExitCode::from(2);
        }
    };
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
