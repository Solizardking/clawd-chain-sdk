//! Prints the tables in docs/PQ-BANDWIDTH.md. RESEARCH, UNAUDITED.

#![deny(
    clippy::arithmetic_side_effects,
    clippy::default_trait_access,
    clippy::manual_let_else,
    clippy::used_underscore_binding
)]

use clawd_pq_bandwidth::{
    agave, baseline, bytes_saved, estimate, estimate_for_shreds, extra_bytes_per_signature,
    implied_bytes_per_shred, measured, user_figures, BlockParams, Carriage, FALCON_512, FULL_BPS,
    LEGACY_SLOT_MS, ML_DSA_44, PQ_SCHEMES, SLH_DSA_128S, SLOT_MS,
};

const SHARES: [u64; 4] = [100, 500, 1000, FULL_BPS];

fn main() {
    let sets = [
        ("measured median", BlockParams::measured_median()),
        ("measured p90", BlockParams::measured_p90()),
        ("user figures", BlockParams::user_figures()),
    ];
    println!("Parameter sets (entry bytes/data shred {}, data {} B + coding {} B on the wire, 32:32 FEC):\n", agave::DATA_SHRED_BODY_BYTES, agave::DATA_SHRED_WIRE_BYTES, agave::CODE_SHRED_WIRE_BYTES);
    println!("| set | baseline data shreds | PQ-eligible signatures | slot ms |");
    println!("|---|---:|---:|---:|");
    for (name, p) in sets {
        println!(
            "| {name} | {} | {} | {} |",
            p.baseline_data_shreds, p.signatures_per_block, p.slot_ms
        );
    }
    println!(
        "\nMainnet sample: {} blocks, slots {}..={}, ~{} ms/slot measured.",
        measured::SAMPLE_BLOCKS,
        measured::FIRST_SLOT,
        measured::LAST_SLOT,
        measured::MS_PER_SLOT
    );

    for (name, p) in sets {
        println!("\n## Every eligible signature PQ (replacement model): {name}\n");
        println!("| scenario | data shreds/block | ingress Mbps | ingress+retransmit Mbps |");
        println!("|---|---:|---:|---:|");
        let b = baseline(&p);
        row(
            "today (Ed25519)",
            b.data_shreds,
            b.ingress_mbps,
            b.ingress_plus_retransmit_mbps,
        );
        for s in PQ_SCHEMES {
            let e = estimate(&p, s, Carriage::ReplaceInlineKey, FULL_BPS);
            row(
                &format!("{} (inline key)", s.name),
                e.data_shreds,
                e.ingress_mbps,
                e.ingress_plus_retransmit_mbps,
            );
        }
        for s in [FALCON_512, ML_DSA_44] {
            let e = estimate(&p, s, Carriage::ReplaceKeyRef, FULL_BPS);
            row(
                &format!("{} (32-byte key ref)", s.name),
                e.data_shreds,
                e.ingress_mbps,
                e.ingress_plus_retransmit_mbps,
            );
        }
        let c = estimate_for_shreds(user_figures::SHRED_LIMIT, 0, p.slot_ms);
        row(
            "16,384 data shreds",
            c.data_shreds,
            c.ingress_mbps,
            c.ingress_plus_retransmit_mbps,
        );
        let a = estimate_for_shreds(agave::MAX_DATA_SHREDS_PER_SLOT, 0, p.slot_ms);
        row(
            "32,768 data shreds (Agave cap)",
            a.data_shreds,
            a.ingress_mbps,
            a.ingress_plus_retransmit_mbps,
        );
    }

    println!("\n## User's figures vs this model at {LEGACY_SLOT_MS} ms\n");
    println!("| | user | model shreds | model ingress Mbps | model +retransmit Mbps |");
    println!("|---|---|---:|---:|---:|");
    let u = BlockParams::user_figures();
    let b = baseline(&u);
    let ml = estimate(&u, ML_DSA_44, Carriage::ReplaceInlineKey, FULL_BPS);
    let slh = estimate(&u, SLH_DSA_128S, Carriage::ReplaceInlineKey, FULL_BPS);
    let cap = estimate_for_shreds(user_figures::SHRED_LIMIT, 0, LEGACY_SLOT_MS);
    for (label, user, e) in [
        ("today", "685 shreds, ~60 Mbps", b),
        ("ML-DSA-44", "~2,600 shreds", ml),
        ("SLH-DSA-128s", "~4,800 shreds, ~425 Mbps", slh),
        ("16,384 cap", "~1.45 Gbps", cap),
    ] {
        println!(
            "| {label} | {user} | {} | {:.1} | {:.1} |",
            e.data_shreds, e.ingress_mbps, e.ingress_plus_retransmit_mbps
        );
    }
    println!("\nUser's Mbps figures imply ~{:.0} B per data shred per slot; this model uses {} B ingress (data+coding) or {} B with retransmit.",
        implied_bytes_per_shred(user_figures::TODAY_MBPS, user_figures::BASELINE_SHREDS, LEGACY_SLOT_MS),
        agave::DATA_SHRED_WIRE_BYTES.saturating_add(agave::CODE_SHRED_WIRE_BYTES),
        agave::DATA_SHRED_WIRE_BYTES.saturating_add(agave::CODE_SHRED_WIRE_BYTES).saturating_mul(2));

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

    for (name, p) in [sets[0], sets[1]] {
        println!("\n## Bunker Mode (hybrid, Ed25519 kept): {name}, {SLOT_MS} ms\n");
        println!("| Bunker share | scheme / carriage | extra bytes/block | data shreds/block | ingress Mbps | +retransmit Mbps |");
        println!("|---:|---|---:|---:|---:|---:|");
        for bps in SHARES {
            for (s, c) in [
                (FALCON_512, Carriage::HybridInlineKey),
                (FALCON_512, Carriage::HybridKeyRef),
                (SLH_DSA_128S, Carriage::HybridKeyRef),
                (FALCON_512, Carriage::HybridOutOfBand),
            ] {
                let e = estimate(&p, s, c, bps);
                println!(
                    "| {}% | {} / {} | {} | {} | {:.1} | {:.1} |",
                    bps / 100,
                    s.name,
                    c.label(),
                    e.extra_bytes,
                    e.data_shreds,
                    e.ingress_mbps,
                    e.ingress_plus_retransmit_mbps
                );
            }
        }
        println!("\nKey ref instead of inline Falcon-512 key ({name}):\n");
        println!("| Bunker share | bytes saved/block | vs. hybrid inline key |");
        println!("|---:|---:|---:|");
        for bps in SHARES {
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
}

fn row(label: &str, shreds: u64, ingress: f64, both: f64) {
    println!("| {label} | {shreds} | {ingress:.1} | {both:.1} |");
}
