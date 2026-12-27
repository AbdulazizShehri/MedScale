use std::process::Command;

#[test]
fn arabic_fields_are_masked_without_losing_measurements() {
    for (name, phone, date) in [
        ("نورة سالم القحطاني", "٠٥٥٠٠٠٠٠٠٠", "١٤٤٧/٠٦/١٢هـ"),
        ("علي عمر سالم", "+۹۶۶ ۵۵ ۰۰۰ ۰۰۰۰", "۱۲/۰۶/۱۴۴۷"),
        ("اسم تجريبي", "0550000000", "1447/06/12"),
    ] {
        let input = format!(
            "المريضة: {name}، الجوال: {phone}، تاريخ: {date}، النبض ٨٨، الضغط ١٣٠/٨٥، metformin 500 mg، HbA1c 7.2%"
        );
        let r = Command::new(env!("CARGO_BIN_EXE_medscale"))
            .args([
                "privacy",
                "deidentify-text",
                "--policy",
                "saudi_pdpl",
                "--text",
                &input,
                "--json",
            ])
            .output()
            .unwrap();
        assert!(r.status.success());
        let doc: serde_json::Value = serde_json::from_slice(&r.stdout).unwrap();
        assert_eq!(doc["receipt_verified"], true);
        let text = doc["redacted_text"].as_str().unwrap();
        for field in name.split_whitespace().chain([phone, date]) {
            assert!(!text.contains(field), "{text}");
        }
        for field in ["٨٨", "١٣٠/٨٥", "500 mg", "7.2%"] {
            assert!(text.contains(field), "{text}");
        }
    }
}
