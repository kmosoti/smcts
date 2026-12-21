use super::{FeatureAtom, Koan, Piece, ZColor, ZOrientation, ZShape, ZSize, ZendoRule};
use std::collections::BTreeSet;

impl ZendoRule {
    fn collect_atoms(&self, atoms: &mut Vec<FeatureAtom>) {
        match *self {
            Self::SingleFeature(a) => atoms.push(a),
            Self::Conjunctive { first, second, .. } => {
                atoms.push(first);
                atoms.push(second);
            }
            Self::RelationalCount {
                primary, secondary, ..
            } => {
                atoms.push(primary);
                if let Some(s) = secondary {
                    atoms.push(s);
                }
            }
            Self::ParityAndColor {
                color,
                require_grounded,
                ..
            } => {
                atoms.push(FeatureAtom::Color(color));
                if require_grounded {
                    atoms.push(FeatureAtom::Grounded(true));
                }
            }
        }
    }

    fn canonical_piece_basis(r1: Self, r2: Self) -> Vec<Piece> {
        let mut atoms = Vec::new();
        r1.collect_atoms(&mut atoms);
        r2.collect_atoms(&mut atoms);

        let mut colors = BTreeSet::new();
        let mut sizes = BTreeSet::new();
        let mut shapes = BTreeSet::new();
        let mut orients = BTreeSet::new();
        let mut groundeds = BTreeSet::new();

        for a in atoms {
            match a {
                FeatureAtom::Color(c) => {
                    colors.insert(c);
                }
                FeatureAtom::Size(s) => {
                    sizes.insert(s);
                }
                FeatureAtom::Shape(sh) => {
                    shapes.insert(sh);
                }
                FeatureAtom::Orientation(o) => {
                    orients.insert(o);
                }
                FeatureAtom::Grounded(g) => {
                    groundeds.insert(g);
                }
            }
        }

        if let Some(&extra) = ZColor::ALL.iter().find(|c| !colors.contains(c)) {
            colors.insert(extra);
        }
        if let Some(&extra) = ZSize::ALL.iter().find(|s| !sizes.contains(s)) {
            sizes.insert(extra);
        }
        if let Some(&extra) = ZShape::ALL.iter().find(|sh| !shapes.contains(sh)) {
            shapes.insert(extra);
        }
        if let Some(&extra) = ZOrientation::ALL.iter().find(|o| !orients.contains(o)) {
            orients.insert(extra);
        }
        for g in [true, false] {
            if !groundeds.contains(&g) {
                groundeds.insert(g);
                break;
            }
        }

        let mut basis = Vec::new();
        for &color in &colors {
            for &size in &sizes {
                for &shape in &shapes {
                    for &orientation in &orients {
                        for &grounded in &groundeds {
                            basis.push(Piece {
                                color,
                                size,
                                shape,
                                orientation,
                                grounded,
                            });
                        }
                    }
                }
            }
        }
        basis
    }

    #[must_use]
    pub fn minimal_counterexample(r1: Self, r2: Self) -> Option<Koan> {
        if r1 == r2 {
            return None;
        }
        let basis = Self::canonical_piece_basis(r1, r2);
        let mut buf = Vec::with_capacity(4);
        for target_len in 1..=4 {
            if let Some(koan) = search_koan_len(&basis, 0, target_len, &mut buf, r1, r2) {
                return Some(koan);
            }
        }
        None
    }

    #[must_use]
    pub fn canonical_positive_example(self) -> Koan {
        let dummy = Self::SingleFeature(FeatureAtom::Color(ZColor::Yellow));
        let mut basis = Self::canonical_piece_basis(self, dummy);
        if basis.is_empty() {
            basis.push(Piece {
                color: ZColor::Red,
                size: ZSize::Small,
                shape: ZShape::Pyramid,
                orientation: ZOrientation::Upright,
                grounded: true,
            });
        }
        let mut buf = Vec::with_capacity(4);
        for target_len in 1..=4 {
            if let Some(koan) = search_positive_len(&basis, 0, target_len, &mut buf, self) {
                return koan;
            }
        }
        Koan {
            pieces: vec![basis[0]],
        }
    }
}

fn search_koan_len(
    basis: &[Piece],
    start: usize,
    target_len: usize,
    buf: &mut Vec<Piece>,
    r1: ZendoRule,
    r2: ZendoRule,
) -> Option<Koan> {
    if buf.len() == target_len {
        let koan = Koan {
            pieces: buf.clone(),
        };
        if r1.matches(&koan) != r2.matches(&koan) {
            return Some(koan);
        }
        return None;
    }
    for idx in start..basis.len() {
        buf.push(basis[idx]);
        if let Some(found) = search_koan_len(basis, idx, target_len, buf, r1, r2) {
            return Some(found);
        }
        buf.pop();
    }
    None
}

fn search_positive_len(
    basis: &[Piece],
    start: usize,
    target_len: usize,
    buf: &mut Vec<Piece>,
    rule: ZendoRule,
) -> Option<Koan> {
    if buf.len() == target_len {
        let koan = Koan {
            pieces: buf.clone(),
        };
        if rule.matches(&koan) {
            return Some(koan);
        }
        return None;
    }
    for idx in start..basis.len() {
        buf.push(basis[idx]);
        if let Some(found) = search_positive_len(basis, idx, target_len, buf, rule) {
            return Some(found);
        }
        buf.pop();
    }
    None
}
