use super::{FeatureAtom, Koan, ZColor, ZOrientation, ZShape, ZSize, ZendoRule, ZendoRuleFamily};

impl ZendoRule {
    #[must_use]
    pub fn matches(&self, koan: &Koan) -> bool {
        if !koan.is_valid() {
            return false;
        }
        match *self {
            Self::SingleFeature(atom) => koan.pieces.iter().any(|p| atom.matches_piece(p)),
            Self::Conjunctive {
                first,
                second,
                same_piece,
            } => {
                if same_piece {
                    koan.pieces
                        .iter()
                        .any(|p| first.matches_piece(p) && second.matches_piece(p))
                } else {
                    koan.pieces.iter().any(|p| first.matches_piece(p))
                        && koan.pieces.iter().any(|p| second.matches_piece(p))
                }
            }
            Self::RelationalCount {
                primary,
                secondary,
                min_count,
            } => {
                let c1 = koan
                    .pieces
                    .iter()
                    .filter(|p| primary.matches_piece(p))
                    .count();
                match secondary {
                    Some(rhs) => {
                        let c2 = koan.pieces.iter().filter(|p| rhs.matches_piece(p)).count();
                        c1 > c2
                    }
                    None => c1 >= usize::from(min_count),
                }
            }
            Self::ParityAndColor {
                color,
                even_count,
                require_grounded,
            } => {
                let count = koan
                    .pieces
                    .iter()
                    .filter(|p| p.color == color && (!require_grounded || p.grounded))
                    .count();
                (count % 2 == 0) == even_count
            }
        }
    }

    #[must_use]
    pub const fn family(self) -> ZendoRuleFamily {
        match self {
            Self::SingleFeature(_) => ZendoRuleFamily::SingleFeature,
            Self::Conjunctive { .. } => ZendoRuleFamily::Conjunctive,
            Self::RelationalCount { .. } => ZendoRuleFamily::RelationalCount,
            Self::ParityAndColor { .. } => ZendoRuleFamily::ParityAndColor,
        }
    }

    #[must_use]
    pub fn rules_for_family(family: ZendoRuleFamily) -> Vec<Self> {
        let mut out = Vec::new();
        match family {
            ZendoRuleFamily::SingleFeature => {
                for c in ZColor::ALL {
                    out.push(Self::SingleFeature(FeatureAtom::Color(c)));
                }
                for s in ZSize::ALL {
                    out.push(Self::SingleFeature(FeatureAtom::Size(s)));
                }
                for sh in ZShape::ALL {
                    out.push(Self::SingleFeature(FeatureAtom::Shape(sh)));
                }
                for o in ZOrientation::ALL {
                    out.push(Self::SingleFeature(FeatureAtom::Orientation(o)));
                }
                for g in [true, false] {
                    out.push(Self::SingleFeature(FeatureAtom::Grounded(g)));
                }
            }
            ZendoRuleFamily::Conjunctive => {
                for c in [ZColor::Red, ZColor::Blue] {
                    for sh in ZShape::ALL {
                        for same_piece in [true, false] {
                            out.push(Self::Conjunctive {
                                first: FeatureAtom::Color(c),
                                second: FeatureAtom::Shape(sh),
                                same_piece,
                            });
                        }
                    }
                }
                for s in [ZSize::Small, ZSize::Large] {
                    for o in [ZOrientation::Upright, ZOrientation::Tilted] {
                        for same_piece in [true, false] {
                            out.push(Self::Conjunctive {
                                first: FeatureAtom::Size(s),
                                second: FeatureAtom::Orientation(o),
                                same_piece,
                            });
                        }
                    }
                }
                for sh in [ZShape::Pyramid, ZShape::Wedge] {
                    for same_piece in [true, false] {
                        out.push(Self::Conjunctive {
                            first: FeatureAtom::Shape(sh),
                            second: FeatureAtom::Grounded(true),
                            same_piece,
                        });
                    }
                }
            }
            ZendoRuleFamily::RelationalCount => {
                for primary in [
                    FeatureAtom::Color(ZColor::Red),
                    FeatureAtom::Color(ZColor::Blue),
                    FeatureAtom::Size(ZSize::Large),
                    FeatureAtom::Shape(ZShape::Pyramid),
                    FeatureAtom::Grounded(true),
                ] {
                    for min_count in [2u8, 3u8] {
                        out.push(Self::RelationalCount {
                            primary,
                            secondary: None,
                            min_count,
                        });
                    }
                }
                let pairs = [
                    (
                        FeatureAtom::Color(ZColor::Red),
                        FeatureAtom::Color(ZColor::Blue),
                    ),
                    (
                        FeatureAtom::Color(ZColor::Blue),
                        FeatureAtom::Color(ZColor::Yellow),
                    ),
                    (
                        FeatureAtom::Size(ZSize::Large),
                        FeatureAtom::Size(ZSize::Small),
                    ),
                    (
                        FeatureAtom::Shape(ZShape::Pyramid),
                        FeatureAtom::Shape(ZShape::Block),
                    ),
                    (
                        FeatureAtom::Orientation(ZOrientation::Upright),
                        FeatureAtom::Orientation(ZOrientation::Tilted),
                    ),
                    (FeatureAtom::Grounded(true), FeatureAtom::Grounded(false)),
                ];
                for (primary, secondary) in pairs {
                    out.push(Self::RelationalCount {
                        primary,
                        secondary: Some(secondary),
                        min_count: 0,
                    });
                }
            }
            ZendoRuleFamily::ParityAndColor => {
                for color in ZColor::ALL {
                    for even_count in [true, false] {
                        for require_grounded in [true, false] {
                            out.push(Self::ParityAndColor {
                                color,
                                even_count,
                                require_grounded,
                            });
                        }
                    }
                }
            }
        }
        out
    }

    #[must_use]
    pub fn all_rules() -> Vec<Self> {
        let mut out = Vec::new();
        for fam in [
            ZendoRuleFamily::SingleFeature,
            ZendoRuleFamily::Conjunctive,
            ZendoRuleFamily::RelationalCount,
            ZendoRuleFamily::ParityAndColor,
        ] {
            out.extend(Self::rules_for_family(fam));
        }
        out
    }
}
