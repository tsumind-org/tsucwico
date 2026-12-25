//! Public keys of the version manifest, pinned at build time (ADR-0003 mục 3).
//!
//! No JWKS is fetched at run time, and no environment variable, argument or
//! configuration file can add a key or change the manifest URL: any of those
//! would be a way around the gate. Rotating the key means shipping a build
//! that pins the new `kid` BEFORE tsumind.com starts signing with it.

/// One pinned Ed25519 public key: `kid` and the raw 32-byte key (JWK `x`).
pub type PinnedKey = (&'static str, [u8; 32]);

/// `kid` the manifest is signed with (since 11/12/2026, ticket HD-0198 of tsumind).
pub const KID_2026B: &str = "tsu-versions-2026b";

/// Keys that were pinned once and have been withdrawn. They must never come back into [`PRODUCTION`]:
/// `tsu-versions-2026` sat on a machine before 29/11/2026, so it counts as leaked (XK-0001 of tsumind). tsumind.com
/// stopped signing with it and dropped it from the JWKS on 11/12/2026; this build removes it (ticket HD-0198).
pub const RETIRED: &[&str] = &["tsu-versions-2026"];

/// Production keys. `tsu-versions-2026b` is the `x` of
/// `https://tsumind.com/.well-known/tsudev/versions-jwks.json` (read 11/12 and 14/12/2026, unchanged; matches tickets
/// HD-0029 and HD-0198). `data/versions/jwks.json` is a copy of that file, and a test fails if the two drift apart.
pub const PRODUCTION: &[PinnedKey] = &[(
    KID_2026B,
    [
        0xe9, 0x62, 0xfe, 0xc2, 0x87, 0x26, 0x84, 0x92, 0xbf, 0x50, 0xb2, 0x30, 0xcb, 0xd5, 0x14,
        0x71, 0xe7, 0x40, 0x29, 0x3e, 0x63, 0x25, 0x9d, 0xed, 0x10, 0x89, 0x62, 0xca, 0xd5, 0x64,
        0xe2, 0xad,
    ],
)];

/// The key for `kid`, if pinned.
pub fn find<'a>(keys: &'a [PinnedKey], kid: &str) -> Option<&'a [u8; 32]> {
    keys.iter().find(|(k, _)| *k == kid).map(|(_, key)| key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::engine::general_purpose::URL_SAFE_NO_PAD;
    use base64::Engine as _;

    const JWKS: &str = include_str!("../../../../data/versions/jwks.json");

    #[test]
    fn pinned_keys_match_the_published_jwks() {
        let jwks: serde_json::Value = serde_json::from_str(JWKS).unwrap();
        let keys = jwks["keys"].as_array().unwrap();
        assert_eq!(
            keys.len(),
            PRODUCTION.len(),
            "every published key is pinned"
        );
        for jwk in keys {
            assert_eq!(jwk["kty"], "OKP");
            assert_eq!(jwk["crv"], "Ed25519");
            assert_eq!(jwk["alg"], "EdDSA");
            let kid = jwk["kid"].as_str().unwrap();
            let x = URL_SAFE_NO_PAD.decode(jwk["x"].as_str().unwrap()).unwrap();
            assert_eq!(
                find(PRODUCTION, kid).map(|k| k.as_slice()),
                Some(x.as_slice()),
                "pinned key for `{kid}` differs from data/versions/jwks.json"
            );
        }
    }

    #[test]
    fn only_the_current_kid_is_pinned() {
        assert_eq!(PRODUCTION.len(), 1);
        assert!(find(PRODUCTION, KID_2026B).is_some());
    }

    #[test]
    fn retired_kids_are_not_pinned() {
        for kid in RETIRED {
            assert!(
                find(PRODUCTION, kid).is_none(),
                "`{kid}` was withdrawn (HD-0198)"
            );
            assert!(
                !JWKS.contains(&format!("\"{kid}\"")),
                "`{kid}` is back in data/versions/jwks.json"
            );
        }
    }

    #[test]
    fn unknown_kid_has_no_key() {
        assert!(find(PRODUCTION, "tsu-versions-2025").is_none());
        assert!(find(PRODUCTION, "").is_none());
    }
}
