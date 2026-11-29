//! Structured-identifier validators, ported from OpenMed v3.0.0
//! `openmed/core/anonymizer/providers/clinical_ids.py` (`maziyarpanahi/openmed@ea920f36`,
//! Apache-2.0): checksum and structure rules for US SSN, US phone, Luhn
//! numbers (cards), US NPI, IBAN (ISO 13616 mod-97 with per-country length),
//! SWIFT/BIC, UK NHS number (modulus 11), UK NINO, Canadian SIN (Luhn),
//! Australian Medicare (weighted mod 10) and Australian TFN (weighted mod 11).
//!
//! Validators decide whether a candidate string is a structurally valid
//! identifier; they never decide that a value belongs to a real person.

/// ISO 13616 IBAN lengths per country (OpenMed `_IBAN_LENGTHS`).
const IBAN_LENGTHS: &[(&str, usize)] = &[
    ("AD", 24),
    ("AE", 23),
    ("AL", 28),
    ("AT", 20),
    ("AZ", 28),
    ("BA", 20),
    ("BE", 16),
    ("BG", 22),
    ("BH", 22),
    ("BR", 29),
    ("BY", 28),
    ("CH", 21),
    ("CR", 22),
    ("CY", 28),
    ("CZ", 24),
    ("DE", 22),
    ("DK", 18),
    ("DO", 28),
    ("EE", 20),
    ("EG", 29),
    ("ES", 24),
    ("FI", 18),
    ("FO", 18),
    ("FR", 27),
    ("GB", 22),
    ("GE", 22),
    ("GI", 23),
    ("GL", 18),
    ("GR", 27),
    ("GT", 28),
    ("HR", 21),
    ("HU", 28),
    ("IE", 22),
    ("IL", 23),
    ("IS", 26),
    ("IT", 27),
    ("JO", 30),
    ("KW", 30),
    ("KZ", 20),
    ("LB", 28),
    ("LC", 32),
    ("LI", 21),
    ("LT", 20),
    ("LU", 20),
    ("LV", 21),
    ("MC", 27),
    ("MD", 24),
    ("ME", 22),
    ("MK", 19),
    ("MR", 27),
    ("MT", 31),
    ("MU", 30),
    ("NL", 18),
    ("NO", 15),
    ("PK", 24),
    ("PL", 28),
    ("PS", 29),
    ("PT", 25),
    ("QA", 29),
    ("RO", 24),
    ("RS", 22),
    ("SA", 24),
    ("SC", 31),
    ("SE", 24),
    ("SI", 19),
    ("SK", 24),
    ("SM", 27),
    ("TN", 24),
    ("TR", 26),
    ("UA", 29),
    ("VA", 22),
    ("VG", 24),
    ("XK", 20),
];

/// Country codes accepted in a BIC (OpenMed `_BIC_COUNTRY_CODES`).
const BIC_COUNTRY_CODES: &[&str] = &[
    "AD", "AE", "AG", "AI", "AL", "AM", "AO", "AQ", "AR", "AS", "AT", "AU", "AW", "AZ", "BA", "BB",
    "BD", "BE", "BF", "BG", "BH", "BI", "BJ", "BM", "BN", "BO", "BR", "BS", "BT", "BV", "BW", "BY",
    "BZ", "CA", "CC", "CD", "CF", "CG", "CH", "CI", "CK", "CL", "CM", "CN", "CO", "CR", "CU", "CV",
    "CW", "CX", "CY", "CZ", "DE", "DJ", "DK", "DM", "DO", "DZ", "EE", "EG", "ER", "ES", "ET", "FI",
    "FJ", "FM", "FO", "FR", "GA", "GB", "GD", "GE", "GF", "GH", "GI", "GL", "GM", "GN", "GP", "GQ",
    "GR", "GT", "GW", "GY", "HK", "HM", "HR", "HU", "ID", "IE", "IL", "IN", "IO", "IQ", "IR", "IS",
    "IT", "JM", "JO", "JP", "KE", "KG", "KH", "KI", "KM", "KN", "KP", "KR", "KW", "KZ", "LA", "LB",
    "LC", "LI", "LK", "LR", "LS", "LT", "LU", "LV", "LY", "MA", "MC", "MD", "ME", "MG", "MH", "MK",
    "ML", "MM", "MN", "MO", "MP", "MQ", "MR", "MS", "MT", "MU", "MV", "MW", "MX", "MY", "MZ", "NA",
    "NC", "NE", "NF", "NG", "NI", "NL", "NO", "NP", "NR", "NU", "NZ", "OM", "PA", "PE", "PF", "PG",
    "PH", "PK", "PL", "PM", "PN", "PR", "PS", "PT", "PW", "PY", "QA", "RE", "RO", "RS", "RU", "RW",
    "SA", "SB", "SC", "SD", "SE", "SG", "SH", "SI", "SK", "SL", "SM", "SN", "SO", "SR", "SS", "ST",
    "SV", "SX", "SY", "SZ", "TC", "TD", "TF", "TG", "TJ", "TK", "TM", "TN", "TO", "TR", "TT", "TV",
    "TW", "TZ", "UA", "UG", "UM", "US", "UY", "UZ", "VA", "VC", "VE", "VG", "VI", "VN", "VU", "WF",
    "WS", "XK", "YE", "YT", "ZA", "ZM", "ZW",
];

fn digits_only(text: &str) -> Vec<u32> {
    text.chars().filter_map(|c| c.to_digit(10)).collect()
}

fn luhn_check_digit(digits: &[u32]) -> u32 {
    let total: u32 = digits
        .iter()
        .rev()
        .enumerate()
        .map(|(i, &d)| {
            if i.is_multiple_of(2) {
                let doubled = d * 2;
                if doubled > 9 { doubled - 9 } else { doubled }
            } else {
                d
            }
        })
        .sum();
    (10 - total % 10) % 10
}

/// Removes whitespace (and hyphens when `hyphens`) and upper-cases ASCII.
fn compact(text: &str, hyphens: bool) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace() && !(hyphens && *c == '-'))
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

fn all_ascii(s: &str, pred: fn(&u8) -> bool) -> bool {
    s.bytes().all(|b| pred(&b))
}

/// US Social Security number: 9 digits; no 000/666/9xx area, 00 group or 0000 serial.
#[must_use]
pub fn validate_ssn(text: &str) -> bool {
    let d = digits_only(text);
    if d.len() != 9 {
        return false;
    }
    let area = &d[0..3];
    if area == [0, 0, 0] || area == [6, 6, 6] || area[0] == 9 {
        return false;
    }
    d[3..5] != [0, 0] && d[5..9] != [0, 0, 0, 0]
}

/// US phone: 10 digits (or 11 with a leading 1); area and exchange rules.
#[must_use]
pub fn validate_phone_us(text: &str) -> bool {
    let mut d = digits_only(text);
    if d.len() == 11 && d[0] == 1 {
        d.remove(0);
    }
    d.len() == 10 && d[0] > 1 && d[3] != 0
}

/// Luhn checksum over at least 13 digits (payment cards and similar).
#[must_use]
pub fn validate_luhn(text: &str) -> bool {
    let d = digits_only(text);
    d.len() >= 13 && luhn_check_digit(&d[..d.len() - 1]) == d[d.len() - 1]
}

/// US National Provider Identifier: Luhn over `80840` + the first 9 digits.
#[must_use]
pub fn validate_npi(text: &str) -> bool {
    let d = digits_only(text);
    if d.len() != 10 {
        return false;
    }
    let mut prefixed = vec![8, 0, 8, 4, 0];
    prefixed.extend_from_slice(&d[..9]);
    luhn_check_digit(&prefixed) == d[9]
}

fn mod97(value: &str) -> u32 {
    let mut remainder = 0u32;
    for c in value.chars() {
        let digits = if let Some(d) = c.to_digit(10) {
            d.to_string()
        } else {
            (c as u32 - 55).to_string()
        };
        for digit in digits.chars().filter_map(|x| x.to_digit(10)) {
            remainder = (remainder * 10 + digit) % 97;
        }
    }
    remainder
}

/// IBAN: structure, per-country length and ISO 13616 mod-97 = 1.
#[must_use]
pub fn validate_iban(text: &str) -> bool {
    let c = compact(text, true);
    let b = c.as_bytes();
    if !c.is_ascii()
        || !(15..=34).contains(&c.len())
        || !b[..2].iter().all(u8::is_ascii_uppercase)
        || !b[2..4].iter().all(u8::is_ascii_digit)
        || !b[4..]
            .iter()
            .all(|x| x.is_ascii_uppercase() || x.is_ascii_digit())
    {
        return false;
    }
    if IBAN_LENGTHS
        .iter()
        .find(|(cc, _)| *cc == &c[..2])
        .is_some_and(|(_, length)| c.len() != *length)
    {
        return false;
    }
    let rearranged = format!("{}{}", &c[4..], &c[..4]);
    mod97(&rearranged) == 1
}

/// SWIFT/BIC: 8 or 11 characters with a known country code.
#[must_use]
pub fn validate_bic(text: &str) -> bool {
    let c = compact(text, false);
    if !c.is_ascii() || (c.len() != 8 && c.len() != 11) {
        return false;
    }
    let ok = all_ascii(&c[..6], u8::is_ascii_uppercase)
        && all_ascii(&c[6..], |x| x.is_ascii_uppercase() || x.is_ascii_digit());
    ok && BIC_COUNTRY_CODES.contains(&&c[4..6])
}

/// UK NHS number: 10 digits with the modulus-11 check digit.
#[must_use]
pub fn validate_uk_nhs_number(text: &str) -> bool {
    let d = digits_only(text);
    if d.len() != 10 {
        return false;
    }
    let total: u32 = (2..=10).rev().zip(&d[..9]).map(|(w, v)| w * v).sum();
    let check = match 11 - total % 11 {
        11 => 0,
        10 => return false,
        c => c,
    };
    d[9] == check
}

/// UK National Insurance number: two letters, six digits, A-D; prefix rules.
#[must_use]
pub fn validate_uk_nino(text: &str) -> bool {
    let c = compact(text, true);
    let b = c.as_bytes();
    if !c.is_ascii()
        || c.len() != 9
        || !b[..2].iter().all(u8::is_ascii_uppercase)
        || !b[2..8].iter().all(u8::is_ascii_digit)
        || !matches!(b[8], b'A'..=b'D')
    {
        return false;
    }
    let prefix = &c[..2];
    !["BG", "GB", "KN", "NK", "NT", "TN", "ZZ"].contains(&prefix)
        && !"DFIQUV".contains(char::from(b[0]))
        && !"DFIQUVO".contains(char::from(b[1]))
}

/// `NNNNNNNNN` or `NNN?NNN?NNN` with one repeated separator (space or hyphen).
fn grouped_nine(text: &str) -> bool {
    let t = text.trim();
    let b = t.as_bytes();
    match b.len() {
        9 => b.iter().all(u8::is_ascii_digit),
        11 => {
            let sep = b[3];
            (sep == b' ' || sep == b'-')
                && b[7] == sep
                && b.iter()
                    .enumerate()
                    .all(|(i, x)| i == 3 || i == 7 || x.is_ascii_digit())
        }
        _ => false,
    }
}

/// Canadian Social Insurance number: 9 digits, Luhn, not starting with 0.
#[must_use]
pub fn validate_canadian_sin(text: &str) -> bool {
    if !grouped_nine(text) {
        return false;
    }
    let d = digits_only(text);
    d[0] != 0 && luhn_check_digit(&d[..8]) == d[8]
}

/// Australian Medicare card: leading 2-6, 10 digits (optionally 4-5-1),
/// optional IRN; weighted mod-10 check on the 9th digit.
#[must_use]
pub fn validate_australian_medicare(text: &str) -> bool {
    let t = text.trim();
    if !t.is_ascii() {
        return false;
    }
    let (card, rest) = if t.len() >= 12 && t.as_bytes()[4] == b' ' && t.as_bytes()[10] == b' ' {
        (&t[..12], &t[12..])
    } else if t.len() >= 10 {
        (&t[..10], &t[10..])
    } else {
        return false;
    };
    let card_ok = if card.len() == 12 {
        card.bytes().enumerate().all(|(i, x)| {
            if i == 4 || i == 10 {
                x == b' '
            } else {
                x.is_ascii_digit()
            }
        })
    } else {
        card.bytes().all(|x| x.is_ascii_digit())
    };
    if !card_ok || !matches!(card.as_bytes()[0], b'2'..=b'6') {
        return false;
    }
    // Optional IRN: `/` (with optional spaces), one space or hyphen, or nothing, then 1-9.
    let irn = rest.trim_start_matches(' ');
    let irn_ok = if rest.is_empty() {
        true
    } else {
        let tail = if let Some(r) = irn.strip_prefix('/') {
            r.trim_start_matches(' ')
        } else if rest.len() == 2 && (rest.starts_with(' ') || rest.starts_with('-')) {
            &rest[1..]
        } else {
            rest
        };
        tail.len() == 1 && matches!(tail.as_bytes()[0], b'1'..=b'9')
    };
    if !irn_ok {
        return false;
    }
    let d = digits_only(card);
    let total: u32 = [1, 3, 7, 9, 1, 3, 7, 9]
        .iter()
        .zip(&d[..8])
        .map(|(w, v)| w * v)
        .sum();
    total % 10 == d[8]
}

/// Australian Tax File number: 9 digits (optionally 3-3-3 spaced), weighted mod 11.
#[must_use]
pub fn validate_australian_tfn(text: &str) -> bool {
    let t = text.trim();
    let b = t.as_bytes();
    let shape = match b.len() {
        9 => b.iter().all(u8::is_ascii_digit),
        11 => {
            b[3] == b' '
                && b[7] == b' '
                && b.iter()
                    .enumerate()
                    .all(|(i, x)| i == 3 || i == 7 || x.is_ascii_digit())
        }
        _ => false,
    };
    if !shape {
        return false;
    }
    let d = digits_only(t);
    if d.iter().all(|x| *x == 0) {
        return false;
    }
    let total: u32 = [1, 4, 3, 7, 5, 8, 6, 9, 10]
        .iter()
        .zip(&d)
        .map(|(w, v)| w * v)
        .sum();
    total.is_multiple_of(11)
}

const VERHOEFF_D: [[usize; 10]; 10] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
    [1, 2, 3, 4, 0, 6, 7, 8, 9, 5],
    [2, 3, 4, 0, 1, 7, 8, 9, 5, 6],
    [3, 4, 0, 1, 2, 8, 9, 5, 6, 7],
    [4, 0, 1, 2, 3, 9, 5, 6, 7, 8],
    [5, 9, 8, 7, 6, 0, 4, 3, 2, 1],
    [6, 5, 9, 8, 7, 1, 0, 4, 3, 2],
    [7, 6, 5, 9, 8, 2, 1, 0, 4, 3],
    [8, 7, 6, 5, 9, 3, 2, 1, 0, 4],
    [9, 8, 7, 6, 5, 4, 3, 2, 1, 0],
];

const VERHOEFF_P: [[usize; 10]; 8] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
    [1, 5, 7, 6, 2, 8, 3, 0, 9, 4],
    [5, 8, 0, 3, 7, 9, 6, 1, 4, 2],
    [8, 9, 1, 6, 0, 4, 3, 5, 2, 7],
    [9, 4, 5, 3, 1, 2, 6, 8, 7, 0],
    [4, 2, 8, 6, 5, 7, 3, 9, 0, 1],
    [2, 7, 9, 3, 8, 0, 6, 4, 1, 5],
    [7, 0, 4, 6, 9, 1, 3, 2, 5, 8],
];

/// Verhoeff dihedral-group checksum over a non-empty decimal digit string.
#[must_use]
pub fn validate_verhoeff(text: &str) -> bool {
    let d = digits_only(text);
    if d.is_empty() {
        return false;
    }
    let mut c = 0usize;
    for (i, &digit) in d.iter().rev().enumerate() {
        c = VERHOEFF_D[c][VERHOEFF_P[i % 8][digit as usize]];
    }
    c == 0
}

/// Indian Aadhaar number: 12 digits, first digit in `2..=9`, valid Verhoeff checksum.
#[must_use]
pub fn validate_aadhaar(text: &str) -> bool {
    let d = digits_only(text);
    d.len() == 12 && d[0] >= 2 && validate_verhoeff(text)
}

/// Saudi National ID (leading 1) or Iqama (leading 2): 10 decimal/Arabic-Indic digits.
#[must_use]
pub fn validate_saudi_id(text: &str) -> bool {
    let mut digits = Vec::with_capacity(10);
    for c in text.chars() {
        match c {
            '0'..='9' => digits.push(u32::from(c) - u32::from('0')),
            '\u{0660}'..='\u{0669}' => digits.push(u32::from(c) - 0x0660),
            '\u{06F0}'..='\u{06F9}' => digits.push(u32::from(c) - 0x06F0),
            ' ' | '-' => {}
            _ => return false,
        }
    }
    if digits.len() != 10 || !matches!(digits[0], 1 | 2) {
        return false;
    }
    let sum: u32 = digits
        .iter()
        .enumerate()
        .map(|(i, &d)| {
            if i % 2 == 0 {
                let doubled = d * 2;
                doubled / 10 + doubled % 10
            } else {
                d
            }
        })
        .sum();
    sum.is_multiple_of(10)
}

/// US DEA registration number: 2 uppercase letters + 7 digits, DEA check digit.
#[must_use]
pub fn validate_dea(text: &str) -> bool {
    let c = compact(text, true);
    let b = c.as_bytes();
    if b.len() != 9
        || !matches!(b[0], b'A'..=b'H' | b'J'..=b'N' | b'P' | b'R'..=b'U' | b'X' | b'Z')
        || !b[1].is_ascii_uppercase()
        || !b[2..].iter().all(u8::is_ascii_digit)
    {
        return false;
    }
    let d: Vec<u32> = b[2..].iter().map(|&x| u32::from(x - b'0')).collect();
    let sum = (d[0] + d[2] + d[4]) + 2 * (d[1] + d[3] + d[5]);
    sum % 10 == d[6]
}

/// Structural Medical Record Number (6–16 ASCII alphanumerics containing at least 4 digits).
#[must_use]
pub fn validate_mrn(text: &str) -> bool {
    let c = compact(text, true);
    c.is_ascii()
        && (6..=16).contains(&c.len())
        && c.bytes().all(|b| b.is_ascii_alphanumeric())
        && c.bytes().filter(u8::is_ascii_digit).count() >= 4
}

/// India ABHA number: 14 digits, optionally formatted `XX-XXXX-XXXX-XXXX`.
#[must_use]
pub fn validate_abha_number(text: &str) -> bool {
    let c = compact(text, true);
    c.len() == 14 && c.bytes().all(|b| b.is_ascii_digit())
}

/// Canadian Ontario Health Card (OHIP): 10 digits with standard Luhn check digit.
#[must_use]
pub fn validate_ontario_health_card(text: &str) -> bool {
    let d = digits_only(text);
    d.len() == 10 && luhn_check_digit(&d[..9]) == d[9]
}

/// Canadian British Columbia Personal Health Number: 10 digits starting with `9`, weighted mod 11.
#[must_use]
pub fn validate_bc_phn(text: &str) -> bool {
    let d = digits_only(text);
    if d.len() != 10 || d[0] != 9 {
        return false;
    }
    const WEIGHTS: [u32; 8] = [2, 4, 8, 5, 10, 9, 7, 3];
    let total: u32 = d[1..9]
        .iter()
        .zip(WEIGHTS.iter())
        .map(|(&digit, &w)| digit * w)
        .sum();
    let check = 11 - (total % 11);
    !matches!(check, 10 | 11) && check == d[9]
}

/// Indian PAN: `^[A-Z]{3}[ABCFGHLJPT][A-Z][0-9]{4}[A-Z]$`.
#[must_use]
pub fn validate_pan(text: &str) -> bool {
    let c = compact(text, false);
    let b = c.as_bytes();
    b.len() == 10
        && b[0..3].iter().all(u8::is_ascii_uppercase)
        && matches!(
            b[3],
            b'A' | b'B' | b'C' | b'F' | b'G' | b'H' | b'L' | b'J' | b'P' | b'T'
        )
        && b[4].is_ascii_uppercase()
        && b[5..9].iter().all(u8::is_ascii_digit)
        && b[9].is_ascii_uppercase()
}

/// Indian GSTIN: 15 characters with Luhn-mod-36 check character.
#[must_use]
pub fn validate_gstin(text: &str) -> bool {
    const CHARSET: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let c = compact(text, false);
    let b = c.as_bytes();
    if b.len() != 15 || !b[0..2].iter().all(u8::is_ascii_digit) {
        return false;
    }
    let Some(pan_ok) = std::str::from_utf8(&b[2..12]).ok().map(validate_pan) else {
        return false;
    };
    if !pan_ok || !b[12].is_ascii_alphanumeric() || b[13] != b'Z' {
        return false;
    }
    let mut factor = 1u32;
    let mut sum = 0u32;
    for &ch in &b[..14] {
        let Some(pos) = CHARSET.iter().position(|&x| x == ch) else {
            return false;
        };
        let mut add = factor * (pos as u32);
        factor = if factor == 2 { 1 } else { 2 };
        add = (add / 36) + (add % 36);
        sum += add;
    }
    let check_idx = ((36 - (sum % 36)) % 36) as usize;
    CHARSET.get(check_idx) == Some(&b[14])
}

/// ISBN-10 or ISBN-13 checksum validator.
#[must_use]
pub fn validate_isbn(text: &str) -> bool {
    let c = compact(text, true);
    let b = c.as_bytes();
    if b.len() == 10 {
        let mut total = 0u32;
        for (idx, &ch) in b.iter().enumerate() {
            let weight = (10 - idx) as u32;
            let val = if idx == 9 && ch == b'X' {
                10
            } else if ch.is_ascii_digit() {
                u32::from(ch - b'0')
            } else {
                return false;
            };
            total += weight * val;
        }
        return total.is_multiple_of(11);
    }
    if b.len() == 13
        && (b.starts_with(b"978") || b.starts_with(b"979"))
        && b.iter().all(u8::is_ascii_digit)
    {
        let total: u32 = b
            .iter()
            .enumerate()
            .map(|(i, &ch)| {
                let d = u32::from(ch - b'0');
                if i % 2 == 0 { d } else { d * 3 }
            })
            .sum();
        return total.is_multiple_of(10);
    }
    false
}

/// French NIR / INSEE number (13 digits with 2A/2B Corsica handling + 2-digit mod-97 key).
#[must_use]
pub fn validate_french_nir(text: &str) -> bool {
    let s = compact(text, true);
    if s.len() != 15 {
        return false;
    }
    let bytes = s.as_bytes();
    if !matches!(bytes[0], b'1' | b'2' | b'3' | b'4' | b'7' | b'8') {
        return false;
    }
    let month: u32 = match s[3..5].parse() {
        Ok(v) => v,
        Err(_) => return false,
    };
    if !((1..=12).contains(&month) || (20..=42).contains(&month) || (50..=99).contains(&month)) {
        return false;
    }
    let body = &s[..13];
    let key: u64 = match s[13..15].parse() {
        Ok(v) if (1..=97).contains(&v) => v,
        _ => return false,
    };
    let mut adjust: u64 = 0;
    let normalized_body: String = if &s[5..7] == "2A" {
        adjust = 1_000_000;
        format!("{}20{}", &s[..5], &s[7..13])
    } else if &s[5..7] == "2B" {
        adjust = 2_000_000;
        format!("{}20{}", &s[..5], &s[7..13])
    } else {
        body.to_owned()
    };
    let Ok(num) = normalized_body.parse::<u64>() else {
        return false;
    };
    if num < adjust {
        return false;
    }
    key == 97 - ((num - adjust) % 97)
}

/// Spanish DNI (8 digits + check letter) or NIE (X/Y/Z + 7 digits + check letter).
#[must_use]
pub fn validate_spanish_dni_nie(text: &str) -> bool {
    const TABLE: &[u8; 23] = b"TRWAGMYFPDXBNJZSQVHLCKE";
    let s = compact(text, true);
    let b = s.as_bytes();
    if b.len() != 9 {
        return false;
    }
    let prefix_digit = match b[0] {
        b'X' => Some('0'),
        b'Y' => Some('1'),
        b'Z' => Some('2'),
        c if c.is_ascii_digit() => Some(c as char),
        _ => None,
    };
    let Some(first) = prefix_digit else {
        return false;
    };
    if !b[1..8].iter().all(u8::is_ascii_digit) {
        return false;
    }
    let mut num_str = String::with_capacity(8);
    num_str.push(first);
    num_str.push_str(&s[1..8]);
    let Ok(num) = num_str.parse::<usize>() else {
        return false;
    };
    b[8] == TABLE[num % 23]
}

/// Italian Codice Fiscale (16 characters with odd/even mod-26 check character).
#[must_use]
pub fn validate_italian_codice_fiscale(text: &str) -> bool {
    let s = compact(text, true);
    let b = s.as_bytes();
    if b.len() != 16 || !b.iter().all(u8::is_ascii_alphanumeric) {
        return false;
    }
    if !b[0..6].iter().all(u8::is_ascii_uppercase)
        || !b[6..8].iter().all(u8::is_ascii_digit)
        || !b[8].is_ascii_uppercase()
        || !b[9..11].iter().all(u8::is_ascii_digit)
        || !b[11].is_ascii_uppercase()
        || !b[12..15].iter().all(u8::is_ascii_digit)
        || !b[15].is_ascii_uppercase()
    {
        return false;
    }
    let odd_val = |c: u8| -> Option<u32> {
        Some(match c {
            b'0' | b'A' => 1,
            b'1' | b'B' => 0,
            b'2' | b'C' => 5,
            b'3' | b'D' => 7,
            b'4' | b'E' => 9,
            b'5' | b'F' => 13,
            b'6' | b'G' => 15,
            b'7' | b'H' => 17,
            b'8' | b'I' => 19,
            b'9' | b'J' => 21,
            b'K' => 2,
            b'L' => 4,
            b'M' => 18,
            b'N' => 20,
            b'O' => 11,
            b'P' => 3,
            b'Q' => 6,
            b'R' => 8,
            b'S' => 12,
            b'T' => 14,
            b'U' => 16,
            b'V' => 10,
            b'W' => 22,
            b'X' => 25,
            b'Y' => 24,
            b'Z' => 23,
            _ => return None,
        })
    };
    let even_val = |c: u8| -> Option<u32> {
        if c.is_ascii_digit() {
            Some(u32::from(c - b'0'))
        } else if c.is_ascii_uppercase() {
            Some(u32::from(c - b'A'))
        } else {
            None
        }
    };
    let mut sum = 0u32;
    for (idx, &ch) in b[..15].iter().enumerate() {
        let v = if idx.is_multiple_of(2) {
            odd_val(ch)
        } else {
            even_val(ch)
        };
        let Some(val) = v else {
            return false;
        };
        sum += val;
    }
    b[15] == b'A' + (sum % 26) as u8
}

/// German Steuer-ID (11 digits, ISO 7064 Mod 11, 10 check digit).
#[must_use]
pub fn validate_german_steuer_id(text: &str) -> bool {
    let d = digits_only(text);
    if d.len() != 11 || d[0] == 0 {
        return false;
    }
    let mut counts = [0u8; 10];
    for &x in &d[..10] {
        counts[x as usize] += 1;
    }
    let distinct = counts.iter().filter(|&&c| c > 0).count();
    let max_rep = counts.iter().copied().max().unwrap_or(0);
    if !((distinct == 9 && max_rep == 2) || (distinct == 8 && max_rep == 3)) {
        return false;
    }
    let mut product = 10u32;
    for &x in &d[..10] {
        let mut sum = (x + product) % 10;
        if sum == 0 {
            sum = 10;
        }
        product = (sum * 2) % 11;
    }
    let expected = (11 - product) % 10;
    d[10] == expected
}

/// German Krankenversichertennummer (eGK: 1 letter + 9 digits with Luhn check digit).
#[must_use]
pub fn validate_german_kvnummer(text: &str) -> bool {
    let s = compact(text, true);
    let b = s.as_bytes();
    if b.len() != 10 || !b[0].is_ascii_uppercase() || !b[1..].iter().all(u8::is_ascii_digit) {
        return false;
    }
    let letter_pos = u32::from(b[0] - b'A') + 1;
    let mut luhn_digits = Vec::with_capacity(10);
    luhn_digits.push(letter_pos / 10);
    luhn_digits.push(letter_pos % 10);
    for &ch in &b[1..9] {
        luhn_digits.push(u32::from(ch - b'0'));
    }
    let check = u32::from(b[9] - b'0');
    check == luhn_check_digit(&luhn_digits)
}

/// Dutch BSN (9 digits passing the weighted `11-proef`).
#[must_use]
pub fn validate_dutch_bsn(text: &str) -> bool {
    let d = digits_only(text);
    if d.len() != 9 || d.iter().all(|&x| x == 0) {
        return false;
    }
    let weights = [9i32, 8, 7, 6, 5, 4, 3, 2, -1];
    let sum: i32 = d.iter().zip(weights).map(|(&x, w)| x as i32 * w).sum();
    sum > 0 && sum % 11 == 0
}

/// Polish PESEL (11 digits with date encoding & `[1,3,7,9]` mod-10 check digit).
#[must_use]
pub fn validate_polish_pesel(text: &str) -> bool {
    let d = digits_only(text);
    if d.len() != 11 {
        return false;
    }
    let month = (d[2] * 10 + d[3]) % 20;
    let day = d[4] * 10 + d[5];
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return false;
    }
    let weights = [1, 3, 7, 9, 1, 3, 7, 9, 1, 3];
    let sum: u32 = d[..10].iter().zip(weights).map(|(&x, w)| x * w).sum();
    let check = (10 - (sum % 10)) % 10;
    check == d[10]
}

/// Swedish Personnummer (10 or 12 digits with Luhn check on trailing 10 digits).
#[must_use]
pub fn validate_swedish_personnummer(text: &str) -> bool {
    let d = digits_only(text);
    let tail = match d.len() {
        10 => &d[..],
        12 => &d[2..],
        _ => return false,
    };
    let month = tail[2] * 10 + tail[3];
    let day = tail[4] * 10 + tail[5];
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return false;
    }
    tail[9] == luhn_check_digit(&tail[..9])
}

/// Norwegian Fodselsnummer (11 digits with dual mod-11 check digits).
#[must_use]
pub fn validate_norwegian_fodselsnummer(text: &str) -> bool {
    let d = digits_only(text);
    if d.len() != 11 {
        return false;
    }
    let day = d[0] * 10 + d[1];
    let month = d[2] * 10 + d[3];
    if !(1..=31).contains(&day) || !(1..=12).contains(&month) {
        return false;
    }
    let w1 = [3u32, 7, 6, 1, 8, 9, 4, 5, 2, 1];
    let w2 = [5u32, 4, 3, 2, 7, 6, 5, 4, 3, 2, 1];
    let s1: u32 = d[..10].iter().zip(w1).map(|(&x, w)| x * w).sum();
    let s2: u32 = d.iter().zip(w2).map(|(&x, w)| x * w).sum();
    s1.is_multiple_of(11) && s2.is_multiple_of(11)
}

/// Danish CPR number (10 digits `DDMMYYSSSS` with calendar date bounds).
#[must_use]
pub fn validate_danish_cpr(text: &str) -> bool {
    let d = digits_only(text);
    if d.len() != 10 {
        return false;
    }
    let day = d[0] * 10 + d[1];
    let month = d[2] * 10 + d[3];
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return false;
    }
    let max_day = match month {
        2 => 29,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    day <= max_day && d[6..].iter().any(|&x| x != 0)
}

/// Finnish HETU (`DDMMYY[+-A..]NNNC` with mod-31 check character).
#[must_use]
pub fn validate_finnish_hetu(text: &str) -> bool {
    const CHECK_CHARS: &[u8; 31] = b"0123456789ABCDEFHJKLMNPRSTUVWXY";
    let s = text.trim().to_ascii_uppercase();
    let b = s.as_bytes();
    if b.len() != 11
        || !b[..6].iter().all(u8::is_ascii_digit)
        || !matches!(
            b[6],
            b'+' | b'-'
                | b'Y'
                | b'X'
                | b'W'
                | b'V'
                | b'U'
                | b'A'
                | b'B'
                | b'C'
                | b'D'
                | b'E'
                | b'F'
        )
        || !b[7..10].iter().all(u8::is_ascii_digit)
    {
        return false;
    }
    let mut num_str = String::with_capacity(9);
    num_str.push_str(&s[..6]);
    num_str.push_str(&s[7..10]);
    let Ok(val) = num_str.parse::<usize>() else {
        return false;
    };
    b[10] == CHECK_CHARS[val % 31]
}

/// Swiss AHV/AVS 13-digit identifier (`756` prefix + EAN-13 check digit).
#[must_use]
pub fn validate_swiss_ahv(text: &str) -> bool {
    let cleaned: String = text
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '.')
        .collect();
    let d = digits_only(&cleaned);
    if cleaned.len() != 13 || d.len() != 13 || d[..3] != [7, 5, 6] {
        return false;
    }
    let sum: u32 = d[..12]
        .iter()
        .enumerate()
        .map(|(i, &x)| if i.is_multiple_of(2) { x } else { x * 3 })
        .sum();
    (10 - (sum % 10)) % 10 == d[12]
}

/// Brazilian CPF (11 digits with dual mod-11 check digits).
#[must_use]
pub fn validate_brazilian_cpf(text: &str) -> bool {
    let d = digits_only(text);
    if d.len() != 11 || d.windows(2).all(|w| w[0] == w[1]) {
        return false;
    }
    let s1: u32 = d[..9]
        .iter()
        .enumerate()
        .map(|(i, &x)| x * (10 - i as u32))
        .sum();
    let c1 = match (s1 * 10) % 11 {
        10 => 0,
        v => v,
    };
    if d[9] != c1 {
        return false;
    }
    let s2: u32 = d[..10]
        .iter()
        .enumerate()
        .map(|(i, &x)| x * (11 - i as u32))
        .sum();
    let c2 = match (s2 * 10) % 11 {
        10 => 0,
        v => v,
    };
    d[10] == c2
}

/// Brazilian CNS (15-digit Cartao Nacional de Saude).
#[must_use]
pub fn validate_brazilian_cns(text: &str) -> bool {
    let d = digits_only(text);
    if d.len() != 15 {
        return false;
    }
    if matches!(d[0], 1 | 2) {
        let sum: u32 = d[..11]
            .iter()
            .enumerate()
            .map(|(i, &x)| x * (15 - i as u32))
            .sum();
        let dv_raw = 11 - (sum % 11);
        let dv = if dv_raw == 11 { 0 } else { dv_raw };
        if dv == 10 {
            let sum2 = sum + 2;
            let dv2_raw = 11 - (sum2 % 11);
            let dv2 = if dv2_raw == 11 { 0 } else { dv2_raw };
            d[11..15] == [0, 0, 1, dv2]
        } else {
            d[11..15] == [0, 0, 0, dv]
        }
    } else if matches!(d[0], 7..=9) {
        let sum: u32 = d
            .iter()
            .enumerate()
            .map(|(i, &x)| x * (15 - i as u32))
            .sum();
        sum.is_multiple_of(11)
    } else {
        false
    }
}

/// Mexican CURP (18 characters with Renapo mod-10 check digit).
#[must_use]
pub fn validate_mexican_curp(text: &str) -> bool {
    const DICT: &str = "0123456789ABCDEFGHIJKLMN\u{00D1}OPQRSTUVWXYZ";
    let s = compact(text, false);
    let chars: Vec<char> = s.chars().collect();
    if chars.len() != 18 {
        return false;
    }
    if !chars[..4].iter().all(|c| c.is_ascii_uppercase())
        || !chars[4..10].iter().all(|c| c.is_ascii_digit())
        || !matches!(chars[10], 'H' | 'M' | 'X')
        || !chars[11..16].iter().all(|c| c.is_ascii_uppercase())
        || !chars[16].is_ascii_alphanumeric()
        || !chars[17].is_ascii_digit()
    {
        return false;
    }
    let sum: usize = chars[..17]
        .iter()
        .enumerate()
        .filter_map(|(i, &ch)| DICT.chars().position(|d| d == ch).map(|v| v * (18 - i)))
        .sum();
    let expected = (10 - (sum % 10)) % 10;
    chars[17].to_digit(10) == Some(expected as u32)
}

/// Argentine CUIT/CUIL (11 digits with mod-11 check digit).
#[must_use]
pub fn validate_argentine_cuit(text: &str) -> bool {
    let d = digits_only(text);
    if d.len() != 11 {
        return false;
    }
    let prefix = d[0] * 10 + d[1];
    if !matches!(prefix, 20 | 23 | 24 | 27 | 30 | 33 | 34) {
        return false;
    }
    let weights = [5u32, 4, 3, 2, 7, 6, 5, 4, 3, 2];
    let sum: u32 = d[..10].iter().zip(weights).map(|(&x, w)| x * w).sum();
    let rem = 11 - (sum % 11);
    let expected = match rem {
        11 => 0,
        10 => 9,
        v => v,
    };
    d[10] == expected
}

/// Chilean RUT/RUN (body digits + mod-11 check digit or `K`).
#[must_use]
pub fn validate_chilean_rut(text: &str) -> bool {
    let cleaned: String = text
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-' && *c != '.')
        .map(|c| c.to_ascii_uppercase())
        .collect();
    let b = cleaned.as_bytes();
    if !(8..=9).contains(&b.len()) || !b[..b.len() - 1].iter().all(u8::is_ascii_digit) {
        return false;
    }
    let mut sum = 0u32;
    let mut mul = 2u32;
    for &ch in b[..b.len() - 1].iter().rev() {
        sum += u32::from(ch - b'0') * mul;
        mul = if mul == 7 { 2 } else { mul + 1 };
    }
    let expected = match 11 - (sum % 11) {
        11 => b'0',
        10 => b'K',
        v => b'0' + v as u8,
    };
    b[b.len() - 1] == expected
}

/// Turkish T.C. Kimlik No (11 digits with dual checksum rules).
#[must_use]
pub fn validate_turkish_tckn(text: &str) -> bool {
    let d = digits_only(text);
    if d.len() != 11 || d[0] == 0 {
        return false;
    }
    let odd_sum: i32 = (d[0] + d[2] + d[4] + d[6] + d[8]) as i32;
    let even_sum: i32 = (d[1] + d[3] + d[5] + d[7]) as i32;
    let d9 = (odd_sum * 7 - even_sum).rem_euclid(10) as u32;
    let d10 = (d[..10].iter().sum::<u32>()) % 10;
    d[9] == d9 && d[10] == d10
}

/// Israeli Teudat Zehut (5-9 digits, zero-padded to 9 digits, Luhn mod-10 == 0).
#[must_use]
pub fn validate_israeli_teudat_zehut(text: &str) -> bool {
    let d = digits_only(text);
    if !(5..=9).contains(&d.len()) || d.iter().all(|&x| x == 0) {
        return false;
    }
    let mut padded = [0u32; 9];
    let offset = 9 - d.len();
    padded[offset..].copy_from_slice(&d);
    padded[8] == luhn_check_digit(&padded[..8])
}

/// UAE Emirates ID (`784-YYYY-NNNNNNN-C` 15 digits with Luhn check digit).
#[must_use]
pub fn validate_uae_emirates_id(text: &str) -> bool {
    let d = digits_only(text);
    d.len() == 15 && d[..3] == [7, 8, 4] && d[14] == luhn_check_digit(&d[..14])
}

/// Singapore NRIC/FIN (`[STFGM]` + 7 digits + weighted mod-11 letter).
#[must_use]
pub fn validate_singapore_nric(text: &str) -> bool {
    let s = compact(text, true);
    let b = s.as_bytes();
    if b.len() != 9 || !b[1..8].iter().all(u8::is_ascii_digit) {
        return false;
    }
    let weights = [2u32, 7, 6, 5, 4, 3, 2];
    let base: u32 = b[1..8]
        .iter()
        .zip(weights)
        .map(|(&ch, w)| u32::from(ch - b'0') * w)
        .sum();
    let offset = match b[0] {
        b'T' | b'G' => 4,
        b'M' => 3,
        b'S' | b'F' => 0,
        _ => return false,
    };
    let idx = ((base + offset) % 11) as usize;
    let table: &[u8; 11] = match b[0] {
        b'S' | b'T' => b"JZIHGFEDCBA",
        b'F' | b'G' | b'M' => b"XWUTRQPNMLK",
        _ => return false,
    };
    b[8] == table[idx]
}

/// Hong Kong HKID (`[A-Z]{1,2}[0-9]{6}([0-9A])` weighted mod-11).
#[must_use]
pub fn validate_hong_kong_hkid(text: &str) -> bool {
    let cleaned: String = text
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '(' && *c != ')')
        .map(|c| c.to_ascii_uppercase())
        .collect();
    let b = cleaned.as_bytes();
    let (prefix_vals, rest) = match b.len() {
        8 if b[0].is_ascii_uppercase() => ([36u32, u32::from(b[0] - b'A') + 10], &b[1..]),
        9 if b[0].is_ascii_uppercase() && b[1].is_ascii_uppercase() => (
            [u32::from(b[0] - b'A') + 10, u32::from(b[1] - b'A') + 10],
            &b[2..],
        ),
        _ => return false,
    };
    if rest.len() != 7 || !rest[..6].iter().all(u8::is_ascii_digit) {
        return false;
    }
    let check_val = match rest[6] {
        b'A' => 10u32,
        c if c.is_ascii_digit() => u32::from(c - b'0'),
        _ => return false,
    };
    let mut sum = prefix_vals[0] * 9 + prefix_vals[1] * 8;
    for (i, &ch) in rest[..6].iter().enumerate() {
        sum += u32::from(ch - b'0') * (7 - i as u32);
    }
    (sum + check_val).is_multiple_of(11)
}

/// Japanese Individual Number / My Number (12 digits with mod-11 check digit).
#[must_use]
pub fn validate_japanese_my_number(text: &str) -> bool {
    let d = digits_only(text);
    if d.len() != 12 {
        return false;
    }
    let mut sum = 0u32;
    for n in 1..=11u32 {
        let p = d[11 - n as usize];
        let q = if n <= 6 { n + 1 } else { n - 5 };
        sum += p * q;
    }
    let rem = sum % 11;
    let check = if rem <= 1 { 0 } else { 11 - rem };
    d[11] == check
}

/// South Korean Resident Registration Number (13 digits with weighted mod-11 check).
#[must_use]
pub fn validate_korean_rrn(text: &str) -> bool {
    let d = digits_only(text);
    if d.len() != 13 || !(1..=12).contains(&(d[2] * 10 + d[3])) || !(1..=8).contains(&d[6]) {
        return false;
    }
    let weights = [2u32, 3, 4, 5, 6, 7, 8, 9, 2, 3, 4, 5];
    let sum: u32 = d[..12].iter().zip(weights).map(|(&x, w)| x * w).sum();
    (11 - (sum % 11)) % 10 == d[12]
}

/// Chinese Resident Identity Card number (18 chars, ISO 7064 Mod 11-2 check).
#[must_use]
pub fn validate_chinese_resident_id(text: &str) -> bool {
    const TABLE: &[u8; 11] = b"10X98765432";
    let s = compact(text, false);
    let b = s.as_bytes();
    if b.len() != 18 || !b[..17].iter().all(u8::is_ascii_digit) {
        return false;
    }
    let weights = [7u32, 9, 10, 5, 8, 4, 2, 1, 6, 3, 7, 9, 10, 5, 8, 4, 2];
    let sum: u32 = b[..17]
        .iter()
        .zip(weights)
        .map(|(&ch, w)| u32::from(ch - b'0') * w)
        .sum();
    b[17] == TABLE[(sum % 11) as usize]
}

/// South African 13-digit ID number (`YYMMDDSSSSCAZ` with Luhn check digit).
#[must_use]
pub fn validate_south_african_id(text: &str) -> bool {
    let d = digits_only(text);
    if d.len() != 13 {
        return false;
    }
    let month = d[2] * 10 + d[3];
    let day = d[4] * 10 + d[5];
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || d[10] > 1 {
        return false;
    }
    d[12] == luhn_check_digit(&d[..12])
}

/// New Zealand NHI (National Health Index, legacy 3L+4D or 2026 3L+2D+2L format).
#[must_use]
pub fn validate_new_zealand_nhi(text: &str) -> bool {
    let s = compact(text, true);
    let b = s.as_bytes();
    if b.len() != 7 || b.iter().any(|&c| matches!(c, b'I' | b'O')) {
        return false;
    }
    if !b[..3].iter().all(u8::is_ascii_uppercase)
        || !b[3].is_ascii_digit()
        || !b[4].is_ascii_digit()
    {
        return false;
    }
    let alpha_code = |c: u8| -> Option<u32> {
        if !c.is_ascii_uppercase() || matches!(c, b'I' | b'O') {
            return None;
        }
        let mut idx = u32::from(c - b'A') + 1;
        if c > b'O' {
            idx -= 2;
        } else if c > b'I' {
            idx -= 1;
        }
        Some(idx)
    };
    let mut base = 0u32;
    for (i, &ch) in b.iter().enumerate().take(3) {
        let Some(v) = alpha_code(ch) else {
            return false;
        };
        base += v * (7 - i as u32);
    }
    base += u32::from(b[3] - b'0') * 4 + u32::from(b[4] - b'0') * 3;
    if b[5].is_ascii_digit() && b[6].is_ascii_digit() {
        let total = base + u32::from(b[5] - b'0') * 2;
        let rem = total % 11;
        if rem == 0 {
            return false;
        }
        let expected = (11 - rem) % 10;
        u32::from(b[6] - b'0') == expected
    } else if b[5].is_ascii_uppercase() && b[6].is_ascii_uppercase() {
        let Some(v5) = alpha_code(b[5]) else {
            return false;
        };
        let Some(v6) = alpha_code(b[6]) else {
            return false;
        };
        let total = base + v5 * 2;
        let expected = 24 - (total % 24);
        v6 == expected
    } else {
        false
    }
}

/// ORCID researcher identifier (ISO 7064 Mod 11-2 over 16 characters).
#[must_use]
pub fn validate_orcid(text: &str) -> bool {
    let s = compact(text, true);
    let b = s.as_bytes();
    if b.len() != 16 || !b[..15].iter().all(u8::is_ascii_digit) {
        return false;
    }
    let mut total = 0u32;
    for &ch in &b[..15] {
        total = (total + u32::from(ch - b'0')) * 2;
    }
    let rem = total % 11;
    let check = (12 - rem) % 11;
    let expected = if check == 10 {
        b'X'
    } else {
        b'0' + check as u8
    };
    b[15] == expected
}

/// US Medicare Beneficiary Identifier (CMS MBI, 11 characters excluding S/L/O/I/B/Z).
#[must_use]
pub fn validate_cms_mbi(text: &str) -> bool {
    let s = compact(text, true);
    let b = s.as_bytes();
    if b.len() != 11 {
        return false;
    }
    let is_alpha =
        |c: u8| c.is_ascii_uppercase() && !matches!(c, b'S' | b'L' | b'O' | b'I' | b'B' | b'Z');
    let is_alnum = |c: u8| c.is_ascii_digit() || is_alpha(c);
    matches!(b[0], b'1'..=b'9')
        && is_alpha(b[1])
        && is_alnum(b[2])
        && b[3].is_ascii_digit()
        && is_alpha(b[4])
        && is_alnum(b[5])
        && b[6].is_ascii_digit()
        && is_alpha(b[7])
        && is_alpha(b[8])
        && b[9].is_ascii_digit()
        && b[10].is_ascii_digit()
}

/// ISO 3779 US Vehicle Identification Number (17 chars excluding I/O/Q, mod-11 check digit at index 8).
#[must_use]
pub fn validate_us_vin(text: &str) -> bool {
    let s = compact(text, true);
    let b = s.as_bytes();
    if b.len() != 17 || b.iter().any(|&c| matches!(c, b'I' | b'O' | b'Q')) {
        return false;
    }
    let translit = |c: u8| -> Option<u32> {
        Some(match c {
            b'0'..=b'9' => u32::from(c - b'0'),
            b'A' | b'J' => 1,
            b'B' | b'K' | b'S' => 2,
            b'C' | b'L' | b'T' => 3,
            b'D' | b'M' | b'U' => 4,
            b'E' | b'N' | b'V' => 5,
            b'F' | b'W' => 6,
            b'G' | b'P' | b'X' => 7,
            b'H' | b'Y' => 8,
            b'R' | b'Z' => 9,
            _ => return None,
        })
    };
    let weights = [8u32, 7, 6, 5, 4, 3, 2, 10, 0, 9, 8, 7, 6, 5, 4, 3, 2];
    let mut sum = 0u32;
    for (&ch, w) in b.iter().zip(weights) {
        let Some(v) = translit(ch) else {
            return false;
        };
        sum += v * w;
    }
    let expected = match sum % 11 {
        10 => b'X',
        v => b'0' + v as u8,
    };
    b[8] == expected
}

/// IMEI device identifier (15 digits with Luhn check digit).
#[must_use]
pub fn validate_imei(text: &str) -> bool {
    validate_luhn(text) && digits_only(text).len() == 15
}

/// Predicate signature for deterministic identifier validators.
pub type ValidatorFn = fn(&str) -> bool;

/// Canonical registry of all built-in deterministic identifier validators (53 validators).
pub const ALL_VALIDATORS: &[(&str, ValidatorFn)] = &[
    ("ssn", validate_ssn),
    ("phone_us", validate_phone_us),
    ("luhn", validate_luhn),
    ("npi", validate_npi),
    ("iban", validate_iban),
    ("bic", validate_bic),
    ("uk_nhs_number", validate_uk_nhs_number),
    ("uk_nino", validate_uk_nino),
    ("canadian_sin", validate_canadian_sin),
    ("australian_medicare", validate_australian_medicare),
    ("australian_tfn", validate_australian_tfn),
    ("verhoeff", validate_verhoeff),
    ("aadhaar", validate_aadhaar),
    ("saudi_id", validate_saudi_id),
    ("dea", validate_dea),
    ("mrn", validate_mrn),
    ("abha_number", validate_abha_number),
    ("ontario_health_card", validate_ontario_health_card),
    ("bc_phn", validate_bc_phn),
    ("pan", validate_pan),
    ("gstin", validate_gstin),
    ("isbn", validate_isbn),
    ("french_nir", validate_french_nir),
    ("spanish_dni_nie", validate_spanish_dni_nie),
    ("italian_codice_fiscale", validate_italian_codice_fiscale),
    ("german_steuer_id", validate_german_steuer_id),
    ("german_kvnummer", validate_german_kvnummer),
    ("dutch_bsn", validate_dutch_bsn),
    ("polish_pesel", validate_polish_pesel),
    ("swedish_personnummer", validate_swedish_personnummer),
    ("norwegian_fodselsnummer", validate_norwegian_fodselsnummer),
    ("danish_cpr", validate_danish_cpr),
    ("finnish_hetu", validate_finnish_hetu),
    ("swiss_ahv", validate_swiss_ahv),
    ("brazilian_cpf", validate_brazilian_cpf),
    ("brazilian_cns", validate_brazilian_cns),
    ("mexican_curp", validate_mexican_curp),
    ("argentine_cuit", validate_argentine_cuit),
    ("chilean_rut", validate_chilean_rut),
    ("turkish_tckn", validate_turkish_tckn),
    ("israeli_teudat_zehut", validate_israeli_teudat_zehut),
    ("uae_emirates_id", validate_uae_emirates_id),
    ("singapore_nric", validate_singapore_nric),
    ("hong_kong_hkid", validate_hong_kong_hkid),
    ("japanese_my_number", validate_japanese_my_number),
    ("korean_rrn", validate_korean_rrn),
    ("chinese_resident_id", validate_chinese_resident_id),
    ("south_african_id", validate_south_african_id),
    ("new_zealand_nhi", validate_new_zealand_nhi),
    ("orcid", validate_orcid),
    ("cms_mbi", validate_cms_mbi),
    ("us_vin", validate_us_vin),
    ("imei", validate_imei),
];

/// Runs a named validator from [`ALL_VALIDATORS`].
#[must_use]
pub fn run_validator(name: &str, text: &str) -> Option<bool> {
    ALL_VALIDATORS
        .iter()
        .find(|&&(id, _)| id.eq_ignore_ascii_case(name.trim()))
        .map(|&(_, f)| f(text))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Expected values computed with a line-by-line Python mirror of the
    /// OpenMed reference functions.
    #[test]
    fn validators_agree_with_the_openmed_reference() {
        assert!(validate_ssn("123-45-6789"), "ssn 123-45-6789");
        assert!(validate_ssn("078-05-1120"), "ssn 078-05-1120");
        assert!(!validate_ssn("000-12-3456"), "ssn 000-12-3456");
        assert!(!validate_ssn("666-12-3456"), "ssn 666-12-3456");
        assert!(!validate_ssn("912-34-5678"), "ssn 912-34-5678");
        assert!(!validate_ssn("123-00-4567"), "ssn 123-00-4567");
        assert!(!validate_ssn("123-45-0000"), "ssn 123-45-0000");
        assert!(!validate_ssn("12-345-678"), "ssn 12-345-678");
        assert!(
            validate_phone_us("(415) 555-2671"),
            "phone_us (415) 555-2671"
        );
        assert!(
            validate_phone_us("+1 415 555 2671"),
            "phone_us +1 415 555 2671"
        );
        assert!(!validate_phone_us("015-555-2671"), "phone_us 015-555-2671");
        assert!(!validate_phone_us("415-055-2671"), "phone_us 415-055-2671");
        assert!(!validate_phone_us("555-2671"), "phone_us 555-2671");
        assert!(
            !validate_phone_us("12-415-555-2671"),
            "phone_us 12-415-555-2671"
        );
        assert!(
            validate_luhn("4111 1111 1111 1111"),
            "luhn 4111 1111 1111 1111"
        );
        assert!(
            !validate_luhn("4111-1111-1111-1112"),
            "luhn 4111-1111-1111-1112"
        );
        assert!(!validate_luhn("79927398713"), "luhn 79927398713");
        assert!(
            validate_luhn("5500 0000 0000 0004"),
            "luhn 5500 0000 0000 0004"
        );
        assert!(validate_luhn("1234567812345670"), "luhn 1234567812345670");
        assert!(validate_npi("1234567893"), "npi 1234567893");
        assert!(!validate_npi("1234567890"), "npi 1234567890");
        assert!(!validate_npi("12345678"), "npi 12345678");
        assert!(validate_npi("1245319599"), "npi 1245319599");
        assert!(
            validate_iban("GB82 WEST 1234 5698 7654 32"),
            "iban GB82 WEST 1234 5698 7654 32"
        );
        assert!(
            validate_iban("DE89 3704 0044 0532 0130 00"),
            "iban DE89 3704 0044 0532 0130 00"
        );
        assert!(
            !validate_iban("GB82 WEST 1234 5698 7654 33"),
            "iban GB82 WEST 1234 5698 7654 33"
        );
        assert!(
            !validate_iban("DE89 3704 0044 0532 0130"),
            "iban DE89 3704 0044 0532 0130"
        );
        assert!(!validate_iban("XX12345678901234"), "iban XX12345678901234");
        assert!(validate_bic("DEUTDEFF"), "bic DEUTDEFF");
        assert!(validate_bic("DEUTDEFF500"), "bic DEUTDEFF500");
        assert!(validate_bic("deut de ff"), "bic deut de ff");
        assert!(!validate_bic("DEUTXXFF"), "bic DEUTXXFF");
        assert!(!validate_bic("DEUT1EFF"), "bic DEUT1EFF");
        assert!(!validate_bic("DEUTDEF"), "bic DEUTDEF");
        assert!(
            validate_uk_nhs_number("943 476 5919"),
            "uk_nhs_number 943 476 5919"
        );
        assert!(
            !validate_uk_nhs_number("943 476 5918"),
            "uk_nhs_number 943 476 5918"
        );
        assert!(
            validate_uk_nhs_number("401 023 2137"),
            "uk_nhs_number 401 023 2137"
        );
        assert!(!validate_uk_nhs_number("12345"), "uk_nhs_number 12345");
        assert!(validate_uk_nino("AB123456C"), "uk_nino AB123456C");
        assert!(validate_uk_nino("ab 12 34 56 c"), "uk_nino ab 12 34 56 c");
        assert!(!validate_uk_nino("BG123456C"), "uk_nino BG123456C");
        assert!(!validate_uk_nino("DA123456C"), "uk_nino DA123456C");
        assert!(!validate_uk_nino("AO123456C"), "uk_nino AO123456C");
        assert!(!validate_uk_nino("AB123456E"), "uk_nino AB123456E");
        assert!(
            validate_canadian_sin("130 692 544"),
            "canadian_sin 130 692 544"
        );
        assert!(
            validate_canadian_sin("130-692-544"),
            "canadian_sin 130-692-544"
        );
        assert!(
            !validate_canadian_sin("130692545"),
            "canadian_sin 130692545"
        );
        assert!(
            !validate_canadian_sin("046 454 286"),
            "canadian_sin 046 454 286"
        );
        assert!(
            !validate_canadian_sin("130 692-544"),
            "canadian_sin 130 692-544"
        );
        assert!(
            validate_australian_medicare("2123 45670 1"),
            "australian_medicare 2123 45670 1"
        );
        assert!(
            validate_australian_medicare("2123456701"),
            "australian_medicare 2123456701"
        );
        assert!(
            validate_australian_medicare("2123 45670 1 2"),
            "australian_medicare 2123 45670 1 2"
        );
        assert!(
            !validate_australian_medicare("2123 45671 1"),
            "australian_medicare 2123 45671 1"
        );
        assert!(
            !validate_australian_medicare("7123456701"),
            "australian_medicare 7123456701"
        );
        assert!(
            validate_australian_tfn("123 456 782"),
            "australian_tfn 123 456 782"
        );
        assert!(
            validate_australian_tfn("123456782"),
            "australian_tfn 123456782"
        );
        assert!(
            !validate_australian_tfn("123 456 783"),
            "australian_tfn 123 456 783"
        );
        assert!(
            !validate_australian_tfn("000000000"),
            "australian_tfn 000000000"
        );
        assert!(
            !validate_australian_tfn("12345678"),
            "australian_tfn 12345678"
        );
    }

    #[test]
    fn non_ascii_input_is_rejected_without_panicking() {
        for f in [
            validate_iban,
            validate_bic,
            validate_uk_nino,
            validate_australian_medicare,
            validate_australian_tfn,
            validate_canadian_sin,
        ] {
            assert!(!f("ÉÉ12 3456 7890 1234 5"));
            assert!(!f("２１２３４５６７０１"));
        }
    }

    #[test]
    fn tables_match_the_reference_sizes() {
        assert_eq!(IBAN_LENGTHS.len(), 73);
        assert_eq!(BIC_COUNTRY_CODES.len(), 231);
    }

    #[test]
    fn wave2_extended_validators_work_deterministically() {
        assert!(validate_verhoeff("2363"));
        assert!(!validate_verhoeff("2364"));
        assert!(validate_aadhaar("234567890124"));
        assert!(!validate_aadhaar("134567890124"));
        assert!(validate_saudi_id("1098765439"));
        assert!(validate_saudi_id(
            "\u{0662}\u{0660}\u{0663}\u{0664}\u{0665}\u{0666}\u{0667}\u{0668}\u{0669}\u{0667}"
        ));
        assert!(!validate_saudi_id("3034567893"));
        assert!(validate_dea("AB1234563"));
        assert!(!validate_dea("AB1234564"));
        assert!(validate_mrn("MRN-123456"));
        assert!(!validate_mrn("MRN1"));
        assert!(validate_abha_number("91-2345-6789-0123"));
        assert!(validate_ontario_health_card("1234567897"));
        assert!(!validate_ontario_health_card("1234567890"));
        assert!(validate_bc_phn("9123456702"));
        assert!(!validate_bc_phn("9123456703"));
        assert!(validate_pan("ABCPE1234F"));
        assert!(!validate_pan("AB1DE1234F"));
        assert!(validate_gstin("27ABCPE1234F1ZB"));
        assert!(!validate_gstin("27ABCPE1234F1Z1"));
        assert!(validate_isbn("0-306-40615-2"));
        assert!(validate_isbn("978-0-306-40615-7"));
        assert!(!validate_isbn("978-0-306-40615-8"));
    }

    #[test]
    fn extended_international_and_clinical_validators_match_spec() {
        assert!(ALL_VALIDATORS.len() >= 53);
        assert!(validate_french_nir("185057512345673"));
        assert!(validate_french_nir("185052A12345633"));
        assert!(!validate_french_nir("185057512345600"));
        assert!(validate_spanish_dni_nie("12345678Z"));
        assert!(validate_spanish_dni_nie("X1234567L"));
        assert!(!validate_spanish_dni_nie("12345678A"));
        assert!(validate_italian_codice_fiscale("RSSMRA85M01H501Q"));
        assert!(!validate_italian_codice_fiscale("RSSMRA85M01H501A"));
        assert!(validate_german_steuer_id("12345678911"));
        assert!(!validate_german_steuer_id("12345678910"));
        assert!(validate_german_kvnummer("A123456780"));
        assert!(!validate_german_kvnummer("A123456781"));
        assert!(validate_dutch_bsn("111222333"));
        assert!(!validate_dutch_bsn("111222334"));
        assert!(validate_polish_pesel("90010212346"));
        assert!(!validate_polish_pesel("90010212345"));
        assert!(validate_swedish_personnummer("19900102-1238"));
        assert!(!validate_swedish_personnummer("19900102-1237"));
        assert!(validate_norwegian_fodselsnummer("01019012480"));
        assert!(!validate_norwegian_fodselsnummer("01019012481"));
        assert!(validate_danish_cpr("010190-1234"));
        assert!(!validate_danish_cpr("310290-1234"));
        assert!(validate_finnish_hetu("010190-123M"));
        assert!(!validate_finnish_hetu("010190-123A"));
        assert!(validate_swiss_ahv("756.1234.5678.97"));
        assert!(!validate_swiss_ahv("756.1234.5678.90"));
        assert!(validate_brazilian_cpf("52998224725"));
        assert!(!validate_brazilian_cpf("11111111111"));
        assert!(validate_brazilian_cns("123456789010000"));
        assert!(!validate_brazilian_cns("123456789010001"));
        assert!(validate_mexican_curp("ABCD900102HDFXYZ06"));
        assert!(!validate_mexican_curp("ABCD900102HDFXYZ07"));
        assert!(validate_argentine_cuit("20123456786"));
        assert!(!validate_argentine_cuit("20123456785"));
        assert!(validate_chilean_rut("12345678-5"));
        assert!(!validate_chilean_rut("12345678-4"));
        assert!(validate_turkish_tckn("12345678950"));
        assert!(!validate_turkish_tckn("12345678951"));
        assert!(validate_israeli_teudat_zehut("123456782"));
        assert!(!validate_israeli_teudat_zehut("123456783"));
        assert!(validate_uae_emirates_id("784-1990-1234567-6"));
        assert!(!validate_uae_emirates_id("784-1990-1234567-5"));
        assert!(validate_singapore_nric("S1234567D"));
        assert!(!validate_singapore_nric("S1234567A"));
        assert!(validate_hong_kong_hkid("A1234563"));
        assert!(!validate_hong_kong_hkid("A1234564"));
        assert!(validate_japanese_my_number("123456789018"));
        assert!(!validate_japanese_my_number("123456789017"));
        assert!(validate_korean_rrn("9001021234561"));
        assert!(!validate_korean_rrn("9001021234562"));
        assert!(validate_chinese_resident_id("110105199001021238"));
        assert!(!validate_chinese_resident_id("110105199001021237"));
        assert!(validate_south_african_id("9001025001081"));
        assert!(!validate_south_african_id("9001025001082"));
        assert!(validate_new_zealand_nhi("ABC4579"));
        assert!(!validate_new_zealand_nhi("ABC4578"));
        assert!(validate_orcid("0000-0002-1825-0097"));
        assert!(!validate_orcid("0000-0002-1825-0098"));
        assert!(validate_cms_mbi("1EG4TE5MK72"));
        assert!(!validate_cms_mbi("1SL4TE5MK72"));
        assert!(validate_us_vin("1M8GDM9AXKP042788"));
        assert!(!validate_us_vin("1M8GDM9A0KP042788"));
        assert!(validate_imei("356938035643809"));
        assert!(!validate_imei("356938035643808"));
        assert_eq!(run_validator("orcid", "0000-0002-1825-0097"), Some(true));
        assert_eq!(run_validator("unknown_id", "123"), None);
    }
}
