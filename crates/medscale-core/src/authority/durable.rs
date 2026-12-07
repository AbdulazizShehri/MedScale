//! Persist / reload `InMemoryAuthorityStore` through vault metadata (Specs 016 / 035).

use medscale_contracts::envelopes::AuthorityError;
use medscale_contracts::objects::{
    ActionAuditRecord, AmendmentRecord, ClinicalAssertion, DerivedSourceArtifact, DigestSha256,
    EvaluationRecord, IdentityAssertion, IdentityMergeDecision, LossClass, MedicalTime,
    ObjectHeader, OpaqueId, Projection, Proposal, RepresentationKind, SourceRecord,
};
use medscale_storage::{
    AuthorityObjectRow, EncryptedVault, FsBlobStore, SourceMeta, SqliteMetaStore, SyntheticVault,
};
use serde::Serialize;
use serde_json::Value;

use super::store::{InMemoryAuthorityStore, StoredObject};

trait BlobBackend {
    fn put_bytes(&self, bytes: &[u8]) -> Result<DigestSha256, AuthorityError>;
    fn get_bytes(&self, digest: &DigestSha256) -> Result<Vec<u8>, AuthorityError>;
}

impl BlobBackend for FsBlobStore {
    fn put_bytes(&self, bytes: &[u8]) -> Result<DigestSha256, AuthorityError> {
        Ok(self
            .put_blob(bytes)
            .map_err(|_| AuthorityError::Unavailable {
                message: "blob write failed".to_owned(),
            })?
            .digest)
    }

    fn get_bytes(&self, digest: &DigestSha256) -> Result<Vec<u8>, AuthorityError> {
        self.get_blob(digest)
            .map_err(|_| AuthorityError::Unavailable {
                message: "blob read failed".to_owned(),
            })
    }
}

struct EncryptedBlobBackend<'a>(&'a EncryptedVault);

impl BlobBackend for EncryptedBlobBackend<'_> {
    fn put_bytes(&self, bytes: &[u8]) -> Result<DigestSha256, AuthorityError> {
        self.0
            .put_blob(bytes)
            .map_err(|_| AuthorityError::Unavailable {
                message: "sealed blob write failed".to_owned(),
            })
    }

    fn get_bytes(&self, digest: &DigestSha256) -> Result<Vec<u8>, AuthorityError> {
        use medscale_storage::{EncryptedVaultError, SealedBlobError};
        // Spec 109 Part B: only a real absence or a failed check is definitive.
        // Anything else is transient, and must not read as a damaged vault.
        self.0.get_blob(digest).map_err(|e| match e {
            EncryptedVaultError::Sealed(SealedBlobError::DigestMismatch) => {
                AuthorityError::DigestMismatch
            }
            EncryptedVaultError::Sealed(SealedBlobError::NotFound) => AuthorityError::Corrupt {
                message: "sealed blob missing".to_owned(),
            },
            EncryptedVaultError::Sealed(SealedBlobError::Crypto) => AuthorityError::Corrupt {
                message: "sealed blob failed authentication".to_owned(),
            },
            _ => AuthorityError::Unavailable {
                message: "sealed blob temporarily unavailable".to_owned(),
            },
        })
    }
}

#[cfg(test)]
mod blob_error_tests {
    use super::*;

    #[test]
    fn a_read_error_is_transient_and_only_absence_or_a_failed_check_is_damage() {
        let root = std::env::temp_dir().join(format!("medscale-109-blob-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let (vault, _) =
            EncryptedVault::create("v-109", &root, "passphrase-ok", "holder", None).unwrap();
        let backend = EncryptedBlobBackend(&vault);
        let digest = backend.put_bytes(b"synthetic").unwrap();
        let path = vault.sealed_blob_path(&digest);
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        assert!(matches!(
            backend.get_bytes(&digest),
            Err(AuthorityError::Unavailable { .. })
        ));
        std::fs::remove_dir(&path).unwrap();
        assert!(matches!(
            backend.get_bytes(&digest),
            Err(AuthorityError::Corrupt { .. })
        ));
        std::fs::write(&path, b"not a sealed blob").unwrap();
        assert!(matches!(
            backend.get_bytes(&digest),
            Err(AuthorityError::Corrupt { .. })
        ));
        drop(vault);
        std::fs::remove_dir_all(&root).unwrap();
    }
}

pub fn sync_store_to_vault(
    vault: &SyntheticVault,
    store: &InMemoryAuthorityStore,
) -> Result<(), AuthorityError> {
    sync_store_to_meta(&vault.meta, &vault.blobs, store)
}

pub fn load_store_from_vault(
    vault: &SyntheticVault,
    store: &mut InMemoryAuthorityStore,
) -> Result<(), AuthorityError> {
    load_store_from_meta(&vault.meta, &vault.blobs, store)?;
    if store.objects_raw().is_empty() {
        // Empty authority rows: reconstruct Source envelopes from sources + blobs (v1).
        reconstruct_sources_from_meta(vault, store)?;
    }
    Ok(())
}

/// Spec 035: persist authority graph into open EncryptedVault (SQLCipher meta + sealed blobs).
pub fn sync_store_to_encrypted(
    vault: &EncryptedVault,
    store: &InMemoryAuthorityStore,
) -> Result<(), AuthorityError> {
    sync_store_to_meta(&vault.meta, &EncryptedBlobBackend(vault), store)
}

/// Spec 035: reload authority graph from EncryptedVault.
pub fn load_store_from_encrypted(
    vault: &EncryptedVault,
    store: &mut InMemoryAuthorityStore,
) -> Result<(), AuthorityError> {
    load_store_from_meta(&vault.meta, &EncryptedBlobBackend(vault), store)
}

fn sync_store_to_meta(
    meta: &SqliteMetaStore,
    blobs: &impl BlobBackend,
    store: &InMemoryAuthorityStore,
) -> Result<(), AuthorityError> {
    let raw = store.objects_raw();
    let mut rows = Vec::with_capacity(raw.len());
    let mut sources = Vec::new();
    let next_seq = store.next_seq();
    for obj in raw.values() {
        match obj {
            StoredObject::Source(s) => {
                blobs.put_bytes(&s.bytes)?;
                sources.push(SourceMeta {
                    source_id: s.header.id.clone(),
                    realm_id: s.header.realm_id.clone(),
                    authority_scope_id: s.header.authority_scope_id.clone(),
                    digest: s.content_digest.clone(),
                    byte_length: s.bytes.len() as u64,
                    media_type: s.media_type.clone(),
                    visible: true,
                    resource_type: "authority_source".to_owned(),
                });
            }
            StoredObject::Derived(d) => {
                blobs.put_bytes(&d.bytes)?;
            }
            _ => {}
        }
        rows.push(to_row(obj, next_seq)?);
    }
    meta.replace_authority_snapshot_with_sources(&rows, &sources, next_seq)
        .map_err(|e| AuthorityError::InvalidArgument {
            message: e.to_string(),
        })?;
    store.mark_clean();
    Ok(())
}

/// A row that won't decode is damage. The default is transient (Spec 109 I3).
fn load_error(e: medscale_storage::MetaError) -> AuthorityError {
    match e {
        medscale_storage::MetaError::CorruptObjectBody(message) => {
            AuthorityError::Corrupt { message }
        }
        other => AuthorityError::Unavailable {
            message: other.to_string(),
        },
    }
}

fn load_store_from_meta(
    meta: &SqliteMetaStore,
    blobs: &impl BlobBackend,
    store: &mut InMemoryAuthorityStore,
) -> Result<(), AuthorityError> {
    store.clear();
    let next_seq = meta.get_next_seq().map_err(load_error)?;
    store.set_next_seq(next_seq);
    let rows = meta.list_authority_objects().map_err(load_error)?;
    for row in rows {
        let obj = from_row(&row, blobs)?;
        store.insert(obj);
    }
    store.mark_clean();
    Ok(())
}

fn reconstruct_sources_from_meta(
    vault: &SyntheticVault,
    store: &mut InMemoryAuthorityStore,
) -> Result<(), AuthorityError> {
    let sources = vault
        .meta
        .list_sources()
        .map_err(|e| AuthorityError::InvalidArgument {
            message: e.to_string(),
        })?;
    let mut max_seq = store.next_seq();
    for meta in sources {
        let bytes =
            vault
                .blobs
                .get_blob(&meta.digest)
                .map_err(|e| AuthorityError::InvalidArgument {
                    message: format!("content missing for {}: {e}", meta.source_id.as_str()),
                })?;
        if DigestSha256::of(&bytes) != meta.digest {
            return Err(AuthorityError::DigestMismatch);
        }
        store.insert(StoredObject::Source(SourceRecord {
            header: medscale_contracts::objects::ObjectHeader {
                id: meta.source_id.clone(),
                schema_version: medscale_contracts::AUTHORITY_SCHEMA_VERSION,
                realm_id: meta.realm_id.clone(),
                authority_scope_id: meta.authority_scope_id.clone(),
            },
            bytes,
            content_digest: meta.digest,
            media_type: meta.media_type,
            acquired_at: None,
            provenance_note: Some(format!("reconstructed-from-sources:{}", meta.resource_type)),
        }));
        max_seq = max_seq.max(estimate_seq(meta.source_id.as_str()));
    }
    if max_seq > store.next_seq() {
        store.set_next_seq(max_seq);
    }
    // Persist reconstructed authority snapshot for v1 synthetic vaults.
    sync_store_to_vault(vault, store)?;
    Ok(())
}

fn estimate_seq(id: &str) -> u64 {
    id.rsplit('-')
        .next()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
}

#[derive(Serialize)]
struct SourceRecordMetaView<'a> {
    header: &'a ObjectHeader,
    bytes: &'a [u8],
    content_digest: &'a DigestSha256,
    media_type: &'a str,
    acquired_at: &'a Option<MedicalTime>,
    provenance_note: &'a Option<String>,
}

#[derive(Serialize)]
struct DerivedSourceArtifactMetaView<'a> {
    header: &'a ObjectHeader,
    source_id: &'a OpaqueId,
    transform_id: &'a str,
    transform_version: &'a str,
    loss_class: &'a LossClass,
    representation: &'a RepresentationKind,
    bytes: &'a [u8],
    content_digest: &'a DigestSha256,
    parent_span_map_ref: &'a Option<OpaqueId>,
}

fn serialize_body<T: Serialize>(value: &T) -> Result<String, AuthorityError> {
    serde_json::to_string(value).map_err(|e| AuthorityError::InvalidArgument {
        message: e.to_string(),
    })
}

fn to_row(obj: &StoredObject, updated_seq: u64) -> Result<AuthorityObjectRow, AuthorityError> {
    let (class, realm, scope, id, digest, body_json) = match obj {
        StoredObject::Source(s) => {
            let meta = SourceRecordMetaView {
                header: &s.header,
                bytes: &[],
                content_digest: &s.content_digest,
                media_type: &s.media_type,
                acquired_at: &s.acquired_at,
                provenance_note: &s.provenance_note,
            };
            (
                "source".to_owned(),
                s.header.realm_id.as_opaque().as_str().to_owned(),
                s.header.authority_scope_id.as_opaque().as_str().to_owned(),
                s.header.id.as_str().to_owned(),
                Some(s.content_digest.to_hex()),
                serialize_body(&meta)?,
            )
        }
        StoredObject::Derived(d) => {
            let meta = DerivedSourceArtifactMetaView {
                header: &d.header,
                source_id: &d.source_id,
                transform_id: &d.transform_id,
                transform_version: &d.transform_version,
                loss_class: &d.loss_class,
                representation: &d.representation,
                bytes: &[],
                content_digest: &d.content_digest,
                parent_span_map_ref: &d.parent_span_map_ref,
            };
            (
                "derived".to_owned(),
                d.header.realm_id.as_opaque().as_str().to_owned(),
                d.header.authority_scope_id.as_opaque().as_str().to_owned(),
                d.header.id.as_str().to_owned(),
                Some(d.content_digest.to_hex()),
                serialize_body(&meta)?,
            )
        }
        StoredObject::Proposal(p) => row_parts("proposal", p)?,
        StoredObject::Assertion(a) => row_parts("assertion", a)?,
        StoredObject::Audit(a) => row_parts("audit", a)?,
        StoredObject::Identity(a) => row_parts("identity", a)?,
        StoredObject::Merge(a) => row_parts("merge", a)?,
        StoredObject::Evaluation(e) => row_parts("evaluation", e)?,
        StoredObject::Projection(p) => row_parts("projection", p)?,
        StoredObject::Amendment(a) => row_parts("amendment", a)?,
    };
    Ok(AuthorityObjectRow {
        object_id: id,
        object_class: class,
        realm_id: realm,
        authority_scope_id: scope,
        content_digest_hex: digest,
        body_json,
        updated_seq,
    })
}

type RowParts = (String, String, String, String, Option<String>, String);

fn row_parts<T: serde::Serialize + HasHeader>(
    class: &'static str,
    value: &T,
) -> Result<RowParts, AuthorityError> {
    let body_json = serialize_body(value)?;
    let h = value.header_parts();
    Ok((class.to_owned(), h.0, h.1, h.2, None, body_json))
}

trait HasHeader {
    fn header_parts(&self) -> (String, String, String);
}

macro_rules! impl_header {
    ($t:ty) => {
        impl HasHeader for $t {
            fn header_parts(&self) -> (String, String, String) {
                (
                    self.header.realm_id.as_opaque().as_str().to_owned(),
                    self.header
                        .authority_scope_id
                        .as_opaque()
                        .as_str()
                        .to_owned(),
                    self.header.id.as_str().to_owned(),
                )
            }
        }
    };
}

impl_header!(Proposal);
impl_header!(ClinicalAssertion);
impl_header!(ActionAuditRecord);
impl_header!(IdentityAssertion);
impl_header!(IdentityMergeDecision);
impl_header!(EvaluationRecord);
impl_header!(Projection);
impl_header!(AmendmentRecord);

fn from_row(
    row: &AuthorityObjectRow,
    blobs: &impl BlobBackend,
) -> Result<StoredObject, AuthorityError> {
    let value: Value =
        serde_json::from_str(&row.body_json).map_err(|e| AuthorityError::Corrupt {
            message: format!("corrupt object body: {e}"),
        })?;
    match row.object_class.as_str() {
        "source" => {
            let mut source: SourceRecord =
                serde_json::from_value(value).map_err(|e| AuthorityError::Corrupt {
                    message: format!("corrupt source: {e}"),
                })?;
            let digest = source.content_digest.clone();
            let bytes = blobs.get_bytes(&digest)?;
            if DigestSha256::of(&bytes) != digest {
                return Err(AuthorityError::DigestMismatch);
            }
            source.bytes = bytes;
            Ok(StoredObject::Source(source))
        }
        "derived" => {
            let mut derived: DerivedSourceArtifact =
                serde_json::from_value(value).map_err(|e| AuthorityError::Corrupt {
                    message: format!("corrupt derived: {e}"),
                })?;
            let digest = derived.content_digest.clone();
            let bytes = blobs.get_bytes(&digest)?;
            if DigestSha256::of(&bytes) != digest {
                return Err(AuthorityError::DigestMismatch);
            }
            derived.bytes = bytes;
            Ok(StoredObject::Derived(derived))
        }
        "proposal" => Ok(StoredObject::Proposal(
            serde_json::from_value(value).map_err(|e| AuthorityError::Corrupt {
                message: e.to_string(),
            })?,
        )),
        "assertion" => Ok(StoredObject::Assertion(
            serde_json::from_value(value).map_err(|e| AuthorityError::Corrupt {
                message: e.to_string(),
            })?,
        )),
        "audit" => Ok(StoredObject::Audit(serde_json::from_value(value).map_err(
            |e| AuthorityError::Corrupt {
                message: e.to_string(),
            },
        )?)),
        "identity" => Ok(StoredObject::Identity(
            serde_json::from_value(value).map_err(|e| AuthorityError::Corrupt {
                message: e.to_string(),
            })?,
        )),
        "merge" => Ok(StoredObject::Merge(serde_json::from_value(value).map_err(
            |e| AuthorityError::Corrupt {
                message: e.to_string(),
            },
        )?)),
        "evaluation" => Ok(StoredObject::Evaluation(
            serde_json::from_value(value).map_err(|e| AuthorityError::Corrupt {
                message: e.to_string(),
            })?,
        )),
        "projection" => Ok(StoredObject::Projection(
            serde_json::from_value(value).map_err(|e| AuthorityError::Corrupt {
                message: e.to_string(),
            })?,
        )),
        "amendment" => Ok(StoredObject::Amendment(
            serde_json::from_value(value).map_err(|e| AuthorityError::Corrupt {
                message: e.to_string(),
            })?,
        )),
        other => Err(AuthorityError::Corrupt {
            message: format!("unknown object class {other}"),
        }),
    }
}
