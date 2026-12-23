use crate::sha256::Sha256Hasher;
use smcts_jepa::RICH_OBS_INPUT_DIM;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::Path;

pub const BIN_SHARD_MAGIC: [u8; 8] = *b"SMCTSBN1";
pub const BIN_SHARD_VERSION: u32 = 1;
pub const BIN_OBS_DIM: u32 = RICH_OBS_INPUT_DIM as u32;
pub const Q12_SCALE: f32 = 4096.0;
pub const FLAG_FEASIBLE: u8 = 0x01;
pub const FLAG_TERMINAL: u8 = 0x02;
pub const FLAG_CONTRASTIVE: u8 = 0x04;
pub const BIN_HEADER_BYTES: usize = 16;
pub const BIN_RECORD_BYTES: usize = 44 + 2 * RICH_OBS_INPUT_DIM * 2;

#[derive(Debug, Clone, PartialEq)]
pub struct RichTrajectoryRecord {
    pub episode_id: u64,
    pub seed: u64,
    pub step: u16,
    pub action: u16,
    pub teacher_action: u16,
    pub domain_id: u8,
    pub flags: u8,
    pub reward: f32,
    pub progress: f32,
    pub delta_progress: f32,
    pub mc_return: f32,
    pub next_mc_return: f32,
    pub obs: [f32; RICH_OBS_INPUT_DIM],
    pub next_obs: [f32; RICH_OBS_INPUT_DIM],
}

impl RichTrajectoryRecord {
    #[must_use]
    pub const fn is_feasible(&self) -> bool {
        (self.flags & FLAG_FEASIBLE) != 0
    }
    #[must_use]
    pub const fn is_terminal(&self) -> bool {
        (self.flags & FLAG_TERMINAL) != 0
    }
    #[must_use]
    pub const fn is_contrastive(&self) -> bool {
        (self.flags & FLAG_CONTRASTIVE) != 0
    }
}

#[inline]
fn quantize_q12(v: f32) -> i16 {
    if !v.is_finite() {
        return 0;
    }
    (v.clamp(-7.99, 7.99) * Q12_SCALE).round() as i16
}

#[inline]
fn dequantize_q12(q: i16) -> f32 {
    f32::from(q) / Q12_SCALE
}

fn encode_record(r: &RichTrajectoryRecord, buf: &mut [u8; BIN_RECORD_BYTES]) {
    buf[0..8].copy_from_slice(&r.episode_id.to_le_bytes());
    buf[8..16].copy_from_slice(&r.seed.to_le_bytes());
    buf[16..18].copy_from_slice(&r.step.to_le_bytes());
    buf[18..20].copy_from_slice(&r.action.to_le_bytes());
    buf[20..22].copy_from_slice(&r.teacher_action.to_le_bytes());
    buf[22] = r.domain_id;
    buf[23] = r.flags;
    buf[24..28].copy_from_slice(&r.reward.to_le_bytes());
    buf[28..32].copy_from_slice(&r.progress.to_le_bytes());
    buf[32..36].copy_from_slice(&r.delta_progress.to_le_bytes());
    buf[36..40].copy_from_slice(&r.mc_return.to_le_bytes());
    buf[40..44].copy_from_slice(&r.next_mc_return.to_le_bytes());
    let mut off = 44;
    for &v in &r.obs {
        buf[off..off + 2].copy_from_slice(&quantize_q12(v).to_le_bytes());
        off += 2;
    }
    for &v in &r.next_obs {
        buf[off..off + 2].copy_from_slice(&quantize_q12(v).to_le_bytes());
        off += 2;
    }
}

fn decode_record(buf: &[u8; BIN_RECORD_BYTES]) -> RichTrajectoryRecord {
    let episode_id = u64::from_le_bytes(buf[0..8].try_into().unwrap_or([0; 8]));
    let seed = u64::from_le_bytes(buf[8..16].try_into().unwrap_or([0; 8]));
    let step = u16::from_le_bytes([buf[16], buf[17]]);
    let action = u16::from_le_bytes([buf[18], buf[19]]);
    let teacher_action = u16::from_le_bytes([buf[20], buf[21]]);
    let domain_id = buf[22];
    let flags = buf[23];
    let reward = f32::from_le_bytes(buf[24..28].try_into().unwrap_or([0; 4]));
    let progress = f32::from_le_bytes(buf[28..32].try_into().unwrap_or([0; 4]));
    let delta_progress = f32::from_le_bytes(buf[32..36].try_into().unwrap_or([0; 4]));
    let mc_return = f32::from_le_bytes(buf[36..40].try_into().unwrap_or([0; 4]));
    let next_mc_return = f32::from_le_bytes(buf[40..44].try_into().unwrap_or([0; 4]));
    let mut obs = [0.0f32; RICH_OBS_INPUT_DIM];
    let mut next_obs = [0.0f32; RICH_OBS_INPUT_DIM];
    let mut off = 44;
    for slot in &mut obs {
        *slot = dequantize_q12(i16::from_le_bytes([buf[off], buf[off + 1]]));
        off += 2;
    }
    for slot in &mut next_obs {
        *slot = dequantize_q12(i16::from_le_bytes([buf[off], buf[off + 1]]));
        off += 2;
    }
    RichTrajectoryRecord {
        episode_id,
        seed,
        step,
        action,
        teacher_action,
        domain_id,
        flags,
        reward,
        progress,
        delta_progress,
        mc_return,
        next_mc_return,
        obs,
        next_obs,
    }
}

pub struct BinShardWriter {
    writer: BufWriter<File>,
    hasher: Sha256Hasher,
    count: usize,
    scratch: [u8; BIN_RECORD_BYTES],
}

impl BinShardWriter {
    pub fn create(path: &Path) -> Result<Self, String> {
        let f = File::create(path).map_err(|e| format!("create {}: {e}", path.display()))?;
        let mut writer = BufWriter::with_capacity(256 * 1024, f);
        let mut header = [0u8; BIN_HEADER_BYTES];
        header[0..8].copy_from_slice(&BIN_SHARD_MAGIC);
        header[8..12].copy_from_slice(&BIN_SHARD_VERSION.to_le_bytes());
        header[12..16].copy_from_slice(&BIN_OBS_DIM.to_le_bytes());
        writer
            .write_all(&header)
            .map_err(|e| format!("write header {}: {e}", path.display()))?;
        let mut hasher = Sha256Hasher::new();
        hasher.update(&header);
        Ok(Self {
            writer,
            hasher,
            count: 0,
            scratch: [0u8; BIN_RECORD_BYTES],
        })
    }

    pub fn write_record(&mut self, r: &RichTrajectoryRecord) -> Result<(), String> {
        encode_record(r, &mut self.scratch);
        self.writer
            .write_all(&self.scratch)
            .map_err(|e| format!("write bin record: {e}"))?;
        self.hasher.update(&self.scratch);
        self.count += 1;
        Ok(())
    }

    pub fn finish(mut self) -> Result<(usize, String), String> {
        self.writer
            .flush()
            .map_err(|e| format!("flush bin shard: {e}"))?;
        Ok((self.count, self.hasher.finalize_hex()))
    }
}

pub fn read_bin_shard(
    path: &Path,
    max_records: Option<usize>,
) -> Result<Vec<RichTrajectoryRecord>, String> {
    let f = File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let file_len = f.metadata().map(|m| m.len() as usize).unwrap_or(0);
    let mut reader = BufReader::with_capacity(256 * 1024, f);
    let mut header = [0u8; BIN_HEADER_BYTES];
    reader
        .read_exact(&mut header)
        .map_err(|e| format!("read header {}: {e}", path.display()))?;
    if header[0..8] != BIN_SHARD_MAGIC {
        return Err(format!("invalid bin shard magic in {}", path.display()));
    }
    let ver = u32::from_le_bytes(header[8..12].try_into().unwrap_or([0; 4]));
    let dim = u32::from_le_bytes(header[12..16].try_into().unwrap_or([0; 4]));
    if ver != BIN_SHARD_VERSION || dim != BIN_OBS_DIM {
        return Err(format!(
            "unsupported bin shard version={ver} obs_dim={dim} in {}",
            path.display()
        ));
    }
    let est = file_len.saturating_sub(BIN_HEADER_BYTES) / BIN_RECORD_BYTES;
    let cap = max_records.map_or(est, |m| m.min(est));
    let mut out = Vec::with_capacity(cap);
    let mut buf = [0u8; BIN_RECORD_BYTES];
    loop {
        if let Some(lim) = max_records
            && out.len() >= lim
        {
            break;
        }
        match reader.read_exact(&mut buf) {
            Ok(()) => out.push(decode_record(&buf)),
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(e) => return Err(format!("read bin record {}: {e}", path.display())),
        }
    }
    Ok(out)
}

#[cfg(feature = "neural-burn")]
pub type LoadedRichSplit = (
    Vec<smcts_jepa::neural_train::RichTrainSample>,
    Vec<(u64, u16, u8)>,
    Vec<u64>,
    usize,
);

#[cfg(feature = "neural-burn")]
pub fn load_rich_split_from_dir(
    dir: &Path,
    stem: &str,
    max_records: Option<usize>,
) -> Result<LoadedRichSplit, String> {
    let bin_path = dir.join(format!("{stem}.bin"));
    if bin_path.exists() {
        let recs = read_bin_shard(&bin_path, max_records)?;
        let mut samples = Vec::with_capacity(recs.len());
        let mut meta = Vec::with_capacity(recs.len());
        let mut seeds = Vec::with_capacity(recs.len());
        for r in recs {
            meta.push((r.episode_id, r.step, r.domain_id));
            seeds.push(r.seed);
            samples.push(smcts_jepa::neural_train::RichTrainSample {
                obs: r.obs.to_vec(),
                action: usize::from(r.action),
                next_obs: r.next_obs.to_vec(),
                reward: r.reward,
                progress: r.progress,
                feasible: r.is_feasible(),
                delta_progress: r.delta_progress,
                domain_id: r.domain_id,
                mc_return: r.mc_return,
                next_mc_return: r.next_mc_return,
                has_value_target: !r.is_contrastive(),
                teacher_action: if r.teacher_action == u16::MAX {
                    None
                } else {
                    Some(usize::from(r.teacher_action))
                },
            });
        }
        return Ok((samples, meta, seeds, RICH_OBS_INPUT_DIM));
    }
    let jsonl_path = dir.join(format!("{stem}.jsonl"));
    use std::io::BufRead as _;
    let f = File::open(&jsonl_path).map_err(|e| format!("open {}: {e}", jsonl_path.display()))?;
    let reader = BufReader::with_capacity(256 * 1024, f);
    let mut samples = Vec::new();
    let mut meta = Vec::new();
    let mut seeds = Vec::new();
    for line_res in reader.lines() {
        let line = line_res.map_err(|e| format!("read {}: {e}", jsonl_path.display()))?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(lim) = max_records
            && samples.len() >= lim
        {
            break;
        }
        let r: crate::harvest::TrajectoryRecord = serde_json::from_str(&line)
            .map_err(|e| format!("parse {}: {e}", jsonl_path.display()))?;
        let dom = if r.domain_id != 0 {
            r.domain_id
        } else {
            u8::from(r.env == "zendo")
        };
        meta.push((r.episode_id, r.step, dom));
        seeds.push(r.seed);
        samples.push(smcts_jepa::neural_train::RichTrainSample {
            obs: smcts_jepa::pack_obs_input(&r.obs_features, &r.local_patch).to_vec(),
            action: r.action,
            next_obs: smcts_jepa::pack_obs_input(&r.next_obs_features, &r.next_local_patch)
                .to_vec(),
            reward: r.reward,
            progress: r.progress,
            feasible: r.feasible,
            delta_progress: r.delta_progress,
            domain_id: dom,
            mc_return: r.reward,
            next_mc_return: 0.0,
            has_value_target: false,
            teacher_action: None,
        });
    }
    Ok((samples, meta, seeds, smcts_jepa::OBS_INPUT_DIM))
}
