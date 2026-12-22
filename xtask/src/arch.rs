use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const MAX_LOC: usize = 350;

struct CrateSpec {
    rel: &'static str,
    name: &'static str,
    allowed_ws: &'static [&'static str],
    allowed_ext: &'static [&'static str],
    allowed_dev: &'static [&'static str],
    require_no_std: bool,
    require_forbid_unsafe: bool,
}

const CRATES: &[CrateSpec] = &[
    CrateSpec {
        rel: "crates/smcts-core",
        name: "smcts-core",
        allowed_ws: &[],
        allowed_ext: &[],
        allowed_dev: &["proptest", "trybuild", "varisat"],
        require_no_std: true,
        require_forbid_unsafe: true,
    },
    CrateSpec {
        rel: "crates/smcts-verifier",
        name: "smcts-verifier",
        allowed_ws: &[],
        allowed_ext: &["rand", "rand_chacha", "serde"],
        allowed_dev: &["proptest"],
        require_no_std: false,
        require_forbid_unsafe: false,
    },
    CrateSpec {
        rel: "crates/smcts-jepa",
        name: "smcts-jepa",
        allowed_ws: &[],
        allowed_ext: &["burn", "rand", "rand_chacha", "serde"],
        allowed_dev: &["proptest"],
        require_no_std: false,
        require_forbid_unsafe: false,
    },
    CrateSpec {
        rel: "crates/smcts-bridge",
        name: "smcts-bridge",
        allowed_ws: &["smcts-core"],
        allowed_ext: &[],
        allowed_dev: &["proptest"],
        require_no_std: false,
        require_forbid_unsafe: true,
    },
    CrateSpec {
        rel: "crates/smcts-harness",
        name: "smcts-harness",
        allowed_ws: &["smcts-core", "smcts-bridge", "smcts-verifier", "smcts-jepa"],
        allowed_ext: &["rand", "rand_chacha", "serde", "serde_json"],
        allowed_dev: &["proptest"],
        require_no_std: false,
        require_forbid_unsafe: false,
    },
    CrateSpec {
        rel: "xtask",
        name: "xtask",
        allowed_ws: &[],
        allowed_ext: &[],
        allowed_dev: &[],
        require_no_std: false,
        require_forbid_unsafe: false,
    },
];

struct DepEdge {
    name: String,
    is_dev: bool,
}

struct MetaPkg {
    name: String,
    deps: Vec<DepEdge>,
}

fn find_matching_bracket(s: &str, open_idx: usize, open: u8, close: u8) -> Option<usize> {
    let mut depth = 0usize;
    let mut in_str = false;
    let mut escape = false;
    for (i, &b) in s.as_bytes().iter().enumerate().skip(open_idx) {
        if in_str {
            if escape {
                escape = false;
            } else if b == b'\\' {
                escape = true;
            } else if b == b'"' {
                in_str = false;
            }
            continue;
        }
        if b == b'"' {
            in_str = true;
        } else if b == open {
            depth += 1;
        } else if b == close {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
    }
    None
}

fn json_str_field(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\":\"");
    let start = obj.find(&pat)? + pat.len();
    let end = obj[start..].find('"')?;
    Some(obj[start..start + end].to_string())
}

fn parse_cargo_metadata(root: &Path) -> Result<Vec<MetaPkg>, String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let out = Command::new(cargo)
        .args(["metadata", "--locked", "--format-version", "1", "--no-deps"])
        .current_dir(root)
        .output()
        .map_err(|e| format!("cargo metadata: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let json = String::from_utf8_lossy(&out.stdout);
    let pkgs_key = json.find("\"packages\":[").ok_or("missing packages")?;
    let arr_start = pkgs_key + "\"packages\":".len();
    let arr_end = find_matching_bracket(&json, arr_start, b'[', b']').ok_or("unclosed packages")?;
    let arr = &json[arr_start + 1..arr_end];

    let mut pkgs = Vec::new();
    let mut idx = 0usize;
    while let Some(rel) = arr[idx..].find('{') {
        let obj_start = idx + rel;
        let obj_end =
            find_matching_bracket(arr, obj_start, b'{', b'}').ok_or("unclosed package")?;
        let obj = &arr[obj_start..=obj_end];
        let name = json_str_field(obj, "name").ok_or("package missing name")?;
        let mut deps = Vec::new();
        if let Some(dpos) = obj.find("\"dependencies\":[") {
            let d_start = dpos + "\"dependencies\":".len();
            let d_end =
                find_matching_bracket(obj, d_start, b'[', b']').ok_or("unclosed dependencies")?;
            let d_arr = &obj[d_start + 1..d_end];
            let mut di = 0usize;
            while let Some(dr) = d_arr[di..].find('{') {
                let ds = di + dr;
                let de = find_matching_bracket(d_arr, ds, b'{', b'}').ok_or("unclosed dep")?;
                let d_obj = &d_arr[ds..=de];
                if let Some(dname) = json_str_field(d_obj, "name") {
                    let is_dev = json_str_field(d_obj, "kind").as_deref() == Some("dev");
                    deps.push(DepEdge {
                        name: dname,
                        is_dev,
                    });
                }
                di = de + 1;
            }
        }
        pkgs.push(MetaPkg { name, deps });
        idx = obj_end + 1;
    }
    Ok(pkgs)
}

fn check_member_lints(manifest_text: &str, rel: &str) -> Result<(), String> {
    if manifest_text.contains("[lints.rust]") {
        return Err(format!(
            "FORBIDDEN [member-lint-override]: {rel}/Cargo.toml defines [lints.rust]"
        ));
    }
    let mut in_lints = false;
    let mut has_ws = false;
    for raw in manifest_text.lines() {
        let line = raw.trim();
        if line.starts_with('[') {
            in_lints = line == "[lints]";
            continue;
        }
        if in_lints && line.starts_with("workspace") && line.contains("true") {
            has_ws = true;
        }
    }
    if !has_ws {
        return Err(format!(
            "FORBIDDEN [missing-workspace-lints]: {rel}/Cargo.toml must set `[lints] workspace = true`"
        ));
    }
    Ok(())
}

fn scan_rs_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    if !dir.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.is_dir() {
            scan_rs_files(&path, out)?;
        } else if path.extension().and_then(|s| s.to_str()) == Some("rs") {
            out.push(path);
        }
    }
    Ok(())
}

fn scan_rs_policies(root: &Path, file: &Path, errors: &mut Vec<String>) -> Result<(), String> {
    let text = fs::read_to_string(file).map_err(|e| e.to_string())?;
    let rel = file.strip_prefix(root).unwrap_or(file).display();
    let lines = text.lines().count();
    if lines > MAX_LOC {
        errors.push(format!(
            "SIZE [max-loc-exceeded]: {rel} has {lines} lines (limit {MAX_LOC})"
        ));
    }
    let unsafe_needles = [
        concat!("allow(", "unsafe_code"),
        concat!("expect(", "unsafe_code"),
        concat!("unsafe", "{"),
        concat!("unsafe", " {"),
        concat!("unsafe", " fn"),
        concat!("unsafe", " impl"),
        concat!("unsafe", " trait"),
    ];
    for needle in unsafe_needles {
        if text.contains(needle) {
            errors.push(format!(
                "UNSAFE [forbidden-unsafe]: {rel} contains `{needle}`"
            ));
        }
    }
    for banned in [concat!("Hash", "Map"), concat!("Hash", "Set")] {
        if text.contains(banned) {
            errors.push(format!(
                "DETERMINISM [banned-hash-collection]: {rel} uses `{banned}`"
            ));
        }
    }
    Ok(())
}

pub fn run(root: &Path) -> Result<(), String> {
    let pkgs = parse_cargo_metadata(root)?;
    let mut seen_names = BTreeSet::new();
    let mut errors = Vec::new();
    let ws_names: BTreeSet<&str> = CRATES.iter().map(|c| c.name).collect();

    for pkg in &pkgs {
        seen_names.insert(pkg.name.as_str());
        let Some(spec) = CRATES.iter().find(|c| c.name == pkg.name) else {
            errors.push(format!("FORBIDDEN [unknown-member]: `{}`", pkg.name));
            continue;
        };
        for dep in &pkg.deps {
            let d = dep.name.as_str();
            if ws_names.contains(d) {
                if !spec.allowed_ws.contains(&d) {
                    errors.push(format!(
                        "FORBIDDEN [dependency-violation]: {} depends on workspace crate `{d}`",
                        spec.name
                    ));
                }
            } else if dep.is_dev {
                if !spec.allowed_dev.contains(&d) {
                    errors.push(format!(
                        "IMPURE [unexpected-dev-dep]: {} depends on dev crate `{d}`",
                        spec.name
                    ));
                }
            } else if !spec.allowed_ext.contains(&d) {
                errors.push(format!(
                    "IMPURE [unexpected-external-dep]: {} depends on external crate `{d}`",
                    spec.name
                ));
            }
        }
    }

    for spec in CRATES {
        if !seen_names.contains(spec.name) {
            errors.push(format!("MISSING [crate-missing]: {}", spec.name));
            continue;
        }
        let manifest = fs::read_to_string(root.join(spec.rel).join("Cargo.toml"))
            .map_err(|e| e.to_string())?;
        if let Err(e) = check_member_lints(&manifest, spec.rel) {
            errors.push(e);
        }
        let lib_rs = root.join(spec.rel).join("src/lib.rs");
        if lib_rs.exists() {
            let entry = fs::read_to_string(&lib_rs).map_err(|e| e.to_string())?;
            if spec.require_no_std
                && (!entry.contains("#![no_std]") || !entry.contains("extern crate alloc;"))
            {
                errors.push(format!("IMPURE [missing-no-std-alloc]: {}", spec.rel));
            }
            if spec.require_forbid_unsafe && !entry.contains("#![forbid(unsafe_code)]") {
                errors.push(format!("IMPURE [missing-forbid-unsafe]: {}", spec.rel));
            }
        }
    }

    let mut rs_files = Vec::new();
    scan_rs_files(&root.join("crates"), &mut rs_files)?;
    scan_rs_files(&root.join("xtask"), &mut rs_files)?;
    for file in rs_files {
        scan_rs_policies(root, &file, &mut errors)?;
    }

    if errors.is_empty() {
        println!(
            "arch: ok ({} crates checked, <= {MAX_LOC} LOC)",
            CRATES.len()
        );
        Ok(())
    } else {
        Err(errors.join("\n"))
    }
}
