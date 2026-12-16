//! The model's scheme sizes must match the registry interface's.

use {
    clawd_pq_bandwidth::{FALCON_512, ML_DSA_44, SLH_DSA_128S},
    clawd_pq_key_registry_interface::SchemeId,
};

#[test]
fn sizes_match_registry_interface() {
    for (model, id) in [
        (FALCON_512, SchemeId::FN_DSA_512),
        (ML_DSA_44, SchemeId::ML_DSA_44),
        (SLH_DSA_128S, SchemeId::SLH_DSA_SHA2_128S),
        (SLH_DSA_128S, SchemeId::SLH_DSA_SHAKE_128S),
    ] {
        assert_eq!(Some(model.signature_bytes as usize), id.signature_len());
        assert_eq!(Some(model.public_key_bytes as usize), id.public_key_len());
    }
}
