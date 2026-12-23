use crate::config::{AblationConfig, ControlMode, EnvKind, TaskKind, ZendoMaskMode};
use crate::neural_backend::NeuralRunOptions;

pub fn parse_tasks_csv(raw: &str) -> Result<Vec<TaskKind>, String> {
    let mut out = Vec::new();
    for tok in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        match tok.to_ascii_lowercase().as_str() {
            "all" => out.extend(TaskKind::all_tasks()),
            "phase0" => out.extend(TaskKind::phase0_tasks()),
            "crafter" => {
                out.extend(
                    TaskKind::all_tasks()
                        .into_iter()
                        .filter(|t| t.env() == EnvKind::Crafter),
                );
            }
            "zendo" => {
                out.extend(
                    TaskKind::all_tasks()
                        .into_iter()
                        .filter(|t| t.env() == EnvKind::Zendo),
                );
            }
            other => {
                let parsed = TaskKind::parse(EnvKind::Crafter, other)
                    .or_else(|| TaskKind::parse(EnvKind::Zendo, other))
                    .ok_or_else(|| format!("unknown task in --tasks: {tok}"))?;
                out.push(parsed);
            }
        }
    }
    if out.is_empty() {
        return Err("--tasks produced empty task list".to_string());
    }
    Ok(out)
}

pub fn parse_arms_csv(raw: &str) -> Result<Vec<String>, String> {
    let out: Vec<String> = raw
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_ascii_uppercase)
        .collect();
    if out.is_empty() {
        return Err("--arms produced empty arm list".to_string());
    }
    Ok(out)
}

pub fn resolve_arm(
    name: &str,
    base_opts: NeuralRunOptions,
    den_w: f32,
) -> Result<(AblationConfig, NeuralRunOptions), String> {
    let eff_den = if den_w > 0.0 { den_w } else { 1.0 };
    match name {
        "B0" | "B1" | "A1" | "A2" | "A3" | "C1" | "C2" | "D1" | "D2" => {
            let cfg = AblationConfig::parse(name)
                .ok_or_else(|| format!("unknown ablation arm: {name}"))?;
            Ok((cfg, base_opts))
        }
        "D2_ANNEALED" => Ok((
            AblationConfig::D2,
            NeuralRunOptions {
                annealed: true,
                ..base_opts
            },
        )),
        "B0_UNTRAINED" => Ok((
            AblationConfig::B0,
            NeuralRunOptions {
                control_mode: ControlMode::Untrained,
                label_override: Some("B0_UNTRAINED"),
                ..base_opts
            },
        )),
        "RANDOM_STEP" => Ok((
            AblationConfig::B0,
            NeuralRunOptions {
                control_mode: ControlMode::RandomStep,
                label_override: Some("RANDOM_STEP"),
                ..base_opts
            },
        )),
        "S1_ANCHOR" => Ok((
            AblationConfig::B0,
            NeuralRunOptions {
                use_anchor: Some(true),
                use_exclusions: Some(false),
                use_hints: Some(false),
                label_override: Some("S1_ANCHOR"),
                ..base_opts
            },
        )),
        "S2_EXCL" => Ok((
            AblationConfig::A3,
            NeuralRunOptions {
                use_anchor: Some(false),
                use_exclusions: Some(true),
                use_hints: Some(false),
                label_override: Some("S2_EXCL"),
                ..base_opts
            },
        )),
        "S3_HINTS" => Ok((
            AblationConfig::B0,
            NeuralRunOptions {
                use_anchor: Some(false),
                use_exclusions: Some(false),
                use_hints: Some(true),
                label_override: Some("S3_HINTS"),
                ..base_opts
            },
        )),
        "S12_ANCHOR_EXCL" => Ok((
            AblationConfig::A3,
            NeuralRunOptions {
                use_anchor: Some(true),
                use_exclusions: Some(true),
                use_hints: Some(false),
                label_override: Some("S12_ANCHOR_EXCL"),
                ..base_opts
            },
        )),
        "S13_ANCHOR_HINTS" => Ok((
            AblationConfig::B0,
            NeuralRunOptions {
                use_anchor: Some(true),
                use_exclusions: Some(false),
                use_hints: Some(true),
                label_override: Some("S13_ANCHOR_HINTS"),
                ..base_opts
            },
        )),
        "S23_EXCL_HINTS" => Ok((
            AblationConfig::A3,
            NeuralRunOptions {
                use_anchor: Some(false),
                use_exclusions: Some(true),
                use_hints: Some(true),
                label_override: Some("S23_EXCL_HINTS"),
                ..base_opts
            },
        )),
        "RANDOM" => Ok((
            AblationConfig::A3,
            NeuralRunOptions {
                control_mode: ControlMode::Random,
                label_override: Some("RANDOM"),
                ..base_opts
            },
        )),
        "UNTRAINED" => Ok((
            AblationConfig::A3,
            NeuralRunOptions {
                control_mode: ControlMode::Untrained,
                label_override: Some("UNTRAINED"),
                ..base_opts
            },
        )),
        "NO_ENERGY" => Ok((
            AblationConfig::A3,
            NeuralRunOptions {
                control_mode: ControlMode::NoEnergy,
                denoiser_weight: 0.0,
                potential_shaping: false,
                label_override: Some("NO_ENERGY"),
                ..base_opts
            },
        )),
        "ORACLE" => Ok((
            AblationConfig::A3,
            NeuralRunOptions {
                control_mode: ControlMode::Oracle,
                label_override: Some("ORACLE"),
                ..base_opts
            },
        )),
        "DENOISER_NO_ENERGY" => Ok((
            AblationConfig::A3,
            NeuralRunOptions {
                control_mode: ControlMode::NoEnergy,
                denoiser_weight: eff_den,
                potential_shaping: false,
                label_override: Some("DENOISER_NO_ENERGY"),
                ..base_opts
            },
        )),
        "POTENTIAL_DENOISER" => Ok((
            AblationConfig::A3,
            NeuralRunOptions {
                control_mode: ControlMode::NoEnergy,
                denoiser_weight: eff_den,
                potential_shaping: true,
                label_override: Some("POTENTIAL_DENOISER"),
                ..base_opts
            },
        )),
        "B0_MASKED" => Ok((
            AblationConfig::B0,
            NeuralRunOptions {
                zendo_mask: ZendoMaskMode::RefutedOnly,
                label_override: Some("B0_MASKED"),
                ..base_opts
            },
        )),
        "A3_MASKED" => Ok((
            AblationConfig::A3,
            NeuralRunOptions {
                zendo_mask: ZendoMaskMode::RefutedOnly,
                label_override: Some("A3_MASKED"),
                ..base_opts
            },
        )),
        "UNTRAINED_MASKED" => Ok((
            AblationConfig::A3,
            NeuralRunOptions {
                control_mode: ControlMode::Untrained,
                zendo_mask: ZendoMaskMode::RefutedOnly,
                label_override: Some("UNTRAINED_MASKED"),
                ..base_opts
            },
        )),
        "RANDOM_MASKED" => Ok((
            AblationConfig::A3,
            NeuralRunOptions {
                control_mode: ControlMode::Random,
                zendo_mask: ZendoMaskMode::RefutedOnly,
                label_override: Some("RANDOM_MASKED"),
                ..base_opts
            },
        )),
        "CLUE_RANDOM" => Ok((
            AblationConfig::B0,
            NeuralRunOptions {
                control_mode: ControlMode::Random,
                zendo_mask: ZendoMaskMode::ClueConsistent,
                label_override: Some("CLUE_RANDOM"),
                ..base_opts
            },
        )),
        other => Err(format!("unknown arm in --arms: {other}")),
    }
}

pub fn build_neural_schedule(
    base_opts: NeuralRunOptions,
    include_controls: bool,
    ckpt_denoiser_weight: f32,
    req_denoiser_weight: f32,
    arms: &[String],
) -> Result<Vec<(AblationConfig, NeuralRunOptions)>, String> {
    if !arms.is_empty() {
        return arms
            .iter()
            .map(|name| resolve_arm(name, base_opts, req_denoiser_weight))
            .collect();
    }
    let mut schedule: Vec<(AblationConfig, NeuralRunOptions)> = AblationConfig::ALL
        .iter()
        .map(|&c| (c, base_opts))
        .collect();
    schedule.push(resolve_arm("D2_ANNEALED", base_opts, req_denoiser_weight)?);
    if include_controls {
        for lbl in ["RANDOM", "UNTRAINED", "NO_ENERGY", "ORACLE"] {
            schedule.push(resolve_arm(lbl, base_opts, req_denoiser_weight)?);
        }
        if ckpt_denoiser_weight > 0.0 || req_denoiser_weight > 0.0 {
            schedule.push(resolve_arm(
                "DENOISER_NO_ENERGY",
                base_opts,
                req_denoiser_weight,
            )?);
        }
        schedule.push(resolve_arm(
            "POTENTIAL_DENOISER",
            base_opts,
            req_denoiser_weight,
        )?);
    }
    Ok(schedule)
}
