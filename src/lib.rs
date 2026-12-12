//! Indonesian format validators — structure/format only.
//!
//! This crate checks the *shape* of NPWP, NIK, and mobile numbers and
//! converts rupiah amounts to Indonesian words (terbilang). It never
//! verifies that an identity exists, and it must not be used to store or
//! process real personal data. Zero dependencies.

fn digits_only(s: &str) -> Option<String> {
    let cleaned: String = s
        .chars()
        .filter(|c| !matches!(c, '.' | '-' | ' '))
        .collect();
    if !cleaned.is_empty() && cleaned.chars().all(|c| c.is_ascii_digit()) {
        Some(cleaned)
    } else {
        None
    }
}

/// NPWP format baru: 16 digit (sejak 2024, NPWP orang pribadi = NIK).
/// Accepts separators `.` `-` and spaces. Rejects all-same-digit numbers.
pub fn valid_npwp16(s: &str) -> bool {
    match digits_only(s) {
        Some(d) => d.len() == 16 && !d.chars().all(|c| c == d.chars().next().unwrap()),
        None => false,
    }
}

/// NPWP format lama: 15 digit, usually written `XX.XXX.XXX.X-XXX.XXX`.
pub fn valid_npwp15(s: &str) -> bool {
    match digits_only(s) {
        Some(d) => d.len() == 15 && !d.chars().all(|c| c == d.chars().next().unwrap()),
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
/// Province code must be in the known Kemendagri range set, regency and
/// district non-zero, birth date plausible (female day = day + 40),
/// serial non-zero. Does NOT verify the person exists.
pub fn parse_nik(s: &str) -> Option<NikInfo> {
    let d = digits_only(s)?;
    if d.len() != 16 {
        return None;
    }
    let province: u32 = d[0..2].parse().ok()?;
    // Kemendagri province codes: 11-21, 31-36, 51-53, 61-65, 71-76, 81-82, 91-96.
    let province_ok = matches!(province,
        11..=21 | 31..=36 | 51..=53 | 61..=65 | 71..=76 | 81..=82 | 91..=96);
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

/// Indonesian mobile number: `08…`, `628…`, or `+628…`, total national
/// length 10–13 digits starting `08`. Returns normalized `+62…` form.
pub fn normalize_mobile_id(s: &str) -> Option<String> {
    let cleaned: String = s
        .chars()
        .filter(|c| !matches!(c, ' ' | '-' | '.' | '(' | ')'))
        .collect();
    let national = if let Some(rest) = cleaned.strip_prefix("+62") {
        format!("0{rest}")
    } else if let Some(rest) = cleaned.strip_prefix("62") {
        format!("0{rest}")
    } else {
        cleaned
    };
    if national.len() < 10 || national.len() > 13 {
        return None;
    }
    if !national.starts_with("08") || !national.chars().all(|c| c.is_ascii_digit()) {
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

const ONES: &[&str] = &[
    "", "satu", "dua", "tiga", "empat", "lima", "enam", "tujuh", "delapan", "sembilan",
];

fn under_1000(n: u64) -> String {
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

/// Convert an integer to Indonesian words (terbilang).
/// Supports up to kuadriliun (10^15 range); negative gets "minus".
pub fn terbilang(n: i64) -> String {
    if n == 0 {
        return "nol".to_string();
    }
    if n < 0 {
        return format!("minus {}", terbilang(-n));
    }
    let scales: &[(u64, &str)] = &[
        (1_000_000_000_000_000, "kuadriliun"),
        (1_000_000_000_000, "triliun"),
        (1_000_000_000, "miliar"),
        (1_000_000, "juta"),
        (1_000, "ribu"),
    ];
    let mut remaining = n as u64;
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
    fn npwp15_structure() {
        assert!(valid_npwp15("12.345.678.9-012.345"));
        assert!(!valid_npwp15("1234567890123456"));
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
}
