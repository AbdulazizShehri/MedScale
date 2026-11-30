//! Embeds `integrations/medscale-skills` (`packs/manifest.json` and `SKILL.md`
//! files) as read-only fallback bytes so standalone CLI archives and installed
//! Desktop packages expose all governed skills outside a git checkout.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn emit_rerun(path: &Path) {
    println!("cargo:rerun-if-changed={}", path.display());
}

fn is_valid_slug(slug: &str) -> bool {
    let bytes = slug.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= 80
        && matches!(bytes[0], b'a'..=b'z' | b'0'..=b'9')
        && bytes
            .iter()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-'))
}

fn main() {
    let manifest_dir =
        PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let skills_root = manifest_dir
        .join("..")
        .join("..")
        .join("integrations")
        .join("medscale-skills");
    assert!(
        !fs::symlink_metadata(&skills_root)
            .expect("stat integrations/medscale-skills")
            .file_type()
            .is_symlink(),
        "refusing symlinked integrations/medscale-skills"
    );
    let canon_root =
        fs::canonicalize(&skills_root).expect("canonicalize integrations/medscale-skills");
    let manifest_path = canon_root.join("packs").join("manifest.json");
    assert!(
        !fs::symlink_metadata(canon_root.join("packs"))
            .expect("stat packs")
            .file_type()
            .is_symlink(),
        "refusing symlinked packs dir"
    );
    assert!(
        !fs::symlink_metadata(&manifest_path)
            .expect("stat manifest.json")
            .file_type()
            .is_symlink()
            && manifest_path.is_file(),
        "invalid skills manifest at {}",
        manifest_path.display()
    );
    emit_rerun(&canon_root);
    emit_rerun(&canon_root.join("packs"));
    emit_rerun(&manifest_path);

    let mut slugs: Vec<(String, PathBuf)> = Vec::new();
    for entry in fs::read_dir(&canon_root).expect("read integrations/medscale-skills") {
        let entry = entry.expect("dir entry");
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == "packs" || name.starts_with('.') {
            continue;
        }
        let dir_meta = fs::symlink_metadata(entry.path()).expect("stat skill dir");
        if dir_meta.file_type().is_symlink() || !dir_meta.is_dir() {
            continue;
        }
        assert!(
            is_valid_slug(&name),
            "invalid skill directory slug `{name}`"
        );
        let skill_md = entry.path().join("SKILL.md");
        if let Ok(md_meta) = fs::symlink_metadata(&skill_md) {
            assert!(
                !md_meta.file_type().is_symlink() && md_meta.is_file(),
                "refusing symlinked SKILL.md for `{name}`"
            );
            let canon_md = fs::canonicalize(&skill_md).expect("canonicalize SKILL.md");
            emit_rerun(&canon_md);
            slugs.push((name, canon_md));
        }
    }
    slugs.sort_by(|a, b| a.0.cmp(&b.0));

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    let mut generated = String::new();
    generated.push_str(&format!(
        "pub static BUNDLED_MANIFEST_JSON: &[u8] = include_bytes!({:?});\n",
        manifest_path.to_string_lossy().into_owned()
    ));
    generated.push_str("pub static BUNDLED_SKILLS: &[(&str, &[u8])] = &[\n");
    for (slug, md_path) in &slugs {
        generated.push_str(&format!(
            "    ({:?}, include_bytes!({:?})),\n",
            slug,
            md_path.to_string_lossy().into_owned()
        ));
    }
    generated.push_str("];\n");

    fs::write(out_dir.join("bundled_skills.rs"), generated).expect("write bundled_skills.rs");
}
