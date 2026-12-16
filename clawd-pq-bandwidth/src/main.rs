//! Prints the tables in docs/PQ-BANDWIDTH.md. RESEARCH, UNAUDITED.

#![deny(
    clippy::arithmetic_side_effects,
    clippy::default_trait_access,
    clippy::manual_let_else,
    clippy::used_underscore_binding
)]

use clawd_pq_bandwidth::{
    agave, baseline, bytes_saved, estimate, estimate_for_shreds, extra_bytes_per_signature,
    implied_bytes_per_shred, user_figures, BlockParams, Carriage, FALCON_512, FULL_BPS, ML_DSA_44,
    PQ_SCHEMES, SLH_DSA_128F, SLH_DSA_128S, SLOT_MS,
};

fn main() {
    let p = BlockParams::default();
    println!("Parameters: baseline {} data shreds/block (user figure), {} PQ-eligible signatures/block (ASSUMPTION, fitted), {} entry bytes/data shred, data {} B + coding {} B on the wire, 32:32 FEC, {} ms slots.\n",
        p.baseline_data_shreds, p.signatures_per_block, p.data_body_bytes,
        agave::DATA_SHRED_WIRE_BYTES, agave::CODE_SHRED_WIRE_BYTES, p.slot_ms);

    println!("## Shreds and bandwidth, every eligible signature PQ (replacement model)\n");
    println!("| scenario | data shreds/block | ingress Mbps (data+coding) | ingress+retransmit Mbps | user's figure |");
    println!("|---|---:|---:|---:|---|");
    let b = baseline(&p);
    row(
        "today (Ed25519)",
        b.data_shreds,
        b.ingress_mbps,
        b.ingress_plus_retransmit_mbps,
        "685 shreds, ~60 Mbps",
    );
    for (s, user) in [
        (FALCON_512, "not given"),
        (ML_DSA_44, "~2,600 shreds"),
        (SLH_DSA_128S, "~4,800 shreds, ~425 Mbps"),
        (SLH_DSA_128F, "not given"),
    ] {
        let e = estimate(&p, s, Carriage::ReplaceInlineKey, FULL_BPS);
        row(
            &format!("{} (inline key)", s.name),
            e.data_shreds,
            e.ingress_mbps,
            e.ingress_plus_retransmit_mbps,
            user,
        );
    }
    for s in [FALCON_512, ML_DSA_44] {
        let e = estimate(&p, s, Carriage::ReplaceKeyRef, FULL_BPS);
        row(
            &format!("{} (32-byte key ref)", s.name),
            e.data_shreds,
            e.ingress_mbps,
            e.ingress_plus_retransmit_mbps,
            "-",
        );
    }
    let c = estimate_for_shreds(user_figures::SHRED_LIMIT, 0, SLOT_MS);
    row(
        "16,384 data shreds (user's cap)",
        c.data_shreds,
        c.ingress_mbps,
        c.ingress_plus_retransmit_mbps,
        "~1.45 Gbps",
    );
    let a = estimate_for_shreds(agave::MAX_DATA_SHREDS_PER_SLOT, 0, SLOT_MS);
    row(
        "32,768 data shreds (Agave cap)",
        a.data_shreds,
        a.ingress_mbps,
        a.ingress_plus_retransmit_mbps,
        "-",
    );

    println!("\nUser's Mbps figures imply these wire bytes per data shred per slot:");
    for (label, mbps, shreds) in [
        (
            "today",
            user_figures::TODAY_MBPS,
            user_figures::BASELINE_SHREDS,
        ),
        (
            "SLH-DSA-128s",
            user_figures::SLH_DSA_128S_MBPS,
            user_figures::SLH_DSA_128S_SHREDS,
        ),
        (
            "16,384 cap",
            user_figures::SHRED_LIMIT_MBPS,
            user_figures::SHRED_LIMIT,
        ),
    ] {
        println!(
            "- {label}: {:.0} B (this model: {} B ingress, {} B with retransmit)",
            implied_bytes_per_shred(mbps, shreds, SLOT_MS),
            agave::DATA_SHRED_WIRE_BYTES.saturating_add(agave::CODE_SHRED_WIRE_BYTES),
            (agave::DATA_SHRED_WIRE_BYTES + agave::CODE_SHRED_WIRE_BYTES).saturating_mul(2)
        );
    }

    println!("\n## Bytes each PQ-signed signature adds\n");
    print!("| scheme |");
    for c in Carriage::ALL {
        print!(" {} |", c.label());
    }
    println!();
    print!("|---|");
    for _ in Carriage::ALL {
        print!("---:|");
    }
    println!();
    for s in PQ_SCHEMES {
        print!("| {} |", s.name);
        for c in Carriage::ALL {
            print!(" {} |", extra_bytes_per_signature(s, c));
        }
        println!();
    }

    println!("\n## Bunker Mode: only a share of signatures carry PQ (hybrid, Ed25519 kept)\n");
    println!("| Bunker share | scheme / carriage | extra bytes/block | data shreds/block | ingress Mbps |");
    println!("|---:|---|---:|---:|---:|");
    for bps in [100u64, 500, 1000, FULL_BPS] {
        for (s, c) in [
            (FALCON_512, Carriage::HybridInlineKey),
            (FALCON_512, Carriage::HybridKeyRef),
            (SLH_DSA_128S, Carriage::HybridKeyRef),
            (FALCON_512, Carriage::HybridOutOfBand),
        ] {
            let e = estimate(&p, s, c, bps);
            println!(
                "| {}% | {} / {} | {} | {} | {:.1} |",
                bps / 100,
                s.name,
                c.label(),
                e.extra_bytes,
                e.data_shreds,
                e.ingress_mbps
            );
        }
    }

    println!("\n## Bytes saved per block by a 32-byte key ref instead of the inline Falcon-512 key (hybrid)\n");
    println!("| Bunker share | bytes saved/block | vs. hybrid inline key |");
    println!("|---:|---:|---:|");
    for bps in [100u64, 500, 1000, FULL_BPS] {
        let saved = bytes_saved(
            &p,
            FALCON_512,
            Carriage::HybridInlineKey,
            Carriage::HybridKeyRef,
            bps,
        );
        let worse = estimate(&p, FALCON_512, Carriage::HybridInlineKey, bps).extra_bytes;
        let pct = if worse == 0 {
            0.0
        } else {
            saved as f64 * 100.0 / worse as f64
        };
        println!("| {}% | {} | {:.1}% |", bps / 100, saved, pct);
    }
}

fn row(label: &str, shreds: u64, ingress: f64, both: f64, user: &str) {
    println!("| {label} | {shreds} | {ingress:.1} | {both:.1} | {user} |");
}
