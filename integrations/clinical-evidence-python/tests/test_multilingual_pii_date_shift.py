# SPDX-License-Identifier: Apache-2.0
"""Unit tests for multilingual synthetic PII validation, digit normalization, and date parsing."""

from __future__ import annotations

import pytest

from medscale_clinical.core.locale_formats import ParsedDate, date_order_for_locale, parse_date
from medscale_clinical.core.pii_i18n import (
    normalize_arabic_indic_digits,
    normalize_bengali_assamese_digits,
    normalize_devanagari_digits,
    normalize_gujarati_digits,
    normalize_gurmukhi_digits,
    normalize_kannada_digits,
    normalize_malayalam_digits,
    normalize_odia_digits,
    normalize_tamil_digits,
    validate_belgian_rrn,
    validate_chinese_bank_card,
    validate_chinese_mobile_number,
    validate_chinese_passport,
    validate_egyptian_national_id,
    validate_moroccan_cin,
    validate_swiss_ahv,
    validate_za_id_number,
)


class TestMultilingualDigitNormalization:
    """Verify length-preserving, offset-aligned digit normalization across Indic and Arabic scripts."""

    def test_normalize_devanagari_digits(self) -> None:
        assert normalize_devanagari_digits("रोगी क्रमांक १२३४५६") == "रोगी क्रमांक 123456"
        assert normalize_devanagari_digits("०१२३४५६७८९") == "0123456789"

    def test_normalize_arabic_indic_digits(self) -> None:
        assert normalize_arabic_indic_digits("رقم الهوية ٠١٢٣٤٥٦٧٨٩") == "رقم الهوية 0123456789"
        assert normalize_arabic_indic_digits("۰۱۲۳۴۵۶۷۸۹") == "0123456789"

    def test_normalize_bengali_assamese_digits(self) -> None:
        assert normalize_bengali_assamese_digits("রোগী নম্বর ১২৩৪৫৬") == "রোগী নম্বর 123456"

    def test_normalize_gujarati_digits(self) -> None:
        assert normalize_gujarati_digits("દર્દી નંબર ૧૨૩૪૫૬") == "દર્દી નંબર 123456"

    def test_normalize_odia_digits(self) -> None:
        assert normalize_odia_digits("ରୋଗୀ ନମ୍ବର ୧୨୩୪୫୬") == "ରୋଗୀ ନମ୍ବର 123456"

    def test_normalize_tamil_digits(self) -> None:
        assert normalize_tamil_digits("நோயாளர் எண் ௧௨௩௪௫௬") == "நோயாளர் எண் 123456"

    def test_normalize_kannada_digits(self) -> None:
        assert normalize_kannada_digits("ರೋಗಿ ಸಂಖ್ಯೆ ೧೨೩೪೫೬") == "ರೋಗಿ ಸಂಖ್ಯೆ 123456"

    def test_normalize_malayalam_digits(self) -> None:
        assert normalize_malayalam_digits("രോഗി നമ്പർ ൧൨൩൪൫൬") == "രോഗി നമ്പർ 123456"

    def test_normalize_gurmukhi_digits(self) -> None:
        assert normalize_gurmukhi_digits("ਮਰੀਜ਼ ਨੰਬਰ ੧੨੩੪੫੬") == "ਮਰੀਜ਼ ਨੰਬਰ 123456"

    def test_normalization_invalid_type_raises_type_error(self) -> None:
        with pytest.raises(TypeError, match="must be a string"):
            normalize_devanagari_digits(12345)  # type: ignore[arg-type]


class TestMultilingualPIIValidators:
    """Verify synthetic, non-patient identifier structure validation."""

    def test_validate_egyptian_national_id(self) -> None:
        assert validate_egyptian_national_id("29001010101234") is True
        assert validate_egyptian_national_id("٢٩٠٠١٠١٠١٠١٢٣٤") is True
        assert validate_egyptian_national_id("29002310101234") is False
        assert validate_egyptian_national_id("invalid") is False

    def test_validate_moroccan_cin(self) -> None:
        assert validate_moroccan_cin("A123456") is True
        assert validate_moroccan_cin("AB12345") is True
        assert validate_moroccan_cin("123456") is False

    def test_validate_chinese_identifiers(self) -> None:
        assert validate_chinese_mobile_number("+86 13800138000") is True
        assert validate_chinese_mobile_number("13800138000") is True
        assert validate_chinese_mobile_number("12000000000") is False

        assert validate_chinese_passport("E12345678") is True
        assert validate_chinese_passport("G87654321") is True
        assert validate_chinese_passport("X123") is False

    def test_validate_za_id_number(self) -> None:
        assert validate_za_id_number("9001015009087") is False
        assert validate_za_id_number("invalid") is False

    def test_validate_belgian_rrn(self) -> None:
        assert validate_belgian_rrn("90010112345") is False
        assert validate_belgian_rrn("short") is False

    def test_validate_swiss_ahv(self) -> None:
        assert validate_swiss_ahv("756.1234.5678.97") is True
        assert validate_swiss_ahv("invalid") is False


class TestDateParsingAndLocaleOrder:
    """Verify deterministic locale date order resolution and parsing edge cases."""

    def test_date_order_for_locale(self) -> None:
        assert date_order_for_locale("en_US") == "mdy"
        assert date_order_for_locale("en_GB") == "dmy"
        assert date_order_for_locale("ja_JP") == "ymd"

    def test_parse_date_formats(self) -> None:
        parsed = parse_date("2026-12-18")
        assert parsed == (2026, 12, 18)

        parsed_fr = parse_date("18/12/2026", lang="fr")
        assert parsed_fr is not None
        assert parsed_fr.normalized == (2026, 12, 18)

        assert parse_date("invalid-date") == ParsedDate(year=None, month=None, day=None, reason="unrecognized_date")
