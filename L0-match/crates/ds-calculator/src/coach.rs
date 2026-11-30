//! The coach's formulas (ADR-114): an ability is a formula of the roots.

/// How well a player fits a role (ADR-114 §3).
///
/// From the role's profile (`balance/profiles.json`: the mean and the
/// spread of each characteristic in that role) and his values, as
/// `(mean, spread, value)`: first how much he falls short of what the role
/// asks, in spreads (the less, the better); then how much he goes beyond it.
/// The pair orders the candidates: `(-shortfall, surplus)`, the greater the
/// better. No weight of its own. (A mean weighted by the role's profile
/// put an all-round midfielder in goal: nothing he lacked counted enough.)
#[must_use]
pub fn role_fit(profile: &[(f64, f64, f64)]) -> (f64, f64) {
    let mut shortfall = 0.0;
    let mut surplus = 0.0;
    for &(mean, spread, value) in profile {
        let z = (value - mean) / spread.max(1e-6);
        if z < 0.0 {
            shortfall -= z;
        } else {
            surplus += z;
        }
    }
    (-shortfall, surplus)
}

/// A root of the coach's game idea in `[0, 1)`, in three thirds (ADR-114
/// §4): 0 the low (deep, narrow), 1 the middle, 2 the high (pressing, wide).
#[must_use]
pub fn third(root: f64) -> u8 {
    if root < 1.0 / 3.0 {
        0
    } else if root < 2.0 / 3.0 {
        1
    } else {
        2
    }
}

/// A root of his idea moved by his adaptability against a pressure in
/// `[-1, 1]` (ADR-114, second ring): `idea - adaptability x pressure`, in
/// `[0, 1)`. With no adaptability he keeps his idea.
#[must_use]
pub fn adapted(idea: f64, adaptability: f64, pressure: f64) -> f64 {
    adaptability
        .mul_add(-pressure.clamp(-1.0, 1.0), idea)
        .clamp(0.0, 0.999_999)
}

/// A man's fatigue as his coach reads it (ADR-127 §2).
///
/// The true value rounded to the steps his eye tells apart, of width
/// `1 - reading`: with no reading two steps (fresh, spent), the true value
/// as the reading tends to one. The eye-threshold form of ADR-062: no die,
/// the same coach reads the same man the same way.
#[must_use]
pub fn read_fatigue(fatigue: f64, reading: f64) -> f64 {
    read(fatigue, reading)
}

/// A quality in `[0, 1]` as the coach reads it: the same rounding as
/// [`read_fatigue`] (ADR-127 §2, ADR-128 §2).
#[must_use]
pub fn read(value: f64, reading: f64) -> f64 {
    let step = (1.0 - reading.clamp(0.0, 1.0)).max(1e-9);
    ((value.clamp(0.0, 1.0) / step).round() * step).min(1.0)
}

/// How a coach ranks his men by a quality, as he reads it (ADR-128 §2).
///
/// The best first; between two he reads the same, the one earlier in the
/// list (the lower identity). Indices into `qualities`.
#[must_use]
pub fn rank_read(qualities: &[f64], reading: f64) -> Vec<usize> {
    let mut order: Vec<usize> = (0..qualities.len()).collect();
    order.sort_by(|a, b| {
        read(qualities[*b], reading)
            .total_cmp(&read(qualities[*a], reading))
            .then(a.cmp(b))
    });
    order
}

#[cfg(test)]
mod tests {
    use super::{adapted, rank_read, read_fatigue, role_fit, third};

    /// Twin (ADR-128 §2): the same two men, two coaches differing only in
    /// reading. The sharp one names the truly better taker; the poor one
    /// reads them alike and names the first of the list.
    #[test]
    fn a_poor_reader_names_the_first_of_two_he_reads_alike() {
        let quality = [0.62, 0.71];
        assert_eq!(rank_read(&quality, 0.99), vec![1, 0]);
        assert_eq!(rank_read(&quality, 0.5), vec![0, 1]);
    }

    /// ADR-127 §2: with no reading he tells only fresh from spent; a sharp
    /// coach tells apart two men a poor one reads the same.
    #[test]
    fn a_poor_reader_sees_two_tired_men_alike() {
        assert!((read_fatigue(0.3, 0.0) - 0.0).abs() < 1e-12);
        assert!((read_fatigue(0.7, 0.0) - 1.0).abs() < 1e-12);
        let (a, b) = (0.62, 0.71);
        assert!((read_fatigue(a, 0.5) - read_fatigue(b, 0.5)).abs() < 1e-12);
        assert!(read_fatigue(a, 0.99) < read_fatigue(b, 0.99));
    }

    /// Twin: the same idea against a stronger and a weaker side; the more
    /// adaptable he is, the more his block moves; with none, it stays.
    #[test]
    fn an_adaptable_coach_drops_his_block_against_the_stronger() {
        assert!(adapted(0.6, 0.5, 1.0) < adapted(0.6, 0.5, -1.0));
        assert!((adapted(0.6, 0.0, 1.0) - adapted(0.6, 0.0, -1.0)).abs() < 1e-12);
        assert!(adapted(0.6, 0.8, 1.0) < adapted(0.6, 0.2, 1.0));
    }

    /// A keeper fits in goal better than an all-round man short of a
    /// keeper's hands; beyond the profile, more is better.
    #[test]
    fn the_fit_is_first_what_he_lacks() {
        // (mean, spread) of two characteristics of the role: goalkeeping,
        // passing.
        let keeper = role_fit(&[(0.75, 0.1, 0.8), (0.45, 0.12, 0.4)]);
        let all_round = role_fit(&[(0.75, 0.1, 0.3), (0.45, 0.12, 0.9)]);
        assert!(keeper > all_round, "{keeper:?} {all_round:?}");
        let better = role_fit(&[(0.75, 0.1, 0.9), (0.45, 0.12, 0.5)]);
        assert!(better > keeper);
        assert_eq!((third(0.1), third(0.5), third(0.9)), (0, 1, 2));
    }
}
