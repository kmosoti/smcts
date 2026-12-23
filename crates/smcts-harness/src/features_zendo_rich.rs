use crate::features_zendo::{encode_zendo_history, zendo_history_goal_anchor};
use smcts_jepa::{
    RICH_AUX_DIM, RICH_OBS_INPUT_DIM, RICH_PATCH_DIM, pack_obs_for_dim, pack_obs_rich_zendo,
};
use smcts_verifier::{Piece, ZColor, ZOrientation, ZShape, ZSize, ZendoSnapshot};

type KoanParts = ([f32; 24], [f32; 3], [f32; 3], [f32; 3], [f32; 6], [f32; 8]);

fn koan_descriptor(pieces: &[Piece], follows_rule: bool) -> KoanParts {
    let n = pieces.len().max(1) as f32;
    let (mut col, mut sz, mut sh, mut or) = ([0u8; 3], [0u8; 3], [0u8; 3], [0u8; 3]);
    let mut grd_col = [0u8; 3];
    let mut grd = 0u8;
    for p in pieces {
        let ci = match p.color {
            ZColor::Red => 0,
            ZColor::Blue => 1,
            ZColor::Yellow => 2,
        };
        let si = match p.size {
            ZSize::Small => 0,
            ZSize::Medium => 1,
            ZSize::Large => 2,
        };
        let hi = match p.shape {
            ZShape::Pyramid => 0,
            ZShape::Block => 1,
            ZShape::Wedge => 2,
        };
        let oi = match p.orientation {
            ZOrientation::Upright => 0,
            ZOrientation::Flat => 1,
            ZOrientation::Tilted => 2,
        };
        col[ci] += 1;
        sz[si] += 1;
        sh[hi] += 1;
        or[oi] += 1;
        if p.grounded {
            grd += 1;
            grd_col[ci] += 1;
        }
    }
    let parity6 = [
        if col[0] % 2 == 0 { 1.0 } else { 0.0 },
        if col[1] % 2 == 0 { 1.0 } else { 0.0 },
        if col[2] % 2 == 0 { 1.0 } else { 0.0 },
        if grd_col[0] % 2 == 0 { 1.0 } else { 0.0 },
        if grd_col[1] % 2 == 0 { 1.0 } else { 0.0 },
        if grd_col[2] % 2 == 0 { 1.0 } else { 0.0 },
    ];
    let distinct_col = col.iter().filter(|&&c| c > 0).count();
    let max_col = col.iter().copied().max().unwrap_or(0);
    let rel8 = [
        if pieces.len() >= 2 { 1.0 } else { 0.0 },
        if pieces.len() >= 3 { 1.0 } else { 0.0 },
        if max_col >= 2 { 1.0 } else { 0.0 },
        if distinct_col >= 2 { 1.0 } else { 0.0 },
        if distinct_col == 3 { 1.0 } else { 0.0 },
        if col[0] > col[1] { 1.0 } else { 0.0 },
        if col[1] > col[2] { 1.0 } else { 0.0 },
        if grd >= 2 { 1.0 } else { 0.0 },
    ];
    let desc = [
        1.0,
        if follows_rule { 1.0 } else { -1.0 },
        pieces.len() as f32 / 4.0,
        f32::from(col[0]) / 4.0,
        f32::from(col[1]) / 4.0,
        f32::from(col[2]) / 4.0,
        f32::from(sz[0]) / 4.0,
        f32::from(sz[1]) / 4.0,
        f32::from(sz[2]) / 4.0,
        f32::from(sh[0]) / 4.0,
        f32::from(sh[1]) / 4.0,
        f32::from(sh[2]) / 4.0,
        f32::from(or[0]) / 4.0,
        f32::from(or[1]) / 4.0,
        f32::from(or[2]) / 4.0,
        f32::from(grd) / 4.0,
        parity6[0],
        parity6[1],
        parity6[2],
        parity6[3],
        parity6[4],
        parity6[5],
        distinct_col as f32 / 3.0,
        f32::from(max_col) / 4.0,
    ];
    let sz_f = [
        f32::from(sz[0]) / n,
        f32::from(sz[1]) / n,
        f32::from(sz[2]) / n,
    ];
    let sh_f = [
        f32::from(sh[0]) / n,
        f32::from(sh[1]) / n,
        f32::from(sh[2]) / n,
    ];
    let or_f = [
        f32::from(or[0]) / n,
        f32::from(or[1]) / n,
        f32::from(or[2]) / n,
    ];
    (desc, sz_f, sh_f, or_f, parity6, rel8)
}

fn zendo_aux_and_slots(snap: &ZendoSnapshot) -> ([f32; RICH_AUX_DIM], [f32; RICH_PATCH_DIM]) {
    let (mut p_sz, mut n_sz) = ([0.0f32; 3], [0.0f32; 3]);
    let (mut p_sh, mut n_sh) = ([0.0f32; 3], [0.0f32; 3]);
    let (mut p_or, mut n_or) = ([0.0f32; 3], [0.0f32; 3]);
    let (mut p_par, mut n_par) = ([0.0f32; 6], [0.0f32; 6]);
    let (mut p_rel, mut n_rel) = ([0.0f32; 8], [0.0f32; 8]);
    let (mut pn, mut nn) = (0usize, 0usize);
    let mut slots = [0.0f32; RICH_PATCH_DIM];
    let total = snap.history.len();
    let recent_start = total.saturating_sub(6);
    for (idx, entry) in snap.history.iter().enumerate() {
        let (desc, sz, sh, or, par, rel) = koan_descriptor(&entry.koan.pieces, entry.follows_rule);
        if idx >= recent_start {
            let slot = idx - recent_start;
            slots[slot * 24..(slot + 1) * 24].copy_from_slice(&desc);
        }
        if entry.follows_rule {
            pn += 1;
            for i in 0..3 {
                p_sz[i] += sz[i];
                p_sh[i] += sh[i];
                p_or[i] += or[i];
            }
            for i in 0..6 {
                p_par[i] += par[i];
            }
            for i in 0..8 {
                p_rel[i] += rel[i];
            }
        } else {
            nn += 1;
            for i in 0..3 {
                n_sz[i] += sz[i];
                n_sh[i] += sh[i];
                n_or[i] += or[i];
            }
            for i in 0..6 {
                n_par[i] += par[i];
            }
            for i in 0..8 {
                n_rel[i] += rel[i];
            }
        }
    }
    let pd = pn.max(1) as f32;
    let nd = nn.max(1) as f32;
    let mut aux = [0.0f32; RICH_AUX_DIM];
    for i in 0..3 {
        let ns = if nn > 0 { n_sz[i] / nd } else { 0.0 };
        let nh = if nn > 0 { n_sh[i] / nd } else { 0.0 };
        let no = if nn > 0 { n_or[i] / nd } else { 0.0 };
        aux[i] = ns;
        aux[3 + i] = nh;
        aux[6 + i] = no;
        aux[9 + i] = (0.5 + 0.5 * (p_sz[i] / pd - ns)).clamp(0.0, 1.0);
        aux[12 + i] = (0.5 + 0.5 * (p_sh[i] / pd - nh)).clamp(0.0, 1.0);
        aux[15 + i] = (0.5 + 0.5 * (p_or[i] / pd - no)).clamp(0.0, 1.0);
    }
    for i in 0..6 {
        let pm = p_par[i] / pd;
        let nm = if nn > 0 { n_par[i] / nd } else { 0.5 };
        aux[18 + i] = (0.5 + 0.5 * (pm - nm)).clamp(0.0, 1.0);
    }
    for i in 0..8 {
        let pm = p_rel[i] / pd;
        let nm = if nn > 0 { n_rel[i] / nd } else { 0.5 };
        aux[24 + i] = (0.5 + 0.5 * (pm - nm)).clamp(0.0, 1.0);
    }
    (aux, slots)
}

#[must_use]
pub fn zendo_history_to_rich_obs(snap: &ZendoSnapshot) -> [f32; RICH_OBS_INPUT_DIM] {
    let base = encode_zendo_history(snap);
    let (aux, slots) = zendo_aux_and_slots(snap);
    pack_obs_rich_zendo(&base, &aux, &slots)
}

#[must_use]
pub fn zendo_history_goal_rich_obs(snap: &ZendoSnapshot) -> [f32; RICH_OBS_INPUT_DIM] {
    let base = zendo_history_goal_anchor(snap);
    let (aux, slots) = zendo_aux_and_slots(snap);
    pack_obs_rich_zendo(&base, &aux, &slots)
}

#[must_use]
pub fn encode_zendo_obs_for_dim(input_dim: usize, snap: &ZendoSnapshot) -> Vec<f32> {
    if input_dim == RICH_OBS_INPUT_DIM {
        return zendo_history_to_rich_obs(snap).to_vec();
    }
    let obs_f = encode_zendo_history(snap);
    pack_obs_for_dim(input_dim, &obs_f, &[], None)
}
