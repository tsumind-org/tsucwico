//! Public keys of the version manifest, pinned at build time (ADR-0003 mục 3).
//!
//! No JWKS is fetched at run time, and no environment variable, argument or
//! configuration file can add a key or change the manifest URL: any of those
//! would be a way around the gate. Rotating the key means shipping a build
//! that pins the new `kid` BEFORE tsudev.com starts signing with it.

/// One pinned Ed25519 public key: `kid` and the raw 32-byte key (JWK `x`).
pub type PinnedKey = (&'static str, [u8; 32]);

/// `kid` the manifest is signed with today.
pub const KID_2026: &str = "tsu-versions-2026";

/// Production keys. `tsu-versions-2026` is the `x` of
/// `https://tsudev.com/.well-known/tsudev/versions-jwks.json` (read 27/11 and
/// 01/12/2026, unchanged); `data/versions/jwks.json` is that file, and a test
/// fails if the two drift apart.
pub const PRODUCTION: &[PinnedKey] = &[(
    KID_2026,
    [
        0x95, 0xdd, 0x5f, 0x16, 0x80, 0x5d, 0x5a, 0x66, 0x14, 0xfe, 0x24, 0xca, 0x12, 0xaf, 0x3f,
        0xd3, 0x1f, 0xb4, 0x28, 0x15, 0x8e, 0xa3, 0x65, 0x36, 0x28, 0x92, 0x15, 0x2c, 0xbf, 0x13,
        0x54, 0x12,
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
    fn unknown_kid_has_no_key() {
        assert!(find(PRODUCTION, "tsu-versions-2025").is_none());
        assert!(find(PRODUCTION, "").is_none());
    }
}
