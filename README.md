# format-indonesia

Zero-dependency Rust library + CLI for Indonesian format validation:
NPWP, NIK structure, mobile numbers, and rupiah **terbilang**
(number-to-words).

> **Structure only.** This checks the *shape* of a number, never whether
> an identity exists. Do not use it to store or process real personal data.

## Install (one command)

```sh
cargo install --git https://github.com/ezargg64-lgtm/format-indonesia
```

## CLI

```console
$ formatid terbilang 150000
Seratus lima puluh ribu rupiah

$ formatid mobile 0812-3456-7890
OK   +6281234567890

$ formatid nik 3201015708450002
OK   NIK structure (province 32, born 17-08-45, female)

$ formatid npwp 12.345.678.9-012.3456
OK   NPWP structure
```

Exit code `0` = valid, `1` = invalid, `2` = usage error.

## Library

```rust
use format_indonesia::*;

assert!(valid_npwp16("1234567890123456"));        // NPWP format baru
assert!(valid_npwp15("12.345.678.9-012.345"));    // NPWP format lama
assert!(valid_nik("3201011708450001"));           // struktur NIK
assert_eq!(normalize_mobile_id("0812-3456-7890").as_deref(),
           Some("+6281234567890"));
assert_eq!(terbilang_rupiah(150_000), "Seratus lima puluh ribu rupiah");
```

## What is checked

- **NPWP 16 digit** (format baru, sejak 2024 NPWP orang pribadi = NIK)
  and legacy 15-digit, with `.`/`-` separators tolerated.
- **NIK structure**: 16 digits `PP RR SS DDMMYY XXXX` — known Kemendagri
  province codes, non-zero regency/district/serial, plausible birth date,
  female day+40 encoding decoded.
- **Mobile**: `08…` / `628…` / `+628…`, normalized to `+62…`;
  landlines rejected.
- **Terbilang**: integers to Indonesian words up to kuadriliun,
  `seratus`/`seribu`/`sebelas` handled, invoice-style `… rupiah`.

## License

MIT
