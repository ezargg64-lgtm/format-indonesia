<div align="center">

<img src="assets/logo.svg" width="96" height="96" alt="formatid logo">

# formatid

**Validator format Indonesia yang kecil dan jujur: NPWP, struktur NIK,
nomor HP, dan terbilang rupiah — satu binary, nol dependensi.**

[![CI](https://github.com/ezargg64-lgtm/format-indonesia/actions/workflows/ci.yml/badge.svg)](https://github.com/ezargg64-lgtm/format-indonesia/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-24B3A7.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-zero--dependency-0E4440.svg)](Cargo.toml)
[![Version](https://img.shields.io/badge/version-0.1.1-F2AA31.svg)](Cargo.toml)

</div>

<img src="assets/demo.svg" width="100%" alt="Demo terminal formatid: terbilang, mobile, nik, npwp">

> **Struktur saja.** `formatid` memeriksa *bentuk* nomor, bukan apakah
> identitasnya benar-benar ada. Jangan pakai untuk menyimpan atau mengolah
> data pribadi asli.

## Kenapa formatid?

Validasi format Indonesia itu masalah kecil yang berulang: form NPWP,
normalisasi nomor HP ke `+62`, terbilang untuk invoice. Library besar
sering membawa dependensi dan asumsi yang tidak kamu butuhkan.
`formatid` menyelesaikan tepat masalah itu — library Rust + CLI,
tanpa dependensi eksternal, binary release ±300 KB.

## Fitur

- **NPWP** 16 digit (format baru) dan 15 digit (legacy)
- **Struktur NIK** `PP RR SS DDMMYY XXXX` dengan kode provinsi Kemendagri
  dan encoding tanggal lahir perempuan (+40)
- **Nomor HP** Indonesia dinormalisasi ke `+62…`; telepon rumah ditolak
- **Terbilang rupiah** untuk seluruh rentang `i64`, sampai kuintiliun,
  dengan `seratus` / `seribu` / `sebelas` yang benar
- **Ketat soal input ambigu**: `terbilang 1.5` ditolak, bukan diam-diam
  dibaca "lima belas" — nominal salah baca adalah bug terburuk di invoice
- Exit code jelas untuk scripting: `0` valid, `1` tidak valid, `2` error pemakaian

## Instalasi

### Cargo (satu perintah)

```sh
cargo install --git https://github.com/ezargg64-lgtm/format-indonesia
```

### npx (wrapper Node)

Wrapper di [`npm/`](npm/) mengunduh binary native dari GitHub Releases,
memverifikasi checksum SHA-256-nya, lalu menjalankannya. Paketnya
**belum terpublish ke registry npm**, jadi untuk sekarang jalankan dari
clone repo:

```sh
git clone https://github.com/ezargg64-lgtm/format-indonesia
node format-indonesia/npm/bin/formatid.js terbilang 150000
```

Binary release tersedia di [GitHub Releases](https://github.com/ezargg64-lgtm/format-indonesia/releases) dan diterbitkan workflow
[`.github/workflows/release.yml`](.github/workflows/release.yml) setiap
tag `v*` (Linux x86_64, macOS x86_64/arm64, Windows x86_64) lengkap
dengan `SHA256SUMS`. Setelah paket npm terpublish, perintahnya menjadi
`npx formatid …`.

### Dari source

```sh
git clone https://github.com/ezargg64-lgtm/format-indonesia
cd format-indonesia
cargo build --release   # binary di target/release/formatid
```

## Cara pakai

```console
$ formatid terbilang 150000
Seratus lima puluh ribu rupiah

$ formatid terbilang 1.000.000
Satu juta rupiah

$ formatid mobile 0812-3456-7890
OK   +6281234567890

$ formatid nik 3201015708450002
OK   NIK structure (province 32, born 17-08-45, female)

$ formatid npwp 12.345.678.9-012.3456
OK   NPWP 16-digit structure
```

Input tidak valid keluar dengan exit code `1`:

```console
$ formatid nik 2001011708450001
FAIL NIK structure
```

(kode provinsi `20` memang tidak pernah dialokasikan Kemendagri.)

### Sebagai library

```rust
use format_indonesia::*;

assert!(valid_npwp16("1234567890123456"));        // NPWP format baru
assert!(valid_npwp15("12.345.678.9-012.345"));    // NPWP format lama
assert!(valid_nik("3201011708450001"));           // struktur NIK
assert_eq!(normalize_mobile_id("0812-3456-7890").as_deref(),
           Some("+6281234567890"));
assert_eq!(terbilang_rupiah(150_000), "Seratus lima puluh ribu rupiah");
```

## Apa yang diperiksa — dan yang tidak

- **NPWP 16 digit** (sejak 2024 NPWP orang pribadi = NIK): yang dicek
  panjang dan bukan semua digit sama. Aturan struktur NIK *tidak*
  dipaksakan, karena NPWP 16 digit bisa milik badan (perusahaan) yang
  nomornya bukan NIK, dan keduanya tidak bisa dibedakan andal dari digit
  saja. NPWP legacy 15 digit juga menolak KPP `000` dan cabang `000`.
  Separator `.`/`-` ditoleransi di posisi wajar (tidak di awal, akhir,
  atau ganda).
- **NIK**: 16 digit, kode provinsi Kemendagri yang dikenal, kabupaten/
  kecamatan/serial bukan `00`, tanggal lahir masuk akal. Tahun 2 digit
  berarti 29 Februari diterima tanpa tahu abadnya — keterbatasan yang
  didokumentasikan, bukan bug tersembunyi.
- **Nomor HP**: awalan `08…` / `628…` / `+628…`, dinormalisasi ke
  `+62…`. Prefiks operator yang belum teralokasi tetap diterima —
  konsisten dengan klaim "struktur saja".
- **Terbilang**: seluruh rentang `i64` termasuk `i64::MIN`. CLI menerima
  digit polos atau grouping ribuan ketat (`1.000.000`, `1_000_000`);
  input mirip desimal seperti `1.5` atau `12.34` ditolak.

## Keamanan & privasi

- Nol dependensi: permukaan supply-chain sekecil mungkin, tanpa `unsafe`,
  tanpa regex.
- Tidak ada jaringan, tidak ada telemetri, tidak menyimpan apa pun.
- Ini validator struktur, bukan verifikator identitas. Hasil "OK" berarti
  bentuknya masuk akal — bukan bukti nomor itu milik seseorang.

## Pengembangan

```sh
cargo test                              # unit + CLI integration tests
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Kontribusi

Issue dan pull request diterima. Untuk perubahan perilaku validator,
sertakan contoh input nyata dan sumber aturannya (mis. kode provinsi
Kemendagri) — klaim format tanpa sumber tidak akan digabung. Jalankan
tiga perintah pengembangan di atas sebelum membuka PR.

## Lisensi

[MIT](LICENSE)
