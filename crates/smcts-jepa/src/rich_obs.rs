use crate::checkpoint::OBS_INPUT_DIM;
use crate::embed::{LATENT_DIM, LatentVec};

pub const RICH_AUX_DIM: usize = 32;
pub const RICH_PATCH_DIM: usize = 144;
pub const RICH_OBS_INPUT_DIM: usize = LATENT_DIM + RICH_AUX_DIM + RICH_PATCH_DIM;
pub const NUM_TILE_CLASSES: usize = 14;

/// Returns whether `tile_u8` corresponds to a walkable Crafter tile (`Grass`, `Sand`, `Path`).
/// Matches `Tile` enum discriminant order in `smcts-verifier` (`Grass=0, Sand=1, Path=12`).
#[inline]
const fn tile_is_walkable(tile_u8: u8) -> bool {
    matches!(tile_u8, 0 | 1 | 12)
}

#[inline]
fn clean_f32(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(-4.0, 4.0)
    } else {
        0.0
    }
}

/// Packs a rich 200D Crafter neural observation:
/// - `[0..24]`: base 24D Crafter cell features
/// - `[24..56]`: 32D unaliased aux features (table/furnace/coal/water/food/drink/task/inv/adj/hazard)
/// - `[56..182]`: 9 × 14 exact tile one-hots for the 3×3 neighborhood (`dy in -1..=1, dx in -1..=1`)
/// - `[182..198]`: 16 outer-ring 5×5 walkability flags
/// - `[198..200]`: 2 front-tile flags (`front_placeable`, `front_mineable_now`)
#[must_use]
pub fn pack_obs_rich_crafter(
    obs_features: &LatentVec,
    aux: &[f32; RICH_AUX_DIM],
    local_patch: &[u8],
    front_flags: [f32; 2],
) -> [f32; RICH_OBS_INPUT_DIM] {
    let mut out = [0.0f32; RICH_OBS_INPUT_DIM];
    for (dst, &src) in out.iter_mut().take(LATENT_DIM).zip(obs_features.iter()) {
        *dst = clean_f32(src);
    }
    for (dst, &src) in out[LATENT_DIM..LATENT_DIM + RICH_AUX_DIM]
        .iter_mut()
        .zip(aux.iter())
    {
        *dst = clean_f32(src);
    }
    let patch_base = LATENT_DIM + RICH_AUX_DIM;
    let mut inner_idx = 0usize;
    let mut outer_idx = 0usize;
    for row in 0..5usize {
        for col in 0..5usize {
            let slot = row * 5 + col;
            let tile = local_patch.get(slot).copied().unwrap_or(13);
            if (1..=3).contains(&row) && (1..=3).contains(&col) {
                let cls = usize::from(tile).min(NUM_TILE_CLASSES - 1);
                out[patch_base + inner_idx * NUM_TILE_CLASSES + cls] = 1.0;
                inner_idx += 1;
            } else {
                out[patch_base + 9 * NUM_TILE_CLASSES + outer_idx] =
                    if tile_is_walkable(tile) { 1.0 } else { 0.0 };
                outer_idx += 1;
            }
        }
    }
    out[RICH_OBS_INPUT_DIM - 2] = clean_f32(front_flags[0]);
    out[RICH_OBS_INPUT_DIM - 1] = clean_f32(front_flags[1]);
    out
}

/// Packs a rich 200D Zendo pure-history neural observation:
/// - `[0..24]`: base 24D Zendo history features
/// - `[24..56]`: 32D negative-koan distributions, contrasts, color-parity & relational-count features
/// - `[56..200]`: 6 × 24 recent labeled koan exact descriptors (zero `consistent_rules()` leak)
#[must_use]
pub fn pack_obs_rich_zendo(
    obs_features: &LatentVec,
    aux: &[f32; RICH_AUX_DIM],
    koan_slots: &[f32; RICH_PATCH_DIM],
) -> [f32; RICH_OBS_INPUT_DIM] {
    let mut out = [0.0f32; RICH_OBS_INPUT_DIM];
    for (dst, &src) in out.iter_mut().take(LATENT_DIM).zip(obs_features.iter()) {
        *dst = clean_f32(src);
    }
    for (dst, &src) in out[LATENT_DIM..LATENT_DIM + RICH_AUX_DIM]
        .iter_mut()
        .zip(aux.iter())
    {
        *dst = clean_f32(src);
    }
    for (dst, &src) in out[LATENT_DIM + RICH_AUX_DIM..]
        .iter_mut()
        .zip(koan_slots.iter())
    {
        *dst = clean_f32(src);
    }
    out
}

/// Packs legacy 49D input vector (`[24D features | 25D tile/13.0]`).
#[must_use]
pub fn pack_obs_input(obs_features: &LatentVec, local_patch: &[u8]) -> [f32; OBS_INPUT_DIM] {
    let mut out = [0.0f32; OBS_INPUT_DIM];
    for (dst, &src) in out.iter_mut().take(LATENT_DIM).zip(obs_features.iter()) {
        *dst = clean_f32(src);
    }
    for (i, &tile) in local_patch.iter().take(25).enumerate() {
        out[LATENT_DIM + i] = f32::from(tile.min(13)) / 13.0;
    }
    out
}

/// Packs either legacy 49D or rich 200D observation vectors to match `input_dim`.
#[must_use]
pub fn pack_obs_for_dim(
    input_dim: usize,
    obs_features: &LatentVec,
    local_patch: &[u8],
    rich_opt: Option<&[f32; RICH_OBS_INPUT_DIM]>,
) -> Vec<f32> {
    if input_dim == RICH_OBS_INPUT_DIM {
        if let Some(rich) = rich_opt {
            return rich.to_vec();
        }
        return pack_obs_rich_crafter(obs_features, &[0.0; RICH_AUX_DIM], local_patch, [0.0; 2])
            .to_vec();
    }
    let legacy = crate::checkpoint::pack_obs_input(obs_features, local_patch);
    let mut out = vec![0.0f32; input_dim];
    let n = input_dim.min(OBS_INPUT_DIM);
    out[..n].copy_from_slice(&legacy[..n]);
    out
}
