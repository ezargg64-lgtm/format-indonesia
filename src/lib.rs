//! Indonesian format validators — structure/format only.
//!
//! This crate checks the *shape* of NPWP, NIK, and mobile numbers and
//! converts rupiah amounts to Indonesian words (terbilang). It never
//! verifies that an identity exists, and it must not be used to store or
//! process real personal data. Zero dependencies.

/// Hard cap on input length, checked before any scanning. The longest
/// legitimate formatted input (NPWP/mobile with separators) is well
/// under this; anything longer is rejected outright.
const MAX_INPUT_LEN: usize = 64;

/// Extract digits from `s`, tolerating single internal separators from
/// `seps`. Rejects: over-long input, leading/trailing separators,
/// consecutive separators, and any character that is neither an ASCII
/// digit nor an allowed separator. Surrounding whitespace is trimmed.
fn extract_digits(s: &str, seps: &[char]) -> Option<String> {
    let s = s.trim();
    if s.is_empty() || s.len() > MAX_INPUT_LEN {
        return None;
    }
    let mut digits = String::with_capacity(s.len());
    let mut prev_sep = true; // start-of-input counts as separator: no leading sep
    for c in s.chars() {
        if c.is_ascii_digit() {
            digits.push(c);
            prev_sep = false;
        } else if seps.contains(&c) {
            if prev_sep {
                return None; // leading or consecutive separator
            }
            prev_sep = true;
        } else {
            return None;
        }
    }
    if prev_sep {
        return None; // trailing separator
    }
    Some(digits)
}

fn all_same_digit(d: &str) -> bool {
    let first = d.as_bytes()[0];
    d.bytes().all(|b| b == first)
}

/// NPWP format baru: 16 digit (sejak 2024, NPWP orang pribadi = NIK).
///
/// Scope, precisely: this checks length (16 digits after removing
/// `.`/`-`/space separators) and rejects all-same-digit numbers. It
/// deliberately does **not** apply NIK structure rules: a 16-digit NPWP
/// may belong to a badan (company), whose number is not a NIK, and this
/// crate cannot reliably distinguish orang pribadi from badan, so
/// rejecting non-NIK-shaped numbers would reject legitimate badan NPWP.
/// Use [`valid_nik`] separately if you only want NIK-shaped input.
pub fn valid_npwp16(s: &str) -> bool {
    match extract_digits(s, &['.', '-', ' ']) {
        Some(d) => d.len() == 16 && !all_same_digit(&d),
        None => false,
    }
}

/// NPWP format lama: 15 digit, usually written `XX.XXX.XXX.X-XXX.XXX`.
/// Layout: 2-digit taxpayer type, 6-digit serial, 1 check digit,
/// 3-digit KPP (tax office) code, 3-digit branch code. KPP `000` and
/// branch `000` are not assigned and are rejected.
pub fn valid_npwp15(s: &str) -> bool {
    match extract_digits(s, &['.', '-', ' ']) {
        Some(d) => {
            d.len() == 15 && !all_same_digit(&d) && &d[9..12] != "000" && &d[12..15] != "000"
        }
        None => false,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NikInfo {
    pub province_code: String,
    pub regency_code: String,
    pub district_code: String,
    pub birth_day: u32,
    pub birth_month: u32,
    pub birth_year_2digit: u32,
    /// Female birth dates encode day + 40 in the NIK.
    pub female: bool,
    pub serial: String,
}

/// Validate NIK *structure*: 16 digits = PP RR SS DDMMYY XXXX.
/// Province code must be an assigned Kemendagri code, regency and
/// district non-zero, birth date plausible (female day = day + 40),
/// serial non-zero. Does NOT verify the person exists.
/// Separators: single internal `-` or space only (no `.`).
pub fn parse_nik(s: &str) -> Option<NikInfo> {
    let d = extract_digits(s, &['-', ' '])?;
    if d.len() != 16 {
        return None;
    }
    let province: u32 = d[0..2].parse().ok()?;
    // Assigned Kemendagri province codes. Note 20 is NOT assigned
    // (19 = Kepulauan Bangka Belitung, 21 = Kepulauan Riau).
    let province_ok = matches!(
        province,
        11..=19 | 21 | 31..=36 | 51..=53 | 61..=65 | 71..=76 | 81..=82 | 91..=96
    );
    if !province_ok {
        return None;
    }
    let regency = &d[2..4];
    let district = &d[4..6];
    if regency == "00" || district == "00" {
        return None;
    }
    let raw_day: u32 = d[6..8].parse().ok()?;
    let month: u32 = d[8..10].parse().ok()?;
    let year: u32 = d[10..12].parse().ok()?;
    let (day, female) = if raw_day > 40 {
        (raw_day - 40, true)
    } else {
        (raw_day, false)
    };
    if !(1..=31).contains(&day) || !(1..=12).contains(&month) {
        return None;
    }
    let max_day = match month {
        4 | 6 | 9 | 11 => 30,
        2 => 29, // leap year unknown from 2-digit year; allow 29
        _ => 31,
    };
    if day > max_day {
        return None;
    }
    let serial = &d[12..16];
    if serial == "0000" {
        return None;
    }
    Some(NikInfo {
        province_code: d[0..2].to_string(),
        regency_code: regency.to_string(),
        district_code: district.to_string(),
        birth_day: day,
        birth_month: month,
        birth_year_2digit: year,
        female,
        serial: serial.to_string(),
    })
}

pub fn valid_nik(s: &str) -> bool {
    parse_nik(s).is_some()
}

/// Why a mobile number was rejected, when the cause is specific enough
/// to name. Returns `None` if the number is valid.
pub fn mobile_id_error(s: &str) -> Option<&'static str> {
    if normalize_mobile_id(s).is_some() {
        return None;
    }
    // Common mistake: trunk 0 kept after the country code, +62 0812…
    let compact: String = s
        .trim()
        .chars()
        .filter(|c| !matches!(c, ' ' | '-' | '.'))
        .collect();
    if compact.starts_with("+620") || compact.starts_with("620") {
        return Some("drop the trunk 0 after country code +62 (write +628…, not +6208…)");
    }
    Some("not an Indonesian mobile number")
}

/// Indonesian mobile number: `08…`, `628…`, or `+628…`, total national
/// length 10–13 digits starting `08`. Single internal ` `, `-`, or `.`
/// separators are tolerated; parentheses are not. Returns normalized
/// `+62…` form.
pub fn normalize_mobile_id(s: &str) -> Option<String> {
    let s = s.trim();
    if s.len() > MAX_INPUT_LEN {
        return None;
    }
    let (plus, body) = match s.strip_prefix('+') {
        Some(rest) => (true, rest),
        None => (false, s),
    };
    // A '+' anywhere else, parentheses, or stray separators fail here:
    // extract_digits only allows digits and single internal separators,
    // and body must start with a digit.
    let digits = extract_digits(body, &[' ', '-', '.'])?;
    let national = if plus {
        // With an explicit +, only the Indonesian country code is valid.
        format!("0{}", digits.strip_prefix("62")?)
    } else if let Some(rest) = digits.strip_prefix("62") {
        // Bare 62… only counts as country code if what follows looks
        // like a mobile subscriber number (starts with 8).
        if rest.starts_with('8') {
            format!("0{rest}")
        } else {
            digits.clone()
        }
    } else {
        digits
    };
    if national.len() < 10 || national.len() > 13 {
        return None;
    }
    if !national.starts_with("08") {
        return None;
    }
    // Third digit of Indonesian mobile prefixes is 1-9 (081x, 082x, ... 089x).
    if national.as_bytes()[2] == b'0' {
        return None;
    }
    Some(format!("+62{}", &national[1..]))
}

pub fn valid_mobile_id(s: &str) -> bool {
    normalize_mobile_id(s).is_some()
}

/// Parse an integer amount as written in Indonesia, with optional
/// thousand grouping: `150000`, `150.000`, `1_000_000`, `-2.500`.
/// If a separator (`.` or `_`, never mixed) is present, the first group
/// must be 1–3 digits and every following group exactly 3 digits — so
/// `1.5`, `12.34`, `_1000`, `1__000`, and `-.5` are rejected instead of
/// being silently read as 15, 1234, 1000, 1000, and -5.
pub fn parse_amount_id(s: &str) -> Option<i64> {
    let s = s.trim();
    if s.is_empty() || s.len() > MAX_INPUT_LEN {
        return None;
    }
    let (negative, body) = match s.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, s),
    };
    if body.is_empty()
        || !body
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == '_')
    {
        return None;
    }
    let sep = if body.contains('.') && body.contains('_') {
        return None; // mixed separators
    } else if body.contains('.') {
        Some('.')
    } else if body.contains('_') {
        Some('_')
    } else {
        None
    };
    let digits: String = match sep {
        None => body.to_string(),
        Some(sep) => {
            let mut groups = body.split(sep);
            let first = groups.next()?;
            if first.is_empty() || first.len() > 3 {
                return None;
            }
            let mut out = first.to_string();
            for group in groups {
                if group.len() != 3 {
                    return None;
                }
                out.push_str(group);
            }
            out
        }
    };
    // Parse via i128-free path: let i64 parsing catch overflow, applying
    // the sign first so i64::MIN itself round-trips.
    if negative {
        format!("-{digits}").parse().ok()
    } else {
        digits.parse().ok()
    }
}

const ONES: &[&str] = &[
    "", "satu", "dua", "tiga", "empat", "lima", "enam", "tujuh", "delapan", "sembilan",
];

fn under_1000(n: u64) -> String {
    debug_assert!(n < 1000, "under_1000 called with {n}");
    let mut parts = Vec::new();
    let hundreds = n / 100;
    let rest = n % 100;
    match hundreds {
        0 => {}
        1 => parts.push("seratus".to_string()),
        h => parts.push(format!("{} ratus", ONES[h as usize])),
    }
    match rest {
        0 => {}
        1..=9 => parts.push(ONES[rest as usize].to_string()),
        10 => parts.push("sepuluh".to_string()),
        11 => parts.push("sebelas".to_string()),
        12..=19 => parts.push(format!("{} belas", ONES[(rest - 10) as usize])),
        _ => {
            let tens = rest / 10;
            let ones = rest % 10;
            let mut s = format!("{} puluh", ONES[tens as usize]);
            if ones > 0 {
                s.push(' ');
                s.push_str(ONES[ones as usize]);
            }
            parts.push(s);
        }
    }
    parts.join(" ")
}

fn terbilang_u64(mut remaining: u64) -> String {
    // Largest scale kuintiliun (10^18): the biggest i64 magnitude is
    // ~9.22×10^18, so the top chunk is at most 9 and every lower chunk
    // is < 1000 by construction.
    let scales: &[(u64, &str)] = &[
        (1_000_000_000_000_000_000, "kuintiliun"),
        (1_000_000_000_000_000, "kuadriliun"),
        (1_000_000_000_000, "triliun"),
        (1_000_000_000, "miliar"),
        (1_000_000, "juta"),
        (1_000, "ribu"),
    ];
    let mut parts = Vec::new();
    for (scale, name) in scales {
        let chunk = remaining / scale;
        if chunk > 0 {
            if *scale == 1_000 && chunk == 1 {
                parts.push("seribu".to_string());
            } else {
                parts.push(format!("{} {}", under_1000(chunk), name));
            }
            remaining %= scale;
        }
    }
    if remaining > 0 {
        parts.push(under_1000(remaining));
    }
    parts.join(" ")
}

/// Convert an integer to Indonesian words (terbilang).
/// Covers the full `i64` range (up to kuintiliun, 10^18); negative
/// gets "minus". `i64::MIN` is handled via `unsigned_abs`, no overflow.
pub fn terbilang(n: i64) -> String {
    if n == 0 {
        return "nol".to_string();
    }
    let words = terbilang_u64(n.unsigned_abs());
    if n < 0 {
        format!("minus {words}")
    } else {
        words
    }
}

/// Terbilang with "rupiah" suffix, capitalized first letter — invoice style.
pub fn terbilang_rupiah(n: i64) -> String {
    let words = terbilang(n);
    let mut chars = words.chars();
    let capitalized = match chars.next() {
        Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
        None => words,
    };
    format!("{capitalized} rupiah")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn npwp16_structure() {
        assert!(valid_npwp16("1234567890123456"));
        assert!(valid_npwp16("12.345.678.9-012.3456"));
        assert!(!valid_npwp16("123456789012345")); // 15 digit
        assert!(!valid_npwp16("1111111111111111"));
        assert!(!valid_npwp16("12345678901234ab"));
    }

    #[test]
    fn npwp16_scope_does_not_reject_badan() {
        // Not NIK-shaped (province 99), but a 16-digit NPWP may be a
        // badan's; length/uniformity scope must not reject it.
        assert!(valid_npwp16("9901011708450001"));
        assert!(!valid_nik("9901011708450001"));
    }

    #[test]
    fn npwp15_structure() {
        assert!(valid_npwp15("12.345.678.9-012.345"));
        assert!(!valid_npwp15("1234567890123456"));
    }

    #[test]
    fn npwp15_rejects_zero_kpp_and_branch() {
        assert!(!valid_npwp15("12.345.678.9-000.345")); // KPP 000
        assert!(!valid_npwp15("12.345.678.9-012.000")); // branch 000
        assert!(!valid_npwp15("123456789000345")); // KPP 000, plain
        assert!(!valid_npwp15("123456789012000")); // branch 000, plain
        assert!(valid_npwp15("12.345.678.9-001.001"));
    }

    #[test]
    fn nik_structure_male_female() {
        // Synthetic examples only (province 32 = Jawa Barat).
        let male = parse_nik("3201011708450001").unwrap();
        assert_eq!(
            (male.birth_day, male.birth_month, male.female),
            (17, 8, false)
        );
        let female = parse_nik("3201015708450002").unwrap();
        assert_eq!((female.birth_day, female.female), (17, true));
    }

    #[test]
    fn nik_rejects_bad_structure() {
        assert!(!valid_nik("9901011708450001")); // province 99 unknown
        assert!(!valid_nik("3200011708450001")); // regency 00
        assert!(!valid_nik("3201013213450001")); // day 32 month 13
        assert!(!valid_nik("3201013002450001")); // Feb 30
        assert!(!valid_nik("3201011708450000")); // serial 0000
        assert!(!valid_nik("320101170845001")); // 15 digit
    }

    #[test]
    fn nik_province_20_is_not_assigned() {
        assert!(!valid_nik("2001011708450001")); // 20: unassigned
        assert!(valid_nik("1901011708450001")); // 19: Bangka Belitung
        assert!(valid_nik("2101011708450001")); // 21: Kepulauan Riau
        for bad in [
            "10", "22", "30", "37", "50", "54", "60", "66", "70", "77", "80", "83", "90", "97",
        ] {
            assert!(
                !valid_nik(&format!("{bad}01011708450001")),
                "province {bad} must be rejected"
            );
        }
        for good in [
            "11", "19", "21", "31", "36", "51", "53", "61", "65", "71", "76", "81", "82", "91",
            "96",
        ] {
            assert!(
                valid_nik(&format!("{good}01011708450001")),
                "province {good} must be accepted"
            );
        }
    }

    #[test]
    fn mobile_normalization() {
        assert_eq!(
            normalize_mobile_id("0812-3456-7890").as_deref(),
            Some("+6281234567890")
        );
        assert_eq!(
            normalize_mobile_id("+62 812 3456 7890").as_deref(),
            Some("+6281234567890")
        );
        assert_eq!(
            normalize_mobile_id("6281234567890").as_deref(),
            Some("+6281234567890")
        );
        assert!(!valid_mobile_id("0215551234")); // landline Jakarta
        assert!(!valid_mobile_id("08123")); // too short
        assert!(!valid_mobile_id("080123456789")); // 080x not a mobile prefix
    }

    #[test]
    fn mobile_trunk_zero_after_country_code_has_reason() {
        assert!(!valid_mobile_id("+62 0812-3456-7890"));
        assert!(!valid_mobile_id("62081234567890"));
        let err = mobile_id_error("+62 0812-3456-7890").unwrap();
        assert!(err.contains("trunk 0"), "unexpected reason: {err}");
        assert_eq!(mobile_id_error("081234567890"), None);
    }

    #[test]
    fn separators_must_be_sane() {
        // Leading/trailing/consecutive separators and wrong separator
        // kinds are rejected, not silently stripped.
        assert!(!valid_nik("--3201011708450001--"));
        assert!(!valid_nik("320101.170845.0001")); // dots in NIK
        assert!(!valid_nik("320101--1708450001"));
        assert!(valid_nik("320101-170845-0001"));
        assert!(!valid_npwp16("--1234567890123456--"));
        assert!(!valid_npwp15("12..345.678.9-012.345"));
        assert!(!valid_mobile_id("(0812) 3456-7890")); // parentheses
        assert!(!valid_mobile_id("0812--3456-7890"));
        assert!(!valid_mobile_id("-081234567890"));
        assert!(!valid_mobile_id("+081234567890")); // + without 62
        assert!(!valid_mobile_id("08+1234567890")); // stray +
    }

    #[test]
    fn whitespace_trimmed_and_length_capped() {
        assert!(valid_nik("  3201011708450001 \n"));
        assert!(valid_npwp16("\t1234567890123456 "));
        assert_eq!(
            normalize_mobile_id(" 0812-3456-7890 ").as_deref(),
            Some("+6281234567890")
        );
        assert_eq!(parse_amount_id(" 1.000 "), Some(1000));
        let huge = "1".repeat(10_000);
        assert!(!valid_nik(&huge));
        assert!(!valid_npwp16(&huge));
        assert!(!valid_mobile_id(&huge));
        assert_eq!(parse_amount_id(&huge), None);
        // Internal whitespace is not a free-form separator for amounts/NIK groups beyond single spaces.
        assert!(!valid_nik("320101  1708450001")); // double space
    }

    #[test]
    fn amount_grouping_validation() {
        assert_eq!(parse_amount_id("150000"), Some(150000));
        assert_eq!(parse_amount_id("1.000.000"), Some(1_000_000));
        assert_eq!(parse_amount_id("1_000_000"), Some(1_000_000));
        assert_eq!(parse_amount_id("12.345"), Some(12345));
        assert_eq!(parse_amount_id("-2.500"), Some(-2500));
        assert_eq!(parse_amount_id("-1500"), Some(-1500));
        assert_eq!(parse_amount_id("0"), Some(0));
        // Decimal-looking or malformed grouping must not be misread.
        for bad in [
            "1.5",
            "12.34",
            "_1000",
            "1__000",
            "-.5",
            "1.0000",
            "1234.567",
            "1.000_000",
            "1,000",
            "+1000",
            "-",
            "",
            "1 000",
            "1000.",
            ".1000",
            "99999999999999999999", // overflow
        ] {
            assert_eq!(parse_amount_id(bad), None, "{bad:?} must be rejected");
        }
        assert_eq!(parse_amount_id("-9223372036854775808"), Some(i64::MIN));
        assert_eq!(parse_amount_id("9223372036854775807"), Some(i64::MAX));
    }

    #[test]
    fn terbilang_cases() {
        assert_eq!(terbilang(0), "nol");
        assert_eq!(terbilang(11), "sebelas");
        assert_eq!(terbilang(100), "seratus");
        assert_eq!(terbilang(1000), "seribu");
        assert_eq!(terbilang(1500), "seribu lima ratus");
        assert_eq!(terbilang(25_000), "dua puluh lima ribu");
        assert_eq!(terbilang(1_000_000), "satu juta");
        assert_eq!(terbilang(2_500_000_000), "dua miliar lima ratus juta");
        assert_eq!(terbilang(-5), "minus lima");
        assert_eq!(terbilang_rupiah(150_000), "Seratus lima puluh ribu rupiah");
    }

    #[test]
    fn terbilang_kuintiliun_and_i64_extremes() {
        assert_eq!(terbilang(1_000_000_000_000_000_000), "satu kuintiliun");
        assert_eq!(
            terbilang(999_999_999_999_999_999),
            "sembilan ratus sembilan puluh sembilan kuadriliun \
             sembilan ratus sembilan puluh sembilan triliun \
             sembilan ratus sembilan puluh sembilan miliar \
             sembilan ratus sembilan puluh sembilan juta \
             sembilan ratus sembilan puluh sembilan ribu \
             sembilan ratus sembilan puluh sembilan"
        );
        assert_eq!(
            terbilang(i64::MAX),
            "sembilan kuintiliun dua ratus dua puluh tiga kuadriliun \
             tiga ratus tujuh puluh dua triliun tiga puluh enam miliar \
             delapan ratus lima puluh empat juta tujuh ratus tujuh puluh \
             lima ribu delapan ratus tujuh"
        );
        // i64::MIN: previously stack overflow via -n recursion.
        assert_eq!(
            terbilang(i64::MIN),
            "minus sembilan kuintiliun dua ratus dua puluh tiga kuadriliun \
             tiga ratus tujuh puluh dua triliun tiga puluh enam miliar \
             delapan ratus lima puluh empat juta tujuh ratus tujuh puluh \
             lima ribu delapan ratus delapan"
        );
        assert!(terbilang_rupiah(i64::MIN).starts_with("Minus sembilan kuintiliun"));
    }
}
