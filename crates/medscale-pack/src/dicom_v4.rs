//! MedScale v4 native pure-Rust DICOM Part 10 parser & PS3.15
//! Basic Application Level Confidentiality Profile de-identifier
//! (header tags, HMAC `2.25.<u128>` UID remap, uncompressed pixel blackout,
//! Structured Report redaction & residual verification).

use std::collections::BTreeSet;
use std::io::Write;

use flate2::Compression;
use flate2::write::DeflateEncoder;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::multimodal_v4::{
    MultimodalError, MultimodalErrorKind, inflate_raw_deflate, sha256_prefixed,
};

const MAX_DICOM_BYTES: usize = 32 * 1024 * 1024;
const MAX_DICOM_ELEMENTS: usize = 50_000;
const MAX_SQ_DEPTH: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct DicomTag {
    pub group: u16,
    pub element: u16,
}

impl DicomTag {
    #[must_use]
    pub const fn new(group: u16, element: u16) -> Self {
        Self { group, element }
    }

    #[must_use]
    pub fn code(&self) -> String {
        format!("({:04X},{:04X})", self.group, self.element)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PixelBlackoutRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DicomDeidentifyOptions {
    pub uid_hmac_secret: String,
    pub date_shift_days: i64,
    #[serde(default)]
    pub blackout_rects: Vec<PixelBlackoutRect>,
    #[serde(default)]
    pub retain_safe_private_creators: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DicomDeidentifyReport {
    pub transfer_syntax_uid: String,
    pub explicit_vr_dataset: bool,
    pub tags_scrubbed: Vec<String>,
    pub uids_remapped: usize,
    pub sr_items_scrubbed: usize,
    #[serde(default)]
    pub waveform_items_scrubbed: usize,
    pub blackout_regions_applied: usize,
    #[serde(default)]
    pub safe_private_tags_retained: usize,
    #[serde(default)]
    pub burned_in_annotation_cleared: bool,
    pub residual_clean: bool,
    pub input_sha256: String,
    pub output_sha256: String,
    pub scrubbed_bytes: Vec<u8>,
}

pub(crate) fn hmac_sha256(key: &[u8], msg: &[u8]) -> [u8; 32] {
    let mut key_block = [0u8; 64];
    if key.len() > 64 {
        let digest = Sha256::digest(key);
        key_block[..32].copy_from_slice(&digest);
    } else {
        key_block[..key.len()].copy_from_slice(key);
    }
    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5Cu8; 64];
    for i in 0..64 {
        ipad[i] ^= key_block[i];
        opad[i] ^= key_block[i];
    }
    let mut inner = Sha256::new();
    inner.update(ipad);
    inner.update(msg);
    let inner_digest = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(opad);
    outer.update(inner_digest);
    let out = outer.finalize();
    let mut res = [0u8; 32];
    res.copy_from_slice(&out);
    res
}

/// Maps any DICOM UID deterministically into `2.25.<u128>` (PS3.5 / RFC 9562 derived UUID-as-OID).
#[must_use]
pub fn remap_dicom_uid(secret: &[u8], original_uid: &str) -> String {
    let mac = hmac_sha256(
        secret,
        original_uid.trim_end_matches(['\0', ' ']).as_bytes(),
    );
    let mut bytes = [0u8; 16];
    bytes.copy_from_slice(&mac[..16]);
    let val = u128::from_be_bytes(bytes);
    format!("2.25.{val}")
}

fn is_long_explicit_vr(vr: [u8; 2]) -> bool {
    matches!(
        &vr,
        b"OB" | b"OD" | b"OF" | b"OL" | b"OW" | b"SQ" | b"UC" | b"UN" | b"UR" | b"UT"
    )
}

#[derive(Debug, Clone)]
struct Element {
    tag: DicomTag,
    vr: Option<[u8; 2]>,
    value: ElementValue,
}

#[derive(Debug, Clone)]
enum ElementValue {
    Bytes(Vec<u8>),
    Sequence(Vec<Vec<Element>>),
    Encapsulated(Vec<u8>),
}

fn read_u16_end(b: &[u8], pos: usize, big_endian: bool) -> Option<u16> {
    let s = b.get(pos..pos + 2)?;
    Some(if big_endian {
        u16::from_be_bytes([s[0], s[1]])
    } else {
        u16::from_le_bytes([s[0], s[1]])
    })
}

fn read_u32_end(b: &[u8], pos: usize, big_endian: bool) -> Option<u32> {
    let s = b.get(pos..pos + 4)?;
    Some(if big_endian {
        u32::from_be_bytes([s[0], s[1], s[2], s[3]])
    } else {
        u32::from_le_bytes([s[0], s[1], s[2], s[3]])
    })
}

fn write_u16_end(out: &mut Vec<u8>, v: u16, big_endian: bool) {
    out.extend_from_slice(&if big_endian {
        v.to_be_bytes()
    } else {
        v.to_le_bytes()
    });
}

fn write_u32_end(out: &mut Vec<u8>, v: u32, big_endian: bool) {
    out.extend_from_slice(&if big_endian {
        v.to_be_bytes()
    } else {
        v.to_le_bytes()
    });
}

fn is_odd_private_tag(tag: DicomTag) -> bool {
    tag.group % 2 == 1 && tag.group > 0x0007
}

fn parse_encapsulated_fragments(
    data: &[u8],
    big_endian: bool,
) -> Result<(Vec<u8>, usize), MultimodalError> {
    let mut pos = 0usize;
    let mut fragments = Vec::new();
    while pos + 8 <= data.len() {
        let g = read_u16_end(data, pos, big_endian).unwrap_or(0);
        let e = read_u16_end(data, pos + 2, big_endian).unwrap_or(0);
        let len = read_u32_end(data, pos + 4, big_endian).unwrap_or(0);
        if g == 0xFFFE && e == 0xE0DD {
            return Ok((fragments, pos + 8));
        }
        if g != 0xFFFE || e != 0xE000 {
            return Err(MultimodalError::new(
                MultimodalErrorKind::MalformedDocument,
                "expected encapsulated fragment item (FFFE,E000)",
            ));
        }
        let item_end = pos.saturating_add(8).saturating_add(len as usize);
        if item_end > data.len() {
            return Err(MultimodalError::new(
                MultimodalErrorKind::MalformedDocument,
                "truncated encapsulated DICOM fragment",
            ));
        }
        fragments.extend_from_slice(&data[pos..item_end]);
        pos = item_end;
    }
    Err(MultimodalError::new(
        MultimodalErrorKind::MalformedDocument,
        "unterminated encapsulated DICOM element (missing FFFE,E0DD)",
    ))
}

fn parse_elements(
    data: &[u8],
    explicit_vr: bool,
    big_endian: bool,
    depth: usize,
    total_seen: &mut usize,
) -> Result<(Vec<Element>, usize), MultimodalError> {
    if depth > MAX_SQ_DEPTH {
        return Err(MultimodalError::new(
            MultimodalErrorKind::ArchiveBombOrTraversal,
            "DICOM sequence nesting limit exceeded",
        ));
    }
    let mut elems = Vec::new();
    let mut pos = 0usize;
    while pos + 8 <= data.len() {
        *total_seen += 1;
        if *total_seen > MAX_DICOM_ELEMENTS {
            return Err(MultimodalError::new(
                MultimodalErrorKind::InputTooLarge,
                "DICOM element limit exceeded",
            ));
        }
        let group = read_u16_end(data, pos, big_endian).unwrap_or(0);
        let element = read_u16_end(data, pos + 2, big_endian).unwrap_or(0);
        let tag = DicomTag::new(group, element);

        // Item Delimitation (FFFE,E00D) or Sequence Delimitation (FFFE,E0DD)
        if group == 0xFFFE && (element == 0xE00D || element == 0xE0DD) {
            pos += 8;
            return Ok((elems, pos));
        }

        // File meta (0002,xxxx) is always Explicit VR Little Endian.
        let use_explicit = explicit_vr || group == 0x0002;
        let elem_be = if group == 0x0002 { false } else { big_endian };
        let (vr, hdr_len, val_len) = if use_explicit && group != 0xFFFE {
            let vr_bytes = [
                *data.get(pos + 4).unwrap_or(&b' '),
                *data.get(pos + 5).unwrap_or(&b' '),
            ];
            if !vr_bytes[0].is_ascii_uppercase() || !vr_bytes[1].is_ascii_uppercase() {
                return Err(MultimodalError::new(
                    MultimodalErrorKind::MalformedDocument,
                    format!("invalid DICOM explicit VR at {}", tag.code()),
                ));
            }
            if is_long_explicit_vr(vr_bytes) {
                let len = read_u32_end(data, pos + 8, elem_be).ok_or_else(|| {
                    MultimodalError::new(
                        MultimodalErrorKind::MalformedDocument,
                        "truncated long VR",
                    )
                })?;
                (Some(vr_bytes), 12usize, len)
            } else {
                let len = read_u16_end(data, pos + 6, elem_be).ok_or_else(|| {
                    MultimodalError::new(
                        MultimodalErrorKind::MalformedDocument,
                        "truncated short VR",
                    )
                })?;
                (Some(vr_bytes), 8usize, u32::from(len))
            }
        } else {
            let len = read_u32_end(data, pos + 4, elem_be).ok_or_else(|| {
                MultimodalError::new(
                    MultimodalErrorKind::MalformedDocument,
                    "truncated implicit VR",
                )
            })?;
            (None, 8usize, len)
        };

        pos = pos.saturating_add(hdr_len);
        let is_sq = vr == Some(*b"SQ")
            || (!explicit_vr
                && ((val_len == 0xFFFF_FFFF && tag != DicomTag::new(0x7FE0, 0x0010))
                    || is_known_sq_tag(tag)));
        if is_sq {
            let (seq_items, consumed) = if val_len == 0xFFFF_FFFF {
                parse_sq_items(
                    &data[pos..],
                    explicit_vr,
                    big_endian,
                    depth,
                    true,
                    total_seen,
                )?
            } else {
                let end = pos.saturating_add(val_len as usize);
                if end > data.len() {
                    return Err(MultimodalError::new(
                        MultimodalErrorKind::MalformedDocument,
                        "truncated DICOM SQ payload",
                    ));
                }
                let (items, _) = parse_sq_items(
                    &data[pos..end],
                    explicit_vr,
                    big_endian,
                    depth,
                    false,
                    total_seen,
                )?;
                (items, val_len as usize)
            };
            pos += consumed;
            elems.push(Element {
                tag,
                vr,
                value: ElementValue::Sequence(seq_items),
            });
            continue;
        }

        if val_len == 0xFFFF_FFFF {
            let (frags, consumed) = parse_encapsulated_fragments(&data[pos..], elem_be)?;
            pos += consumed;
            elems.push(Element {
                tag,
                vr,
                value: ElementValue::Encapsulated(frags),
            });
            continue;
        }
        let end = pos.saturating_add(val_len as usize);
        if end > data.len() {
            return Err(MultimodalError::new(
                MultimodalErrorKind::MalformedDocument,
                format!("truncated DICOM tag {}", tag.code()),
            ));
        }
        elems.push(Element {
            tag,
            vr,
            value: ElementValue::Bytes(data[pos..end].to_vec()),
        });
        pos = end;
    }
    Ok((elems, pos))
}

fn parse_sq_items(
    data: &[u8],
    explicit_vr: bool,
    big_endian: bool,
    depth: usize,
    delimited: bool,
    total_seen: &mut usize,
) -> Result<(Vec<Vec<Element>>, usize), MultimodalError> {
    let mut items = Vec::new();
    let mut pos = 0usize;
    while pos + 8 <= data.len() {
        let g = read_u16_end(data, pos, big_endian).unwrap_or(0);
        let e = read_u16_end(data, pos + 2, big_endian).unwrap_or(0);
        let len = read_u32_end(data, pos + 4, big_endian).unwrap_or(0);
        if g == 0xFFFE && e == 0xE0DD {
            pos += 8;
            return Ok((items, pos));
        }
        if g != 0xFFFE || e != 0xE000 {
            return Err(MultimodalError::new(
                MultimodalErrorKind::MalformedDocument,
                "expected DICOM Item tag (FFFE,E000)",
            ));
        }
        pos += 8;
        if len == 0xFFFF_FFFF {
            let (item_elems, used) =
                parse_elements(&data[pos..], explicit_vr, big_endian, depth + 1, total_seen)?;
            items.push(item_elems);
            pos += used;
        } else {
            let end = pos.saturating_add(len as usize);
            if end > data.len() {
                return Err(MultimodalError::new(
                    MultimodalErrorKind::MalformedDocument,
                    "truncated DICOM SQ Item",
                ));
            }
            let (item_elems, _) = parse_elements(
                &data[pos..end],
                explicit_vr,
                big_endian,
                depth + 1,
                total_seen,
            )?;
            items.push(item_elems);
            pos = end;
        }
    }
    if delimited {
        return Err(MultimodalError::new(
            MultimodalErrorKind::MalformedDocument,
            "unterminated undefined-length DICOM SQ",
        ));
    }
    Ok((items, pos))
}

fn pad_dicom_bytes(mut bytes: Vec<u8>, pad: u8) -> Vec<u8> {
    if bytes.len() % 2 == 1 {
        bytes.push(pad);
    }
    bytes
}

fn write_elements(elems: &[Element], explicit_vr: bool, big_endian: bool, out: &mut Vec<u8>) {
    for el in elems {
        let elem_be = if el.tag.group == 0x0002 {
            false
        } else {
            big_endian
        };
        let use_explicit = explicit_vr || el.tag.group == 0x0002;
        if let ElementValue::Encapsulated(frags) = &el.value {
            write_u16_end(out, el.tag.group, elem_be);
            write_u16_end(out, el.tag.element, elem_be);
            if use_explicit {
                let vr = el.vr.unwrap_or(*b"OB");
                out.extend_from_slice(&vr);
                out.extend_from_slice(&[0, 0]);
            }
            write_u32_end(out, 0xFFFF_FFFF, elem_be);
            out.extend_from_slice(frags);
            write_u16_end(out, 0xFFFE, elem_be);
            write_u16_end(out, 0xE0DD, elem_be);
            write_u32_end(out, 0, elem_be);
            continue;
        }
        let mut payload = Vec::new();
        match &el.value {
            ElementValue::Bytes(b) => payload.extend_from_slice(b),
            ElementValue::Sequence(items) => {
                for item in items {
                    let mut item_bytes = Vec::new();
                    write_elements(item, explicit_vr, elem_be, &mut item_bytes);
                    write_u16_end(&mut payload, 0xFFFE, elem_be);
                    write_u16_end(&mut payload, 0xE000, elem_be);
                    write_u32_end(&mut payload, item_bytes.len() as u32, elem_be);
                    payload.extend_from_slice(&item_bytes);
                }
            }
            ElementValue::Encapsulated(_) => {}
        }
        write_u16_end(out, el.tag.group, elem_be);
        write_u16_end(out, el.tag.element, elem_be);
        if use_explicit {
            let mut vr = el.vr.unwrap_or(*b"UN");
            if !is_long_explicit_vr(vr) && payload.len() > usize::from(u16::MAX) {
                vr = *b"UN";
            }
            out.extend_from_slice(&vr);
            if is_long_explicit_vr(vr) {
                out.extend_from_slice(&[0, 0]);
                write_u32_end(out, payload.len() as u32, elem_be);
            } else {
                write_u16_end(out, payload.len() as u16, elem_be);
            }
        } else {
            write_u32_end(out, payload.len() as u32, elem_be);
        }
        out.extend_from_slice(&payload);
    }
}

fn shift_da_date(raw: &[u8], days: i64) -> Vec<u8> {
    if days == 0 {
        return Vec::new();
    }
    let s = String::from_utf8_lossy(raw);
    let trimmed = s.trim();
    if trimmed.len() == 8
        && trimmed.bytes().all(|b| b.is_ascii_digit())
        && let (Ok(y), Ok(m), Ok(d)) = (
            trimmed[0..4].parse::<i32>(),
            trimmed[4..6].parse::<u32>(),
            trimmed[6..8].parse::<u32>(),
        )
    {
        // Days since civil epoch (Howard Hinnant algorithm)
        let ord = civil_to_days(y, m, d) + days;
        let (sy, sm, sd) = days_to_civil(ord);
        return format!("{sy:04}{sm:02}{sd:02}").into_bytes();
    }
    Vec::new()
}

fn civil_to_days(y: i32, m: u32, d: u32) -> i64 {
    let y = i64::from(y) - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = i64::from(m);
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn days_to_civil(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let yr = y + if m <= 2 { 1 } else { 0 };
    (yr as i32, m as u32, d as u32)
}

fn is_known_sq_tag(tag: DicomTag) -> bool {
    matches!(
        (tag.group, tag.element),
        (0x0040, 0xA730)
            | (0x5400, 0x0100)
            | (0x003A, 0x0200)
            | (0x003A, 0x0208)
            | (0x0040, 0xB020)
            | (0x0008, 0x1110)
            | (0x0008, 0x1115)
            | (0x0008, 0x1120)
            | (0x0008, 0x1140)
            | (0x0040, 0x0275)
    )
}

fn is_ps315_remove_tag(tag: DicomTag) -> bool {
    matches!(
        (tag.group, tag.element),
        (0x0008, 0x0081)
            | (0x0008, 0x0082)
            | (0x0008, 0x0092)
            | (0x0008, 0x0094)
            | (0x0008, 0x0096)
            | (0x0008, 0x1040)
            | (0x0008, 0x1048)
            | (0x0008, 0x1050)
            | (0x0008, 0x1060)
            | (0x0008, 0x1070)
            | (0x0008, 0x1080)
            | (0x0010, 0x0032)
            | (0x0010, 0x1000)
            | (0x0010, 0x1001)
            | (0x0010, 0x1010)
            | (0x0010, 0x1040)
            | (0x0010, 0x1060)
            | (0x0010, 0x2154)
            | (0x0010, 0x21B0)
            | (0x0010, 0x4000)
            | (0x0018, 0x1000)
            | (0x0040, 0x0275)
    )
}

fn is_uid_remap_tag(tag: DicomTag) -> bool {
    matches!(
        (tag.group, tag.element),
        (0x0002, 0x0003)
            | (0x0008, 0x0018)
            | (0x0008, 0x1155)
            | (0x0020, 0x000D)
            | (0x0020, 0x000E)
            | (0x0020, 0x0052)
    )
}

fn shift_dicom_date_bytes(raw: &[u8], days: i64) -> Vec<u8> {
    let s = String::from_utf8_lossy(raw);
    let trimmed = s.trim();
    let bytes = trimmed.as_bytes();
    let date_prefix = if bytes.len() > 8 { &bytes[..8] } else { bytes };
    shift_da_date(date_prefix, days)
}

fn collect_allowed_private_blocks(
    elems: &[Element],
    allowed_creators_norm: &BTreeSet<String>,
) -> BTreeSet<(u16, u8)> {
    let mut allowed = BTreeSet::new();
    if allowed_creators_norm.is_empty() {
        return allowed;
    }
    for el in elems {
        if is_odd_private_tag(el.tag)
            && (0x0010..=0x00FF).contains(&el.tag.element)
            && let ElementValue::Bytes(b) = &el.value
        {
            let creator = String::from_utf8_lossy(b)
                .trim_matches(|c: char| c.is_whitespace() || c == '\0')
                .to_ascii_lowercase();
            if allowed_creators_norm.contains(&creator) {
                allowed.insert((el.tag.group, el.tag.element as u8));
            }
        }
    }
    allowed
}

fn is_allowed_private_element(tag: DicomTag, allowed_blocks: &BTreeSet<(u16, u8)>) -> bool {
    is_odd_private_tag(tag)
        && (((0x0010..=0x00FF).contains(&tag.element)
            && allowed_blocks.contains(&(tag.group, tag.element as u8)))
            || (tag.element >= 0x1000
                && allowed_blocks.contains(&(tag.group, (tag.element >> 8) as u8))))
}

pub fn deidentify_dicom_part10(
    dicom_bytes: &[u8],
    options: &DicomDeidentifyOptions,
    text_scrubber: &dyn Fn(&str) -> String,
) -> Result<DicomDeidentifyReport, MultimodalError> {
    if dicom_bytes.len() > MAX_DICOM_BYTES {
        return Err(MultimodalError::new(
            MultimodalErrorKind::InputTooLarge,
            "DICOM payload exceeds 32 MiB limit",
        ));
    }
    if dicom_bytes.len() < 136 || &dicom_bytes[128..132] != b"DICM" {
        return Err(MultimodalError::new(
            MultimodalErrorKind::MalformedDocument,
            "invalid DICOM Part 10 header (missing 128-byte preamble + 'DICM')",
        ));
    }

    let input_sha256 = sha256_prefixed(dicom_bytes);
    let mut total_seen = 0usize;
    let body = &dicom_bytes[132..];

    // Split Group 0002 (Explicit VR LE) from Group >= 0008.
    let mut meta_end = 0usize;
    while meta_end + 8 <= body.len() {
        let g = read_u16_end(body, meta_end, false).unwrap_or(0);
        if g != 0x0002 {
            break;
        }
        let vr = [body[meta_end + 4], body[meta_end + 5]];
        let (hdr, len) = if is_long_explicit_vr(vr) {
            let l = read_u32_end(body, meta_end + 8, false).unwrap_or(0) as usize;
            (12usize, l)
        } else {
            let l = read_u16_end(body, meta_end + 6, false).unwrap_or(0) as usize;
            (8usize, l)
        };
        meta_end = meta_end.saturating_add(hdr).saturating_add(len);
        if meta_end > body.len() {
            return Err(MultimodalError::new(
                MultimodalErrorKind::MalformedDocument,
                "truncated DICOM File Meta Information",
            ));
        }
    }

    let (mut meta_elems, _) = parse_elements(&body[..meta_end], true, false, 0, &mut total_seen)?;
    let transfer_syntax_uid = meta_elems
        .iter()
        .find(|e| e.tag == DicomTag::new(0x0002, 0x0010))
        .and_then(|e| match &e.value {
            ElementValue::Bytes(b) => Some(
                String::from_utf8_lossy(b)
                    .trim_end_matches(['\0', ' '])
                    .to_owned(),
            ),
            ElementValue::Sequence(_) | ElementValue::Encapsulated(_) => None,
        })
        .unwrap_or_else(|| "1.2.840.10008.1.2.1".to_owned());

    let explicit_vr_dataset = transfer_syntax_uid != "1.2.840.10008.1.2";
    let big_endian = transfer_syntax_uid == "1.2.840.10008.1.2.2";
    let is_deflated = transfer_syntax_uid == "1.2.840.10008.1.2.1.99";
    let is_uncompressed = matches!(
        transfer_syntax_uid.as_str(),
        "1.2.840.10008.1.2"
            | "1.2.840.10008.1.2.1"
            | "1.2.840.10008.1.2.2"
            | "1.2.840.10008.1.2.1.99"
    );

    let inflated_ds;
    let ds_bytes: &[u8] = if is_deflated {
        inflated_ds = inflate_raw_deflate(&body[meta_end..], MAX_DICOM_BYTES)?;
        &inflated_ds
    } else {
        &body[meta_end..]
    };
    let (mut ds_elems, _) = parse_elements(
        ds_bytes,
        explicit_vr_dataset,
        big_endian,
        0,
        &mut total_seen,
    )?;

    // Read pixel geometry BEFORE scrubbing for blackout rects.
    let mut rows = 0u32;
    let mut cols = 0u32;
    let mut bits_alloc = 8u16;
    let mut samples_per_pixel = 1u16;
    let mut planar_config = 0u16;
    for el in &ds_elems {
        if let ElementValue::Bytes(b) = &el.value {
            match (el.tag.group, el.tag.element) {
                (0x0028, 0x0006) if b.len() >= 2 => {
                    planar_config = read_u16_end(b, 0, big_endian).unwrap_or(0)
                }
                (0x0028, 0x0010) if b.len() >= 2 => {
                    rows = u32::from(read_u16_end(b, 0, big_endian).unwrap_or(0))
                }
                (0x0028, 0x0011) if b.len() >= 2 => {
                    cols = u32::from(read_u16_end(b, 0, big_endian).unwrap_or(0))
                }
                (0x0028, 0x0100) if b.len() >= 2 => {
                    bits_alloc = read_u16_end(b, 0, big_endian).unwrap_or(8)
                }
                (0x0028, 0x0002) if b.len() >= 2 => {
                    samples_per_pixel = read_u16_end(b, 0, big_endian).unwrap_or(1)
                }
                _ => {}
            }
        }
    }

    let mut tags_scrubbed = BTreeSet::new();
    let mut uids_remapped = 0usize;
    let mut sr_items_scrubbed = 0usize;
    let mut waveform_items_scrubbed = 0usize;
    let mut blackout_regions_applied = 0usize;
    let ephemeral_secret;
    let secret: &[u8] = if options.uid_hmac_secret.is_empty() {
        ephemeral_secret = medscale_keys::Zeroizing::new(medscale_keys::generate_key32());
        &*ephemeral_secret
    } else {
        options.uid_hmac_secret.as_bytes()
    };

    // Update meta elements (MediaStorageSOPInstanceUID).
    for el in &mut meta_elems {
        if is_uid_remap_tag(el.tag)
            && let ElementValue::Bytes(ref mut b) = el.value
        {
            let orig = String::from_utf8_lossy(b).into_owned();
            *b = pad_dicom_bytes(remap_dicom_uid(secret, &orig).into_bytes(), b'\0');
            uids_remapped += 1;
            tags_scrubbed.insert(el.tag.code());
        }
    }

    // Collect allowed PS3.15 Safe Private blocks `(odd_group, creator_block_u8)` whose creator
    // string (element 0010..=00FF) matches `options.retain_safe_private_creators`.
    let allowed_creators_norm: BTreeSet<String> = options
        .retain_safe_private_creators
        .iter()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect();
    let allowed_private_blocks = collect_allowed_private_blocks(&ds_elems, &allowed_creators_norm);
    let mut safe_private_tags_retained = 0usize;

    // Remove PS3.15 direct-drop tags and unwhitelisted odd-group private tags (Group % 2 == 1, > 0007).
    ds_elems.retain(|el| {
        let is_allowed_private = is_allowed_private_element(el.tag, &allowed_private_blocks);
        if is_ps315_remove_tag(el.tag) || (is_odd_private_tag(el.tag) && !is_allowed_private) {
            tags_scrubbed.insert(el.tag.code());
            false
        } else {
            if is_allowed_private {
                safe_private_tags_retained += 1;
            }
            true
        }
    });

    for el in &mut ds_elems {
        if is_uid_remap_tag(el.tag) {
            if let ElementValue::Bytes(ref mut b) = el.value {
                let orig = String::from_utf8_lossy(b).into_owned();
                *b = pad_dicom_bytes(remap_dicom_uid(secret, &orig).into_bytes(), b'\0');
                uids_remapped += 1;
                tags_scrubbed.insert(el.tag.code());
            }
            continue;
        }
        match (el.tag.group, el.tag.element) {
            (0x0010, 0x0010)
            | (0x0008, 0x0080)
            | (0x0008, 0x0090)
            | (0x0008, 0x1030)
            | (0x0040, 0xA123) => {
                el.value = ElementValue::Bytes(pad_dicom_bytes(b"ANONYMIZED".to_vec(), b' '));
                tags_scrubbed.insert(el.tag.code());
            }
            (0x0010, 0x0020) | (0x0008, 0x0050) => {
                if let ElementValue::Bytes(ref b) = el.value {
                    let orig = String::from_utf8_lossy(b);
                    let mac = hmac_sha256(secret, orig.trim().as_bytes());
                    let id = format!(
                        "ANON_{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}",
                        mac[0], mac[1], mac[2], mac[3], mac[4], mac[5]
                    );
                    el.value = ElementValue::Bytes(pad_dicom_bytes(id.into_bytes(), b' '));
                    tags_scrubbed.insert(el.tag.code());
                }
            }
            (0x0010, 0x0030)
            | (0x0008, 0x0020)
            | (0x0008, 0x0021)
            | (0x0008, 0x0022)
            | (0x0008, 0x0023)
            | (0x0008, 0x002A)
            | (0x0040, 0xA120)
            | (0x0040, 0xA121) => {
                if let ElementValue::Bytes(ref b) = el.value {
                    let shifted = shift_dicom_date_bytes(b, options.date_shift_days);
                    el.value = ElementValue::Bytes(pad_dicom_bytes(shifted, b' '));
                    tags_scrubbed.insert(el.tag.code());
                }
            }
            (0x0008, 0x0030)
            | (0x0008, 0x0031)
            | (0x0008, 0x0032)
            | (0x0008, 0x0033)
            | (0x0040, 0xA122) => {
                el.value = ElementValue::Bytes(Vec::new());
                tags_scrubbed.insert(el.tag.code());
            }
            (0x0040, 0xA160) | (0x0008, 0x0104) => {
                if let ElementValue::Bytes(ref mut b) = el.value {
                    let orig = String::from_utf8_lossy(b);
                    let trimmed = orig.trim_end_matches(&['\0', ' '][..]);
                    let clean = text_scrubber(trimmed);
                    *b = pad_dicom_bytes(clean.into_bytes(), b' ');
                    tags_scrubbed.insert(el.tag.code());
                }
            }
            (0x0040, 0xA730) => {
                if let ElementValue::Sequence(ref mut items) = el.value {
                    sr_items_scrubbed += scrub_sr_sequence(
                        items,
                        text_scrubber,
                        secret,
                        options.date_shift_days,
                        &allowed_creators_norm,
                        &mut tags_scrubbed,
                        &mut uids_remapped,
                        &mut safe_private_tags_retained,
                        0,
                    )?;
                }
            }
            (0x5400, 0x0100) => {
                if let ElementValue::Sequence(ref mut items) = el.value {
                    waveform_items_scrubbed += scrub_waveform_sequence(
                        items,
                        text_scrubber,
                        secret,
                        options.date_shift_days,
                        &allowed_creators_norm,
                        &mut tags_scrubbed,
                        &mut uids_remapped,
                        &mut safe_private_tags_retained,
                        0,
                    )?;
                }
            }
            _ if matches!(el.value, ElementValue::Sequence(_)) => {
                if let ElementValue::Sequence(ref mut items) = el.value {
                    scrub_generic_sequence(
                        items,
                        text_scrubber,
                        secret,
                        options.date_shift_days,
                        &allowed_creators_norm,
                        &mut tags_scrubbed,
                        &mut uids_remapped,
                        &mut safe_private_tags_retained,
                        0,
                    )?;
                }
            }
            (0x7FE0, 0x0010) if !options.blackout_rects.is_empty() => {
                if !is_uncompressed {
                    return Err(MultimodalError::new(
                        MultimodalErrorKind::EncryptedUnsupported,
                        "pixel blackout requires uncompressed transfer syntax",
                    ));
                }
                if planar_config != 0 {
                    return Err(MultimodalError::new(
                        MultimodalErrorKind::MalformedDocument,
                        "planar pixel configuration unsupported for blackout",
                    ));
                }
                if let ElementValue::Bytes(ref mut pixels) = el.value {
                    let blackout_before = blackout_regions_applied;
                    let bpp = usize::from(bits_alloc)
                        .div_ceil(8)
                        .max(1)
                        .saturating_mul(usize::from(samples_per_pixel).max(1));
                    let row_stride = (cols as usize).saturating_mul(bpp);
                    let frame_bytes = (rows as usize).saturating_mul(row_stride);
                    if frame_bytes > 0 && !pixels.is_empty() {
                        let num_frames = (pixels.len() / frame_bytes).max(1);
                        for rect in &options.blackout_rects {
                            let mut any_pixel_zeroed = false;
                            for frame in 0..num_frames {
                                let frame_base = frame.saturating_mul(frame_bytes);
                                if frame_base >= pixels.len() {
                                    break;
                                }
                                let avail_rows =
                                    pixels.len().saturating_sub(frame_base).div_ceil(row_stride);
                                let y_end = rect
                                    .y
                                    .saturating_add(rect.height)
                                    .min(rows)
                                    .min(avail_rows as u32);
                                let x_end = rect.x.saturating_add(rect.width).min(cols);
                                for y in rect.y..y_end {
                                    let row_start =
                                        frame_base.saturating_add(y as usize * row_stride);
                                    if row_start >= pixels.len() {
                                        break;
                                    }
                                    for x in rect.x..x_end {
                                        let off = row_start.saturating_add(x as usize * bpp);
                                        if let Some(end) = off.checked_add(bpp)
                                            && let Some(slice) = pixels.get_mut(off..end)
                                        {
                                            slice.fill(0);
                                            any_pixel_zeroed = true;
                                        }
                                    }
                                }
                            }
                            if any_pixel_zeroed {
                                blackout_regions_applied += 1;
                            }
                        }
                    }
                    if blackout_regions_applied > blackout_before {
                        tags_scrubbed.insert(el.tag.code());
                    }
                }
            }
            _ => {}
        }
    }

    // After pixel blackout, explicitly clear BurnedInAnnotation (0028,0301) -> "NO".
    let mut burned_in_annotation_cleared = false;
    if blackout_regions_applied > 0 {
        let tag = DicomTag::new(0x0028, 0x0301);
        if let Some(existing) = ds_elems.iter_mut().find(|e| e.tag == tag) {
            existing.vr = Some(*b"CS");
            existing.value = ElementValue::Bytes(b"NO".to_vec());
        } else {
            let pos = ds_elems
                .iter()
                .position(|e| (e.tag.group, e.tag.element) > (0x0028, 0x0301))
                .unwrap_or(ds_elems.len());
            ds_elems.insert(
                pos,
                Element {
                    tag,
                    vr: Some(*b"CS"),
                    value: ElementValue::Bytes(b"NO".to_vec()),
                },
            );
        }
        burned_in_annotation_cleared = true;
    }

    // Recompute GroupLength (0002,0000) cleanly if present.
    let meta_body = {
        let non_len: Vec<Element> = meta_elems
            .iter()
            .filter(|e| e.tag != DicomTag::new(0x0002, 0x0000))
            .cloned()
            .collect();
        let mut tmp = Vec::new();
        write_elements(&non_len, true, false, &mut tmp);
        let len_elem = Element {
            tag: DicomTag::new(0x0002, 0x0000),
            vr: Some(*b"UL"),
            value: ElementValue::Bytes((tmp.len() as u32).to_le_bytes().to_vec()),
        };
        let mut hdr_out = Vec::with_capacity(12 + tmp.len());
        write_elements(&[len_elem], true, false, &mut hdr_out);
        hdr_out.extend_from_slice(&tmp);
        hdr_out
    };

    let mut out = Vec::with_capacity(132 + meta_body.len() + 256);
    out.resize(128, 0);
    out.extend_from_slice(b"DICM");
    out.extend_from_slice(&meta_body);
    if is_deflated {
        let mut ds_plain = Vec::new();
        write_elements(&ds_elems, explicit_vr_dataset, big_endian, &mut ds_plain);
        let mut enc = DeflateEncoder::new(Vec::new(), Compression::default());
        enc.write_all(&ds_plain).map_err(|_| {
            MultimodalError::new(
                MultimodalErrorKind::MalformedDocument,
                "failed to deflate DICOM dataset",
            )
        })?;
        let ds_comp = enc.finish().map_err(|_| {
            MultimodalError::new(
                MultimodalErrorKind::MalformedDocument,
                "failed to finalize deflated DICOM dataset",
            )
        })?;
        out.extend_from_slice(&ds_comp);
    } else {
        write_elements(&ds_elems, explicit_vr_dataset, big_endian, &mut out);
    }

    let output_sha256 = sha256_prefixed(&out);
    let residual_clean = verify_dicom_residual(
        &out,
        explicit_vr_dataset,
        big_endian,
        is_deflated,
        &allowed_creators_norm,
    );

    Ok(DicomDeidentifyReport {
        transfer_syntax_uid,
        explicit_vr_dataset,
        tags_scrubbed: tags_scrubbed.into_iter().collect(),
        uids_remapped,
        sr_items_scrubbed,
        waveform_items_scrubbed,
        blackout_regions_applied,
        safe_private_tags_retained,
        burned_in_annotation_cleared,
        residual_clean,
        input_sha256,
        output_sha256,
        scrubbed_bytes: out,
    })
}

#[allow(clippy::too_many_arguments)]
fn scrub_sr_sequence(
    items: &mut [Vec<Element>],
    scrubber: &dyn Fn(&str) -> String,
    secret: &[u8],
    date_shift_days: i64,
    allowed_creators_norm: &BTreeSet<String>,
    scrubbed_tags: &mut BTreeSet<String>,
    uids_remapped: &mut usize,
    safe_private_tags_retained: &mut usize,
    depth: usize,
) -> Result<usize, MultimodalError> {
    if depth >= MAX_SQ_DEPTH {
        return Err(MultimodalError::new(
            MultimodalErrorKind::MalformedDocument,
            "DICOM sequence nesting exceeds maximum depth",
        ));
    }
    let mut count = 0usize;
    for item in items {
        let item_blocks = collect_allowed_private_blocks(item, allowed_creators_norm);
        retain_sequence_item_elements(
            item,
            &item_blocks,
            scrubbed_tags,
            safe_private_tags_retained,
        );
        for el in item {
            if el.tag == DicomTag::new(0x0040, 0xA730)
                && let ElementValue::Sequence(ref mut sub) = el.value
            {
                count += scrub_sr_sequence(
                    sub,
                    scrubber,
                    secret,
                    date_shift_days,
                    allowed_creators_norm,
                    scrubbed_tags,
                    uids_remapped,
                    safe_private_tags_retained,
                    depth + 1,
                )?;
                continue;
            }
            if matches!(el.value, ElementValue::Encapsulated(_)) {
                scrubbed_tags.insert(el.tag.code());
                continue;
            }
            let track_sr_count = matches!(
                (el.tag.group, el.tag.element),
                (0x0040, 0xA160) | (0x0040, 0xA123) | (0x0008, 0x1155)
            );
            if scrub_sequence_element(
                el,
                scrubber,
                secret,
                date_shift_days,
                allowed_creators_norm,
                scrubbed_tags,
                uids_remapped,
                safe_private_tags_retained,
                depth,
            )? && track_sr_count
            {
                count += 1;
            }
        }
    }
    Ok(count)
}

#[allow(clippy::too_many_arguments)]
fn scrub_waveform_sequence(
    items: &mut [Vec<Element>],
    scrubber: &dyn Fn(&str) -> String,
    secret: &[u8],
    date_shift_days: i64,
    allowed_creators_norm: &BTreeSet<String>,
    scrubbed_tags: &mut BTreeSet<String>,
    uids_remapped: &mut usize,
    safe_private_tags_retained: &mut usize,
    depth: usize,
) -> Result<usize, MultimodalError> {
    if depth >= MAX_SQ_DEPTH {
        return Err(MultimodalError::new(
            MultimodalErrorKind::MalformedDocument,
            "DICOM sequence nesting exceeds maximum depth",
        ));
    }
    let mut count = 0usize;
    for item in items {
        let item_blocks = collect_allowed_private_blocks(item, allowed_creators_norm);
        retain_sequence_item_elements(
            item,
            &item_blocks,
            scrubbed_tags,
            safe_private_tags_retained,
        );
        for el in item {
            if is_uid_remap_tag(el.tag) {
                if let ElementValue::Bytes(ref mut b) = el.value {
                    let orig = String::from_utf8_lossy(b).into_owned();
                    *b = pad_dicom_bytes(remap_dicom_uid(secret, &orig).into_bytes(), b'\0');
                    scrubbed_tags.insert(el.tag.code());
                    *uids_remapped += 1;
                    count += 1;
                }
                continue;
            }
            match (el.tag.group, el.tag.element) {
                // Keep raw binary sample data (5400,1010) untouched while scrubbing channel labels,
                // annotation free text (0040,A160), person names (0040,A123), IDs, and dates/times.
                (0x5400, 0x1010) => {}
                (0x003A, 0x0020) | (0x003A, 0x0203) | (0x0040, 0xA160) | (0x0008, 0x0104) => {
                    if let ElementValue::Bytes(ref mut b) = el.value {
                        let orig = String::from_utf8_lossy(b);
                        let trimmed = orig.trim_end_matches(&['\0', ' '][..]);
                        let clean = scrubber(trimmed);
                        if clean != trimmed {
                            *b = pad_dicom_bytes(clean.into_bytes(), b' ');
                            scrubbed_tags.insert(el.tag.code());
                            count += 1;
                        }
                    }
                }
                (0x0010, 0x0020) | (0x0008, 0x0050) => {
                    if let ElementValue::Bytes(ref b) = el.value {
                        let orig = String::from_utf8_lossy(b);
                        let mac = hmac_sha256(secret, orig.trim().as_bytes());
                        let id = format!(
                            "ANON_{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}",
                            mac[0], mac[1], mac[2], mac[3], mac[4], mac[5]
                        );
                        el.value = ElementValue::Bytes(pad_dicom_bytes(id.into_bytes(), b' '));
                        scrubbed_tags.insert(el.tag.code());
                        count += 1;
                    }
                }
                (0x0040, 0xA120)
                | (0x0040, 0xA121)
                | (0x0010, 0x0030)
                | (0x0008, 0x0020)
                | (0x0008, 0x0021)
                | (0x0008, 0x0022)
                | (0x0008, 0x0023)
                | (0x0008, 0x002A) => {
                    if let ElementValue::Bytes(ref b) = el.value {
                        let shifted = shift_dicom_date_bytes(b, date_shift_days);
                        el.value = ElementValue::Bytes(pad_dicom_bytes(shifted, b' '));
                        scrubbed_tags.insert(el.tag.code());
                        count += 1;
                    }
                }
                (0x0040, 0xA122)
                | (0x0008, 0x0030)
                | (0x0008, 0x0031)
                | (0x0008, 0x0032)
                | (0x0008, 0x0033) => {
                    el.value = ElementValue::Bytes(Vec::new());
                    scrubbed_tags.insert(el.tag.code());
                    count += 1;
                }
                (0x0040, 0xA123)
                | (0x0010, 0x0010)
                | (0x0008, 0x0080)
                | (0x0008, 0x0090)
                | (0x0008, 0x1030) => {
                    el.value = ElementValue::Bytes(pad_dicom_bytes(b"ANONYMIZED".to_vec(), b' '));
                    scrubbed_tags.insert(el.tag.code());
                    count += 1;
                }
                _ => {
                    if let ElementValue::Sequence(ref mut sub) = el.value {
                        count += scrub_waveform_sequence(
                            sub,
                            scrubber,
                            secret,
                            date_shift_days,
                            allowed_creators_norm,
                            scrubbed_tags,
                            uids_remapped,
                            safe_private_tags_retained,
                            depth + 1,
                        )?;
                    }
                }
            }
        }
    }
    Ok(count)
}

fn retain_sequence_item_elements(
    item: &mut Vec<Element>,
    allowed_private_blocks: &BTreeSet<(u16, u8)>,
    scrubbed_tags: &mut BTreeSet<String>,
    safe_private_tags_retained: &mut usize,
) {
    item.retain(|el| {
        let is_allowed_private = is_allowed_private_element(el.tag, allowed_private_blocks);
        if is_ps315_remove_tag(el.tag) || (is_odd_private_tag(el.tag) && !is_allowed_private) {
            scrubbed_tags.insert(el.tag.code());
            false
        } else {
            if is_allowed_private {
                *safe_private_tags_retained += 1;
            }
            true
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn scrub_sequence_element(
    el: &mut Element,
    scrubber: &dyn Fn(&str) -> String,
    secret: &[u8],
    date_shift_days: i64,
    allowed_creators_norm: &BTreeSet<String>,
    scrubbed_tags: &mut BTreeSet<String>,
    uids_remapped: &mut usize,
    safe_private_tags_retained: &mut usize,
    depth: usize,
) -> Result<bool, MultimodalError> {
    if is_uid_remap_tag(el.tag) || (el.tag.group == 0x0008 && el.tag.element == 0x1155) {
        if let ElementValue::Bytes(ref mut b) = el.value {
            let orig = String::from_utf8_lossy(b).into_owned();
            *b = pad_dicom_bytes(remap_dicom_uid(secret, &orig).into_bytes(), b'\0');
            scrubbed_tags.insert(el.tag.code());
            *uids_remapped += 1;
            return Ok(true);
        }
        return Ok(false);
    }
    match (el.tag.group, el.tag.element) {
        (0x0010, 0x0010)
        | (0x0008, 0x0080)
        | (0x0008, 0x0090)
        | (0x0008, 0x1030)
        | (0x0040, 0xA123) => {
            el.value = ElementValue::Bytes(pad_dicom_bytes(b"ANONYMIZED".to_vec(), b' '));
            scrubbed_tags.insert(el.tag.code());
            Ok(true)
        }
        (0x0010, 0x0020) | (0x0008, 0x0050) => {
            if let ElementValue::Bytes(ref b) = el.value {
                let orig = String::from_utf8_lossy(b);
                let mac = hmac_sha256(secret, orig.trim().as_bytes());
                let id = format!(
                    "ANON_{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}",
                    mac[0], mac[1], mac[2], mac[3], mac[4], mac[5]
                );
                el.value = ElementValue::Bytes(pad_dicom_bytes(id.into_bytes(), b' '));
                scrubbed_tags.insert(el.tag.code());
                return Ok(true);
            }
            Ok(false)
        }
        (0x0010, 0x0030)
        | (0x0008, 0x0020)
        | (0x0008, 0x0021)
        | (0x0008, 0x0022)
        | (0x0008, 0x0023)
        | (0x0008, 0x002A)
        | (0x0040, 0xA120)
        | (0x0040, 0xA121) => {
            if let ElementValue::Bytes(ref b) = el.value {
                let shifted = shift_dicom_date_bytes(b, date_shift_days);
                el.value = ElementValue::Bytes(pad_dicom_bytes(shifted, b' '));
                scrubbed_tags.insert(el.tag.code());
                return Ok(true);
            }
            Ok(false)
        }
        (0x0008, 0x0030)
        | (0x0008, 0x0031)
        | (0x0008, 0x0032)
        | (0x0008, 0x0033)
        | (0x0040, 0xA122) => {
            el.value = ElementValue::Bytes(Vec::new());
            scrubbed_tags.insert(el.tag.code());
            Ok(true)
        }
        (0x0040, 0xA160) | (0x0008, 0x0104) => {
            if let ElementValue::Bytes(ref mut b) = el.value {
                let orig = String::from_utf8_lossy(b);
                let trimmed = orig.trim_end_matches(&['\0', ' '][..]);
                let clean = scrubber(trimmed);
                *b = pad_dicom_bytes(clean.into_bytes(), b' ');
                scrubbed_tags.insert(el.tag.code());
                return Ok(true);
            }
            Ok(false)
        }
        _ => {
            if let ElementValue::Sequence(ref mut sub) = el.value {
                scrub_generic_sequence(
                    sub,
                    scrubber,
                    secret,
                    date_shift_days,
                    allowed_creators_norm,
                    scrubbed_tags,
                    uids_remapped,
                    safe_private_tags_retained,
                    depth + 1,
                )?;
            }
            Ok(false)
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn scrub_generic_sequence(
    items: &mut [Vec<Element>],
    scrubber: &dyn Fn(&str) -> String,
    secret: &[u8],
    date_shift_days: i64,
    allowed_creators_norm: &BTreeSet<String>,
    scrubbed_tags: &mut BTreeSet<String>,
    uids_remapped: &mut usize,
    safe_private_tags_retained: &mut usize,
    depth: usize,
) -> Result<(), MultimodalError> {
    if depth >= MAX_SQ_DEPTH {
        return Err(MultimodalError::new(
            MultimodalErrorKind::MalformedDocument,
            "DICOM sequence nesting exceeds maximum depth",
        ));
    }
    for item in items {
        let item_blocks = collect_allowed_private_blocks(item, allowed_creators_norm);
        retain_sequence_item_elements(
            item,
            &item_blocks,
            scrubbed_tags,
            safe_private_tags_retained,
        );
        for el in item {
            let _ = scrub_sequence_element(
                el,
                scrubber,
                secret,
                date_shift_days,
                allowed_creators_norm,
                scrubbed_tags,
                uids_remapped,
                safe_private_tags_retained,
                depth,
            )?;
        }
    }
    Ok(())
}

fn verify_dicom_residual(
    out_bytes: &[u8],
    explicit_vr: bool,
    big_endian: bool,
    is_deflated: bool,
    allowed_safe_private_creators: &BTreeSet<String>,
) -> bool {
    if out_bytes.len() < 136 || &out_bytes[128..132] != b"DICM" {
        return false;
    }
    let body = &out_bytes[132..];
    let mut meta_end = 0usize;
    while meta_end + 8 <= body.len() {
        let g = read_u16_end(body, meta_end, false).unwrap_or(0);
        if g != 0x0002 {
            break;
        }
        let vr = [body[meta_end + 4], body[meta_end + 5]];
        let (hdr, len) = if is_long_explicit_vr(vr) {
            (
                12usize,
                read_u32_end(body, meta_end + 8, false).unwrap_or(0) as usize,
            )
        } else {
            (
                8usize,
                read_u16_end(body, meta_end + 6, false).unwrap_or(0) as usize,
            )
        };
        meta_end = meta_end.saturating_add(hdr).saturating_add(len);
        if meta_end > body.len() {
            return false;
        }
    }
    let mut seen = 0usize;
    let inflated_ds;
    let ds_bytes: &[u8] = if is_deflated {
        let Ok(dec) = inflate_raw_deflate(&body[meta_end..], MAX_DICOM_BYTES) else {
            return false;
        };
        inflated_ds = dec;
        &inflated_ds
    } else {
        &body[meta_end..]
    };
    let Ok((elems, _)) = parse_elements(ds_bytes, explicit_vr, big_endian, 0, &mut seen) else {
        return false;
    };
    fn check_elems(elems: &[Element], allowed_creators: &BTreeSet<String>) -> bool {
        let allowed_blocks = collect_allowed_private_blocks(elems, allowed_creators);
        for el in elems {
            let is_allowed_private = is_allowed_private_element(el.tag, &allowed_blocks);
            if is_ps315_remove_tag(el.tag) || (is_odd_private_tag(el.tag) && !is_allowed_private) {
                return false;
            }
            if matches!(
                (el.tag.group, el.tag.element),
                (0x0010, 0x0010)
                    | (0x0008, 0x0080)
                    | (0x0008, 0x0090)
                    | (0x0008, 0x1030)
                    | (0x0040, 0xA123)
            ) && let ElementValue::Bytes(b) = &el.value
            {
                let s = String::from_utf8_lossy(b);
                if s.trim() != "ANONYMIZED" {
                    return false;
                }
            }
            if let ElementValue::Sequence(items) = &el.value {
                for item in items {
                    if !check_elems(item, allowed_creators) {
                        return false;
                    }
                }
            }
        }
        true
    }
    check_elems(&elems, allowed_safe_private_creators)
}
