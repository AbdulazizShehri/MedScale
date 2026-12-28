//! Additional high-confidence fields for the Saudi masking preset.
//! All offsets refer to Unicode scalars in the original, unmodified note.
use super::{DetectedSpanV4, normalize_arabic_indic_digits};

fn arabic(c: char) -> bool {
    matches!(c, 'ء'..='غ' | 'ـ'..='ٟ' | 'ٱ'..='ۓ')
}

fn name_end(s: &[char], mut i: usize) -> Option<usize> {
    let mut end = None;
    for _ in 0..6 {
        let start = i;
        while i < s.len() && arabic(s[i]) {
            i += 1;
        }
        if i - start < 2 || i - start > 32 {
            break;
        }
        let word: String = s[start..i].iter().collect();
        if matches!(
            word.as_str(),
            "النبض"
                | "نبض"
                | "الضغط"
                | "ضغط"
                | "الجرعة"
                | "جرعة"
                | "بتاريخ"
                | "تاريخ"
                | "الهاتف"
                | "الجوال"
                | "راجع"
                | "راجعت"
                | "لديه"
                | "لديها"
                | "يتناول"
                | "تتناول"
                | "يعاني"
                | "تعاني"
                | "من"
                | "في"
                | "سكر"
                | "السكر"
                | "أخذ"
                | "أخذت"
        ) {
            break;
        }
        end = Some(i);
        while matches!(s.get(i), Some(' ' | '\t')) {
            i += 1;
        }
    }
    end
}

fn date_len(s: &[char]) -> Option<usize> {
    let mut parts = [0_u32; 3];
    let mut lengths = [0; 3];
    let mut i = 0;
    let mut sep = None;
    for k in 0..3 {
        while let Some(d) = s.get(i).and_then(|c| c.to_digit(10)) {
            if lengths[k] == 4 {
                return None;
            }
            lengths[k] += 1;
            parts[k] = parts[k] * 10 + d;
            i += 1;
        }
        if k < 2 {
            let c = *s.get(i)?;
            if !matches!(c, '/' | '-' | '.') || sep.is_some_and(|x| x != c) {
                return None;
            }
            sep = Some(c);
            i += 1;
        }
    }
    let (year, day) = match lengths {
        [4, 1..=2, 1..=2] => (parts[0], parts[2]),
        [1..=2, 1..=2, 4] => (parts[2], parts[0]),
        _ => return None,
    };
    if !(1300..=2199).contains(&year) || !(1..=12).contains(&parts[1]) || !(1..=31).contains(&day) {
        return None;
    }
    if s.get(i) == Some(&'ه') {
        i += 1;
        if s.get(i) == Some(&'ـ') {
            i += 1;
        }
    }
    Some(i)
}

fn mobile_len(s: &[char]) -> Option<usize> {
    let prefix = if s.starts_with(&['0', '5']) {
        2
    } else if s.starts_with(&['+', '9', '6', '6']) {
        4
    } else if s.starts_with(&['9', '6', '6']) {
        3
    } else {
        return None;
    };
    let mut i = prefix;
    for k in 0..if prefix == 2 { 8 } else { 9 } {
        if matches!(s.get(i), Some(' ' | '-')) {
            i += 1;
        }
        if !s.get(i)?.is_ascii_digit() || (prefix != 2 && k == 0 && s[i] != '5') {
            return None;
        }
        i += 1;
    }
    Some(i)
}

pub(super) fn add(text: &str, out: &mut Vec<DetectedSpanV4>) {
    let original: Vec<_> = text.chars().collect();
    let s: Vec<_> = normalize_arabic_indic_digits(text).chars().collect();
    let mut emit = |label: &str, start: usize, end: usize| {
        out.push(DetectedSpanV4 {
            label: label.to_owned(),
            start,
            end,
            text: original[start..end].iter().collect(),
            source: "saudi_fields_v1".to_owned(),
        });
    };
    for (i, c) in s.iter().enumerate() {
        if i > 0 && (s[i - 1].is_alphanumeric() || s[i - 1] == '+') {
            continue;
        }
        if c.is_ascii_digit() || *c == '+' {
            for (label, len) in [("PHONE", mobile_len(&s[i..])), ("DATE", date_len(&s[i..]))] {
                if let Some(n) = len
                    && !s.get(i + n).is_some_and(|x| x.is_alphanumeric())
                {
                    emit(label, i, i + n);
                }
            }
        }
    }
    for tag in [
        "المريضة",
        "المريض",
        "الاسم",
        "Patient",
        "Name",
        "patient",
        "name",
    ] {
        let t: Vec<_> = tag.chars().collect();
        for (i, _) in s.iter().enumerate().filter(|(_, c)| **c == t[0]) {
            if (i > 0 && s[i - 1].is_alphanumeric()) || !s[i..].starts_with(&t) {
                continue;
            }
            let mut j = i + t.len();
            while matches!(s.get(j), Some(' ' | '\t')) {
                j += 1;
            }
            if !matches!(s.get(j), Some(':' | '：')) {
                continue;
            }
            j += 1;
            while matches!(s.get(j), Some(' ' | '\t')) {
                j += 1;
            }
            if let Some(end) = name_end(&s, j) {
                emit("PERSON", j, end);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_clinical_measurement_is_a_contact_field() {
        let mut hits = Vec::new();
        add(
            "المريض: النبض ٨٨، الضغط ١٣٠/٨٥، الجرعة ٥٠٠ ملغ، HbA1c 7.2%",
            &mut hits,
        );
        assert!(hits.is_empty());
    }

    #[test]
    fn original_scalar_ranges_survive_digit_folding() {
        let text = "📝 اسم المريضة: مريم سالم، +۹۶۶ ۵۵ ۰۰۰ ۰۰۰۰، ١٤٤٧/٦/١٢هـ";
        let mut hits = Vec::new();
        add(text, &mut hits);
        assert_eq!(hits.len(), 3);
        let chars: Vec<_> = text.chars().collect();
        for hit in hits {
            assert_eq!(
                hit.text,
                chars[hit.start..hit.end].iter().collect::<String>()
            );
        }
    }
}
