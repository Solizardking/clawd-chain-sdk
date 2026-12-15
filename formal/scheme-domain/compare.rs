//! Exhaustive host-side comparison of public scheme metadata.
use clawd_pq_key_registry_interface::SchemeId;

#[test]
fn exhaustive_scheme_metadata_agreement() {
    let path = std::env::var_os("CLAWD_SCHEME_DOMAIN")
        .expect("CLAWD_SCHEME_DOMAIN must identify the Lean output");
    let raw = std::fs::read_to_string(path).expect("read Lean output");
    let mut rows = raw.lines();
    let mut count = 0usize;
    for value in 0u16..=u16::MAX {
        let scheme = SchemeId(value);
        let len = scheme.public_key_len().map(|n| n.to_string())
            .unwrap_or_else(|| "none".to_owned());
        let registrable = if scheme.is_registrable() { "1" } else { "0" };
        let expected = format!("{value},{len},{registrable}");
        assert_eq!(rows.next(), Some(expected.as_str()), "scheme metadata mismatch");
        count += 1;
    }
    assert!(rows.next().is_none(), "unexpected extra output");
    assert_eq!(count, 65_536);
    println!("EXHAUSTIVE SCHEME METADATA: 65536/65536 identifiers matched");
}
