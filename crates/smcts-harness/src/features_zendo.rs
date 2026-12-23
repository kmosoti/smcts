use smcts_jepa::{LatentVec, ZendoFeatures, encode_zendo};
use smcts_verifier::{Piece, ZColor, ZOrientation, ZShape, ZSize, ZendoSnapshot};

fn koan_feature_profile(pieces: &[Piece]) -> ([f32; 3], [f32; 3], [f32; 3], [f32; 3], f32) {
    let n = pieces.len().max(1) as f32;
    let mut c = [0.0f32; 3];
    let mut s = [0.0f32; 3];
    let mut sh = [0.0f32; 3];
    let mut o = [0.0f32; 3];
    let mut g = 0usize;
    for p in pieces {
        c[match p.color {
            ZColor::Red => 0,
            ZColor::Blue => 1,
            ZColor::Yellow => 2,
        }] += 1.0 / n;
        s[match p.size {
            ZSize::Small => 0,
            ZSize::Medium => 1,
            ZSize::Large => 2,
        }] += 1.0 / n;
        sh[match p.shape {
            ZShape::Pyramid => 0,
            ZShape::Block => 1,
            ZShape::Wedge => 2,
        }] += 1.0 / n;
        o[match p.orientation {
            ZOrientation::Upright => 0,
            ZOrientation::Flat => 1,
            ZOrientation::Tilted => 2,
        }] += 1.0 / n;
        if p.grounded {
            g += 1;
        }
    }
    (c, s, sh, o, g as f32 / n)
}

/// Oracle-free Zendo observation encoder computed strictly from `snap.history` (`LabeledKoan`s).
/// Never calls `env.consistent_rules()` or inspects `ground_truth`.
#[must_use]
pub fn zendo_history_to_features(snap: &ZendoSnapshot) -> ZendoFeatures {
    let mut pos_c = [0.0f32; 3];
    let mut pos_s = [0.0f32; 3];
    let mut pos_sh = [0.0f32; 3];
    let mut pos_o = [0.0f32; 3];
    let mut pos_g = 0.0f32;
    let mut pos_n = 0usize;

    let mut neg_c = [0.0f32; 3];
    let mut neg_g = 0.0f32;
    let mut neg_n = 0usize;

    let mut piece_sum = 0.0f32;
    let mut same_color_sum = 0.0f32;
    let mut parity_sum = 0.0f32;

    for entry in &snap.history {
        let pieces = entry.koan.pieces.as_slice();
        let (c, s, sh, o, g) = koan_feature_profile(pieces);
        piece_sum += pieces.len() as f32;
        same_color_sum += c.iter().copied().fold(0.0, f32::max);
        let grd_cnt = (g * pieces.len() as f32).round() as usize;
        parity_sum += (grd_cnt % 2) as f32;
        if entry.follows_rule {
            pos_n += 1;
            for i in 0..3 {
                pos_c[i] += c[i];
                pos_s[i] += s[i];
                pos_sh[i] += sh[i];
                pos_o[i] += o[i];
            }
            pos_g += g;
        } else {
            neg_n += 1;
            for i in 0..3 {
                neg_c[i] += c[i];
            }
            neg_g += g;
        }
    }

    let h_len = snap.history.len().max(1) as f32;
    let pn = pos_n.max(1) as f32;
    let nn = neg_n.max(1) as f32;

    let mut color_dist = [0.0f32; 3];
    let mut size_dist = [0.0f32; 3];
    let mut shape_dist = [0.0f32; 3];
    let mut orientation_dist = [0.0f32; 3];
    let mut contrast = [0.0f32; 4];

    for i in 0..3 {
        let pm = pos_c[i] / pn;
        color_dist[i] = pm;
        size_dist[i] = pos_s[i] / pn;
        shape_dist[i] = pos_sh[i] / pn;
        orientation_dist[i] = pos_o[i] / pn;
        let nm = if neg_n > 0 { neg_c[i] / nn } else { 0.0 };
        contrast[i] = (0.5 + 0.5 * (pm - nm)).clamp(0.0, 1.0);
    }
    let pos_g_mean = pos_g / pn;
    let neg_g_mean = if neg_n > 0 { neg_g / nn } else { 0.0 };
    contrast[3] = (0.5 + 0.5 * (pos_g_mean - neg_g_mean)).clamp(0.0, 1.0);

    let evidence_ratio = ((snap.history.len() as f32) / 10.0).clamp(0.0, 1.0);
    ZendoFeatures {
        piece_count: (piece_sum / h_len).clamp(1.0, 4.0),
        color_dist,
        size_dist,
        shape_dist,
        orientation_dist,
        grounded_ratio: pos_g_mean.clamp(0.0, 1.0),
        relational_cooccurrence: (pos_n as f32 / h_len).clamp(0.0, 1.0),
        same_color_pair_ratio: (same_color_sum / h_len).clamp(0.0, 1.0),
        size_monotonicity: (neg_n as f32 / h_len).clamp(0.0, 1.0),
        parity_ratio: (parity_sum / h_len).clamp(0.0, 1.0),
        rule_hypothesis_scores: contrast,
        hypothesis_entropy: (1.0 - evidence_ratio).clamp(0.0, 1.0),
        counterexample_margin: evidence_ratio,
        step_progress: f32::from(snap.step) / f32::from(snap.max_steps.max(1)),
    }
}

/// Encodes pure history-derived Zendo observation into the 24D unit cell space.
#[must_use]
pub fn encode_zendo_history(snap: &ZendoSnapshot) -> LatentVec {
    encode_zendo(&zendo_history_to_features(snap))
}

/// Oracle-free goal anchor derived strictly from observed history (zero `consistent_rules()` leak).
#[must_use]
pub fn zendo_history_goal_anchor(snap: &ZendoSnapshot) -> LatentVec {
    let mut f = zendo_history_to_features(snap);
    f.hypothesis_entropy = 0.0;
    f.counterexample_margin = 1.0;
    f.step_progress = 1.0;
    encode_zendo(&f)
}
