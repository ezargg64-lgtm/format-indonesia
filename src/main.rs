use format_indonesia::*;
use std::process::ExitCode;

const USAGE: &str = "\
formatid — Indonesian format validators (structure only, no personal data)

USAGE:
    formatid npwp <number>       validate NPWP 16-digit (or legacy 15)
    formatid nik <number>        validate NIK structure
    formatid mobile <number>     validate + normalize Indonesian mobile
    formatid terbilang <amount>  rupiah amount to Indonesian words
    formatid --help | --version";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (cmd, value) = match args.as_slice() {
        [c] if c == "--help" || c == "-h" => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        [c] if c == "--version" || c == "-V" => {
            println!("formatid {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        [c, v] => (c.as_str(), v.as_str()),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    let ok = match cmd {
        "npwp" => {
            let valid = valid_npwp16(value) || valid_npwp15(value);
            println!("{} NPWP structure", if valid { "OK  " } else { "FAIL" });
            valid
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
                println!("FAIL not an Indonesian mobile number");
                false
            }
        },
        "terbilang" => match value.replace(['.', '_'], "").parse::<i64>() {
            Ok(n) => {
                println!("{}", terbilang_rupiah(n));
                true
            }
            Err(_) => {
                eprintln!("error: amount must be an integer");
                return ExitCode::from(2);
            }
        },
        other => {
            eprintln!("error: unknown command '{other}'\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
