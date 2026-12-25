//! Bản kê phiên bản và chữ ký lấy từ mạng: không panic; chữ ký lạ không bao giờ được nhận; bản kê ký đúng thì
//! quyết định khoá phải nhất quán với số bản chậm.
#![no_main]

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use cwico_core::integrity::{
    decide, keys::PRODUCTION, manifest::verify, BadgeLevel, Channel, Gate,
};
use libfuzzer_sys::fuzz_target;
use ring::signature::{Ed25519KeyPair, KeyPair};

/// 01/12/2026.
const NOW: i64 = 1_796_126_614;

fuzz_target!(|body: &[u8]| {
    // Khoá thật: không có khoá riêng thì không thể có chữ ký đúng.
    assert!(verify(body, body, NOW, None, PRODUCTION).is_err());

    // Khoá chỉ dùng để fuzz, để đi qua được bước kiểm chữ ký.
    let pair = Ed25519KeyPair::from_seed_unchecked(&[7u8; 32]).unwrap();
    let public: [u8; 32] = pair.public_key().as_ref().try_into().unwrap();
    let header = URL_SAFE_NO_PAD.encode(r#"{"alg":"EdDSA","kid":"fuzz"}"#);
    let signed = format!("{header}.{}", URL_SAFE_NO_PAD.encode(body));
    let sig = format!(
        "{header}..{}",
        URL_SAFE_NO_PAD.encode(pair.sign(signed.as_bytes()))
    );
    let Ok(manifest) = verify(body, sig.as_bytes(), NOW, None, &[("fuzz", public)]) else {
        return;
    };
    for channel in [Channel::Github, Channel::Scoop] {
        for version in ["26.11.1901", "26.11.2501-beta.1", "26.12.2501"] {
            if let Gate::Locked { behind, latest, .. } =
                decide(&manifest, "tsucwico", channel, version)
            {
                assert!((1..=10).contains(&behind) && latest.is_some());
                assert!(BadgeLevel::for_behind(behind).is_some());
            }
        }
    }
});
