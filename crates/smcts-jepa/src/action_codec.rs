use crate::checkpoint::ACTION_DIM;
use crate::core_mode::DOMAIN_ZENDO;

pub const CRAFTER_ACTION_COUNT: usize = 17;
pub const ZENDO_EXP_COUNT: usize = 25;
pub const ZENDO_RULE_COUNT: usize = 66;
pub const ZENDO_MOVE_COUNT: usize = ZENDO_EXP_COUNT + ZENDO_RULE_COUNT;

/// Returns the discrete move count for a domain (`17` for Crafter, `91` for Zendo).
#[must_use]
pub const fn domain_action_count(domain_id: u8) -> usize {
    if domain_id == DOMAIN_ZENDO {
        ZENDO_MOVE_COUNT
    } else {
        CRAFTER_ACTION_COUNT
    }
}

/// Encodes a deterministic, injective 17D semantic vector for a Zendo `TestKoan` probe (`0..25`).
/// Slots `0..14` isolate the 14 single-feature atoms across color, size, shape, orientation, and
/// grounding; slots `14..20` probe 2–3 piece conjunctions/counts; slots `20..25` probe 1–4 piece
/// color and grounded parity. Matches `synthesize_experiment_koan` in `smcts-harness`.
fn encode_zendo_experiment_vec(slot: usize) -> [f32; ACTION_DIM] {
    let s = slot % ZENDO_EXP_COUNT;
    let mut out = [0.0f32; ACTION_DIM];
    out[0] = 0.0; // is_submit
    out[1] = 1.0; // is_experiment

    let count = match s {
        0..=13 => 1usize,
        14..=19 => 2 + (s % 2),
        _ => (s - 19).clamp(1, 4),
    };
    out[2] = count as f32 / 4.0;

    let mut color_c = [0.0f32; 3];
    let mut size_c = [0.0f32; 3];
    let mut shape_c = [0.0f32; 3];
    let mut orient_c = [0.0f32; 3];
    let mut grounded_c = 0.0f32;

    for k in 0..count {
        let (col, sz, sh, ori, grd) = match s {
            0..=2 => (s, k % 3, k % 3, k % 3, true),
            3..=5 => (k % 3, s - 3, (k + 1) % 3, k % 3, false),
            6..=8 => ((k + 1) % 3, k % 3, s - 6, (k + 1) % 3, true),
            9..=11 => (k % 3, (k + 1) % 3, k % 3, s - 9, false),
            12 => (0, 1, 0, 0, true),
            13 => (1, 1, 1, 1, false),
            14..=19 => {
                let c = (s + k) % 3;
                let z = (s / 2 + k) % 3;
                let h = ((s - 14) + k) % 3;
                let o = ((s - 14) / 2 + k) % 3;
                let g = ((s + k) & 1) == 0;
                (c, z, h, o, g)
            }
            _ => {
                let c = (s - 20) % 3;
                let z = k % 3;
                let h = (s + k) % 3;
                let o = (k + 1) % 3;
                let g = (s & 1) == 0 || (k & 1) == 0;
                (c, z, h, o, g)
            }
        };
        color_c[col] += 1.0 / (count as f32);
        size_c[sz] += 1.0 / (count as f32);
        shape_c[sh] += 1.0 / (count as f32);
        orient_c[ori] += 1.0 / (count as f32);
        if grd {
            grounded_c += 1.0;
        }
    }
    out[3] = color_c[0];
    out[4] = color_c[1];
    out[5] = color_c[2];
    out[6] = size_c[0];
    out[7] = size_c[1];
    out[8] = size_c[2];
    out[9] = shape_c[0];
    out[10] = shape_c[1];
    out[11] = shape_c[2];
    out[12] = orient_c[0];
    out[13] = orient_c[1];
    out[14] = orient_c[2];
    out[15] = grounded_c / (count as f32);
    // Unique slot phase tag prevents any collision across probe slots.
    out[16] = (s as f32 + 0.5) / (ZENDO_EXP_COUNT as f32);
    out
}

/// Encodes a deterministic, injective 17D semantic vector matching the exact 66-rule catalog
/// order of `ZendoRule::all_rules()` (`14` SingleFeature, `24` Conjunctive, `16` RelationalCount,
/// `12` ParityAndColor).
fn encode_zendo_rule_vec(rule_idx: usize) -> [f32; ACTION_DIM] {
    let r = rule_idx % ZENDO_RULE_COUNT;
    let mut out = [0.0f32; ACTION_DIM];
    out[0] = 1.0; // is_submit
    out[1] = 0.0; // is_experiment

    if r < 14 {
        // SingleFeature (0..14)
        out[2] = 1.0;
        let (axis, val) = match r {
            0..=2 => (0usize, r),
            3..=5 => (1, r - 3),
            6..=8 => (2, r - 6),
            9..=11 => (3, r - 9),
            12 => (4, 1),
            _ => (4, 0),
        };
        out[6 + axis] = 1.0;
        out[11] = (val as f32 + 1.0) / 3.0;
    } else if r < 38 {
        // Conjunctive (14..38 -> 24 rules)
        out[3] = 1.0;
        let k = r - 14;
        let same_piece = k.is_multiple_of(2);
        out[15] = if same_piece { 1.0 } else { -1.0 };
        if k < 12 {
            let c = k / 6;
            let sh = (k % 6) / 2;
            out[6] = 1.0;
            out[8] = 1.0;
            out[11] = (c as f32 + 1.0) / 3.0;
            out[12] = (sh as f32 + 1.0) / 3.0;
        } else if k < 20 {
            let j = k - 12;
            let sz = (j / 4) * 2; // Small(0) / Large(2)
            let ori = ((j % 4) / 2) * 2; // Upright(0) / Tilted(2)
            out[7] = 1.0;
            out[9] = 1.0;
            out[11] = (sz as f32 + 1.0) / 3.0;
            out[12] = (ori as f32 + 1.0) / 3.0;
        } else {
            let j = k - 20;
            let sh = (j / 2) * 2; // Pyramid(0) / Wedge(2)
            out[8] = 1.0;
            out[10] = 1.0;
            out[11] = (sh as f32 + 1.0) / 3.0;
            out[12] = 1.0;
        }
    } else if r < 54 {
        // RelationalCount (38..54 -> 16 rules)
        out[4] = 1.0;
        let k = r - 38;
        if k < 10 {
            let prim = k / 2;
            let min_c = 2 + (k % 2);
            out[6 + (prim % 5)] = 1.0;
            out[13] = (prim as f32 + 1.0) / 5.0;
            out[14] = (min_c as f32) / 3.0;
        } else {
            let pair = k - 10;
            out[6 + (pair % 5)] = 1.0;
            out[13] = (pair as f32 + 1.0) / 6.0;
            out[14] = -1.0; // binary primary > secondary comparison
        }
    } else {
        // ParityAndColor (54..66 -> 12 rules)
        out[5] = 1.0;
        let k = r - 54;
        let color = k / 4;
        let even = ((k % 4) / 2) == 0;
        let req_g = k.is_multiple_of(2);
        out[11] = (color as f32 + 1.0) / 3.0;
        out[15] = if even { 1.0 } else { -1.0 };
        out[14] = if req_g { 1.0 } else { -1.0 };
    }
    // Normalized catalog index guarantees pairwise uniqueness with L2 separation.
    out[16] = (r as f32 + 0.5) / (ZENDO_RULE_COUNT as f32);
    out
}

/// Shared canonical action-vector encoder for harvest, training, CPU inference, and Burn GPU.
/// - `DOMAIN_CRAFTER`: exact 17D one-hot vector for `move_id % 17` (backwards-compatible with `M1`).
/// - `DOMAIN_ZENDO`: injective 17D semantic vector for `move_id % 91` (`0..25` koans, `25..91` rules).
#[must_use]
pub fn encode_action_vec(domain_id: u8, move_id: usize) -> [f32; ACTION_DIM] {
    if domain_id == DOMAIN_ZENDO {
        let m = move_id % ZENDO_MOVE_COUNT;
        if m < ZENDO_EXP_COUNT {
            encode_zendo_experiment_vec(m)
        } else {
            encode_zendo_rule_vec(m - ZENDO_EXP_COUNT)
        }
    } else {
        let mut out = [0.0f32; ACTION_DIM];
        out[move_id % CRAFTER_ACTION_COUNT] = 1.0;
        out
    }
}
