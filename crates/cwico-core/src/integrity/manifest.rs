//! The signed version manifest (APP_INTEGRITY 2.1) and its check (ADR-0003 mục 4).
//!
//! `versions.json.sig` is a JWS with detached payload: `<b64url(header)>..<b64url(signature)>`,
//! header `{"alg":"EdDSA","kid":"tsu-versions-2026b"}`. The signature covers
//! `b64url(header) + "." + b64url(the bytes downloaded)` - exactly the bytes,
//! so nothing is parsed or normalised before the signature holds.
//!
//! Order, each step dropping the manifest on failure: size caps ⇒ `.sig` has
//! three parts with an empty middle ⇒ `alg == "EdDSA"`, no `crit`, `kid`
//! pinned, 64-byte signature ⇒ Ed25519 ⇒ only then parse the JSON ⇒ `v == 1`,
//! `issued_at < expires_at <= issued_at + 7 days`, `now < expires_at`,
//! `issued_at >=` the cached manifest's (replay of an older manifest).

use super::keys::{self, PinnedKey};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Largest manifest accepted (ADR-0003 mục 4).
pub const MAX_MANIFEST_BYTES: usize = 256 * 1024;
/// Largest `.sig` accepted.
pub const MAX_SIGNATURE_BYTES: usize = 1024;
/// `expires_at - issued_at` may not exceed this (APP_INTEGRITY 2.1).
pub const MAX_WINDOW_SECS: i64 = 7 * 24 * 60 * 60;
/// The only header algorithm accepted.
pub const ALG: &str = "EdDSA";

/// A manifest whose signature and dates were checked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub v: u32,
    pub issued_at: i64,
    pub expires_at: i64,
    #[serde(default)]
    pub products: BTreeMap<String, ProductEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ProductEntry {
    #[serde(default)]
    pub channels: BTreeMap<String, ChannelEntry>,
}

/// One channel of one product. Both fields are optional so that one odd
/// entry of ANOTHER product cannot make the whole manifest unreadable.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ChannelEntry {
    #[serde(default)]
    pub latest: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    /// Published versions, newest first (APP_INTEGRITY 2.6). Anything but a
    /// list of strings reads as empty: the badge then says "one behind".
    #[serde(default, deserialize_with = "lenient_strings")]
    pub recent: Vec<String>,
}

fn lenient_strings<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    let value = serde_json::Value::deserialize(d)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

impl Manifest {
    /// The entry for `product` on `channel`, if both are listed.
    pub fn channel(&self, product: &str, channel: &str) -> Option<&ChannelEntry> {
        self.products.get(product)?.channels.get(channel)
    }
}

/// Why a manifest was dropped. Never a reason to lock the user out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Rejected {
    #[error("manifest or signature larger than allowed")]
    TooLarge,
    #[error("signature is not a detached JWS")]
    MalformedSignature,
    #[error("signature header uses an algorithm other than EdDSA")]
    WrongAlgorithm,
    #[error("signature header carries critical extensions")]
    CriticalHeader,
    #[error("signature key id is not pinned in this build")]
    UnknownKey,
    #[error("signature does not verify")]
    BadSignature,
    #[error("manifest is not valid JSON")]
    InvalidJson,
    #[error("manifest format version is not supported")]
    UnsupportedFormat,
    #[error("manifest validity window is empty or longer than 7 days")]
    BadWindow,
    #[error("manifest has expired")]
    Expired,
    #[error("manifest is older than the one already cached")]
    Replayed,
}

#[derive(Deserialize)]
struct Header {
    alg: Option<String>,
    kid: Option<String>,
    crit: Option<serde_json::Value>,
}

/// Check `signature` over `manifest` with `keys`, then the manifest's dates.
///
/// `now` is Unix seconds. `cached_issued_at` is the `issued_at` of the
/// manifest already cached, if any - a newer download may not go back in time.
pub fn verify(
    manifest: &[u8],
    signature: &[u8],
    now: i64,
    cached_issued_at: Option<i64>,
    keys: &[PinnedKey],
) -> Result<Manifest, Rejected> {
    if manifest.len() > MAX_MANIFEST_BYTES || signature.len() > MAX_SIGNATURE_BYTES {
        return Err(Rejected::TooLarge);
    }
    verify_signature(manifest, signature, keys)?;

    // Signed by tsumind.com: from here on the bytes are trusted to be the
    // server's, but still checked for the window and freshness.
    let parsed: Manifest = serde_json::from_slice(manifest).map_err(|_| Rejected::InvalidJson)?;
    if parsed.v != 1 {
        return Err(Rejected::UnsupportedFormat);
    }
    let window = parsed.expires_at.saturating_sub(parsed.issued_at);
    if window <= 0 || window > MAX_WINDOW_SECS {
        return Err(Rejected::BadWindow);
    }
    if now >= parsed.expires_at {
        return Err(Rejected::Expired);
    }
    if cached_issued_at.is_some_and(|cached| parsed.issued_at < cached) {
        return Err(Rejected::Replayed);
    }
    Ok(parsed)
}

fn verify_signature(manifest: &[u8], signature: &[u8], keys: &[PinnedKey]) -> Result<(), Rejected> {
    let text = std::str::from_utf8(signature).map_err(|_| Rejected::MalformedSignature)?;
    // A trailing newline is the only slack allowed (a file saved by hand).
    let text = text.trim_end_matches(['\n', '\r']);
    let mut parts = text.split('.');
    let (Some(header_b64), Some(""), Some(sig_b64), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(Rejected::MalformedSignature);
    };

    let header_json = URL_SAFE_NO_PAD
        .decode(header_b64)
        .map_err(|_| Rejected::MalformedSignature)?;
    let header: Header =
        serde_json::from_slice(&header_json).map_err(|_| Rejected::MalformedSignature)?;
    if header.alg.as_deref() != Some(ALG) {
        return Err(Rejected::WrongAlgorithm);
    }
    if header.crit.is_some() {
        return Err(Rejected::CriticalHeader);
    }
    let key = header
        .kid
        .as_deref()
        .and_then(|kid| keys::find(keys, kid))
        .ok_or(Rejected::UnknownKey)?;

    let sig = URL_SAFE_NO_PAD
        .decode(sig_b64)
        .map_err(|_| Rejected::MalformedSignature)?;
    if sig.len() != 64 {
        return Err(Rejected::MalformedSignature);
    }

    // The header segment exactly as received, not re-encoded.
    let mut signing_input =
        String::with_capacity(header_b64.len() + 1 + manifest.len() * 4 / 3 + 4);
    signing_input.push_str(header_b64);
    signing_input.push('.');
    URL_SAFE_NO_PAD.encode_string(manifest, &mut signing_input);

    ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, key)
        .verify(signing_input.as_bytes(), &sig)
        .map_err(|_| Rejected::BadSignature)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use ring::signature::{Ed25519KeyPair, KeyPair};

    /// Test-only key from a fixed seed. Never a production key.
    pub(crate) const TEST_KID: &str = "test-only";

    pub(crate) fn test_pair() -> Ed25519KeyPair {
        Ed25519KeyPair::from_seed_unchecked(&[7u8; 32]).unwrap()
    }

    pub(crate) fn test_keys() -> Vec<PinnedKey> {
        let public: [u8; 32] = test_pair().public_key().as_ref().try_into().unwrap();
        vec![(TEST_KID, public)]
    }

    pub(crate) fn sign_with(header: &str, body: &[u8]) -> Vec<u8> {
        let h = URL_SAFE_NO_PAD.encode(header);
        let input = format!("{h}.{}", URL_SAFE_NO_PAD.encode(body));
        let sig = test_pair().sign(input.as_bytes());
        format!("{h}..{}", URL_SAFE_NO_PAD.encode(sig.as_ref())).into_bytes()
    }

    pub(crate) fn sign(body: &[u8]) -> Vec<u8> {
        sign_with(r#"{"alg":"EdDSA","kid":"test-only"}"#, body)
    }

    pub(crate) const T0: i64 = 1_796_126_614; // 01/12/2026
    pub(crate) const DAY: i64 = 24 * 60 * 60;

    pub(crate) fn body(issued: i64, expires: i64, products: &str) -> Vec<u8> {
        format!(r#"{{"v":1,"issued_at":{issued},"expires_at":{expires},"products":{products}}}"#)
            .into_bytes()
    }

    fn ok_body() -> Vec<u8> {
        body(T0, T0 + 7 * DAY, "{}")
    }

    fn check(manifest: &[u8], sig: &[u8]) -> Result<Manifest, Rejected> {
        verify(manifest, sig, T0 + 60, None, &test_keys())
    }

    // --- Golden vectors: the production manifest, byte for byte ------------

    /// Signed with `tsu-versions-2026b` (fetched from tsumind.com on 14/12/2026).
    const GOLDEN: [(&[u8], &[u8]); 1] = [(
        include_bytes!("../../../../data/versions/versions-20261214.json"),
        include_bytes!("../../../../data/versions/versions-20261214.json.sig"),
    )];

    /// Genuine manifests signed with the withdrawn `tsu-versions-2026` (HD-0198): no longer accepted.
    const RETIRED_GOLDEN: [(&[u8], &[u8]); 2] = [
        (
            include_bytes!("../../../../data/versions/versions-20261127.json"),
            include_bytes!("../../../../data/versions/versions-20261127.json.sig"),
        ),
        (
            include_bytes!("../../../../data/versions/versions-20261201.json"),
            include_bytes!("../../../../data/versions/versions-20261201.json.sig"),
        ),
    ];

    #[test]
    fn manifests_signed_with_a_retired_key_are_rejected() {
        for (manifest, sig) in RETIRED_GOLDEN {
            let issued: Manifest = serde_json::from_slice(manifest).unwrap();
            assert_eq!(
                verify(manifest, sig, issued.issued_at + 1, None, keys::PRODUCTION),
                Err(Rejected::UnknownKey)
            );
        }
    }

    #[test]
    fn golden_manifest_is_signed_with_the_current_kid() {
        let (_, sig) = GOLDEN[0];
        let header_b64 = std::str::from_utf8(sig).unwrap().split('.').next().unwrap();
        let header = URL_SAFE_NO_PAD.decode(header_b64).unwrap();
        let header: serde_json::Value = serde_json::from_slice(&header).unwrap();
        assert_eq!(header["kid"], keys::KID_2026B);
    }

    #[test]
    fn production_manifests_verify_with_the_pinned_key() {
        for (manifest, sig) in GOLDEN {
            let issued: Manifest = serde_json::from_slice(manifest).unwrap();
            let m = verify(manifest, sig, issued.issued_at + 1, None, keys::PRODUCTION)
                .expect("production manifest verifies");
            assert_eq!(m.v, 1);
            assert!(m.expires_at - m.issued_at <= MAX_WINDOW_SECS);
        }
    }

    #[test]
    fn production_manifest_with_one_byte_changed_is_rejected() {
        for (manifest, sig) in GOLDEN {
            let issued: Manifest = serde_json::from_slice(manifest).unwrap();
            let mut tampered = manifest.to_vec();
            // `"v":1` -> `"v":2`: still valid JSON, so only the signature can catch it.
            let pos = tampered.windows(5).position(|w| w == b"\"v\":1").unwrap() + 4;
            tampered[pos] = b'2';
            assert_eq!(
                verify(&tampered, sig, issued.issued_at + 1, None, keys::PRODUCTION),
                Err(Rejected::BadSignature)
            );
        }
    }

    #[test]
    fn production_manifest_is_not_accepted_with_a_test_key() {
        let (manifest, sig) = GOLDEN[0];
        let issued: Manifest = serde_json::from_slice(manifest).unwrap();
        assert_eq!(
            verify(manifest, sig, issued.issued_at + 1, None, &test_keys()),
            Err(Rejected::UnknownKey)
        );
    }

    #[test]
    fn production_manifest_after_expiry_is_rejected() {
        let (manifest, sig) = GOLDEN[0];
        let m: Manifest = serde_json::from_slice(manifest).unwrap();
        assert_eq!(
            verify(manifest, sig, m.expires_at, None, keys::PRODUCTION),
            Err(Rejected::Expired)
        );
    }

    // --- APP_INTEGRITY mục 6 ------------------------------------------------

    #[test]
    fn good_manifest_verifies() {
        let b = ok_body();
        assert_eq!(check(&b, &sign(&b)).unwrap().issued_at, T0);
    }

    #[test]
    fn trailing_newline_on_signature_is_tolerated() {
        let b = ok_body();
        let mut sig = sign(&b);
        sig.extend_from_slice(b"\r\n");
        assert!(check(&b, &sig).is_ok());
    }

    #[test]
    fn wrong_signature_is_rejected() {
        let b = ok_body();
        let mut sig = sign(&b);
        let last = sig.len() - 2;
        sig[last] = if sig[last] == b'A' { b'B' } else { b'A' };
        assert_eq!(check(&b, &sig), Err(Rejected::BadSignature));
    }

    #[test]
    fn signature_over_other_bytes_is_rejected() {
        let b = ok_body();
        let other = body(T0, T0 + 6 * DAY, "{}");
        assert_eq!(check(&b, &sign(&other)), Err(Rejected::BadSignature));
    }

    #[test]
    fn unknown_kid_is_rejected() {
        let b = ok_body();
        let sig = sign_with(r#"{"alg":"EdDSA","kid":"tsu-versions-2099"}"#, &b);
        assert_eq!(check(&b, &sig), Err(Rejected::UnknownKey));
        let sig = sign_with(r#"{"alg":"EdDSA"}"#, &b);
        assert_eq!(check(&b, &sig), Err(Rejected::UnknownKey));
    }

    #[test]
    fn other_alg_is_rejected() {
        let b = ok_body();
        for header in [
            r#"{"alg":"none","kid":"test-only"}"#,
            r#"{"alg":"HS256","kid":"test-only"}"#,
            r#"{"alg":"ES256","kid":"test-only"}"#,
            r#"{"alg":"eddsa","kid":"test-only"}"#,
            r#"{"kid":"test-only"}"#,
        ] {
            assert_eq!(
                check(&b, &sign_with(header, &b)),
                Err(Rejected::WrongAlgorithm),
                "{header}"
            );
        }
    }

    #[test]
    fn critical_header_is_rejected() {
        let b = ok_body();
        let sig = sign_with(r#"{"alg":"EdDSA","kid":"test-only","crit":["b64"]}"#, &b);
        assert_eq!(check(&b, &sig), Err(Rejected::CriticalHeader));
    }

    #[test]
    fn malformed_signatures_are_rejected() {
        let b = ok_body();
        let good = String::from_utf8(sign(&b)).unwrap();
        let (h, s) = good.split_once("..").unwrap();
        let payload = URL_SAFE_NO_PAD.encode(&b);
        for sig in [
            String::new(),
            format!("{h}.{s}"),
            format!("{h}.{payload}.{s}"), // attached payload: not what the server signs
            format!("{h}...{s}"),
            format!("{h}..{s}="),
            format!("{h}..{}", &s[..s.len() - 4]), // short signature
            format!("!!..{s}"),
            "\u{ff}..".to_string(),
        ] {
            assert_eq!(
                check(&b, sig.as_bytes()),
                Err(Rejected::MalformedSignature),
                "{sig:?}"
            );
        }
        assert_eq!(
            check(&b, &[0xff, b'.', b'.']),
            Err(Rejected::MalformedSignature)
        );
    }

    #[test]
    fn oversized_input_is_rejected_before_anything_else() {
        let mut big = ok_body();
        big.resize(MAX_MANIFEST_BYTES + 1, b' ');
        assert_eq!(check(&big, &sign(&big)), Err(Rejected::TooLarge));
        let b = ok_body();
        let mut sig = sign(&b);
        sig.resize(MAX_SIGNATURE_BYTES + 1, b'\n');
        assert_eq!(check(&b, &sig), Err(Rejected::TooLarge));
    }

    #[test]
    fn largest_allowed_manifest_is_accepted() {
        let mut big = ok_body();
        big.resize(MAX_MANIFEST_BYTES, b' '); // JSON allows trailing whitespace
        assert!(check(&big, &sign(&big)).is_ok());
    }

    #[test]
    fn expired_manifest_is_rejected() {
        let b = body(T0 - 8 * DAY, T0 - DAY, "{}");
        assert_eq!(check(&b, &sign(&b)), Err(Rejected::Expired));
        let b = body(T0, T0 + 60, "{}"); // expires exactly at `now`
        assert_eq!(check(&b, &sign(&b)), Err(Rejected::Expired));
    }

    #[test]
    fn window_longer_than_seven_days_is_rejected() {
        let b = body(T0, T0 + 7 * DAY + 1, "{}");
        assert_eq!(check(&b, &sign(&b)), Err(Rejected::BadWindow));
        let b = body(T0, T0, "{}");
        assert_eq!(check(&b, &sign(&b)), Err(Rejected::BadWindow));
        let b = body(T0, T0 - DAY, "{}");
        assert_eq!(check(&b, &sign(&b)), Err(Rejected::BadWindow));
        let b = body(i64::MIN, i64::MAX, "{}");
        assert_eq!(check(&b, &sign(&b)), Err(Rejected::BadWindow));
    }

    #[test]
    fn manifest_older_than_cache_is_rejected() {
        let b = ok_body();
        let sig = sign(&b);
        let keys = test_keys();
        assert_eq!(
            verify(&b, &sig, T0 + 60, Some(T0 + 1), &keys),
            Err(Rejected::Replayed)
        );
        assert!(verify(&b, &sig, T0 + 60, Some(T0), &keys).is_ok());
        assert!(verify(&b, &sig, T0 + 60, Some(T0 - DAY), &keys).is_ok());
    }

    #[test]
    fn json_is_only_parsed_after_the_signature() {
        // Garbage with a bad signature is a signature failure, not a JSON one.
        assert_eq!(
            check(b"not json", &sign(b"other")),
            Err(Rejected::BadSignature)
        );
        assert_eq!(
            check(b"not json", &sign(b"not json")),
            Err(Rejected::InvalidJson)
        );
    }

    #[test]
    fn other_format_versions_are_rejected() {
        let b = format!(
            r#"{{"v":2,"issued_at":{T0},"expires_at":{},"products":{{}}}}"#,
            T0 + DAY
        );
        assert_eq!(
            check(b.as_bytes(), &sign(b.as_bytes())),
            Err(Rejected::UnsupportedFormat)
        );
    }

    #[test]
    fn odd_entries_of_other_products_do_not_break_the_manifest() {
        let b = body(
            T0,
            T0 + DAY,
            r#"{"x":{"channels":{"web":{}}},"y":{},"tsucwico":{"channels":{"github":{"latest":"26.12.0101","url":"https://github.com/tsumind-org/tsucwico/releases/tag/v26.12.0101","extra":1}}}}"#,
        );
        let m = check(&b, &sign(&b)).unwrap();
        assert_eq!(
            m.channel("tsucwico", "github").unwrap().latest.as_deref(),
            Some("26.12.0101")
        );
        assert!(m.channel("x", "web").unwrap().latest.is_none());
        assert!(m.channel("y", "github").is_none());
    }
}
