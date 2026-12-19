//! Names for looters, put together from syllables so that no two camps
//! are full of the same people.

use crate::rng::Rng;

const FIRST: &[&str] = &[
    "Al", "Bran", "Cor", "Dag", "Eld", "Fen", "Gar", "Hal", "Is", "Jor", "Kel", "Lod", "Mar",
    "Nev", "Or", "Per", "Rad", "Sig", "Tor", "Ul", "Var", "Wen", "Yr", "Zan",
];
const LAST: &[&str] = &[
    "a", "an", "ek", "en", "eth", "ic", "ik", "in", "is", "mir", "na", "o", "ric", "ra", "sa",
    "ta", "us", "vin", "wyn", "ya",
];
const BYNAMES: &[&str] = &[
    "the Lean",
    "Greyhand",
    "of the Fens",
    "Half-Ear",
    "the Quiet",
    "Mudfoot",
    "the Younger",
    "Crowbait",
    "Longshanks",
    "the Lucky",
    "Ashmouth",
    "of No Hall",
    "Candle-Eye",
    "the Debtor",
    "Stonecutter",
    "Twice-Buried",
];

/// A name such as "Branwyn the Quiet".
pub fn looter_name(rng: &mut Rng) -> String {
    format!(
        "{}{} {}",
        rng.choose(FIRST),
        rng.choose(LAST),
        rng.choose(BYNAMES)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn names_are_varied_and_well_formed() {
        let mut rng = Rng::new(1);
        let names: HashSet<String> = (0..200).map(|_| looter_name(&mut rng)).collect();
        assert!(names.len() > 150);
        for n in &names {
            assert!(n.chars().next().unwrap().is_uppercase());
            assert!(n.contains(' '));
            assert!(n.len() <= 28);
        }
    }
}
