//! Numéros de version et canaux : `0.13.0-beta.2` est la deuxième beta de la
//! 0.13.0.

use serde::{Deserialize, Serialize};

/// Du moins stable au plus stable : c'est aussi leur ordre pour un même numéro.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Channel {
    Alpha,
    Beta,
    Stable,
}

impl Channel {
    /// Canal d'une version, d'après son numéro.
    pub fn of(version: &str) -> Channel {
        Version::parse(version).map_or(Channel::Stable, |v| v.channel)
    }

    /// Un canal reçoit aussi les versions des canaux plus stables : personne ne
    /// reste sur une ancienne beta.
    pub fn accepts(self, version: Version) -> bool {
        version.channel >= self
    }
}

/// L'ordre dérivé est celui de Semantic Versioning : les champs doivent rester
/// dans cet ordre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    numbers: [u64; 3],
    channel: Channel,
    count: u64,
}

impl Version {
    /// `None` pour autre chose que `1.2.3`, `1.2.3-beta.4` ou `1.2.3-alpha.4`.
    pub fn parse(text: &str) -> Option<Version> {
        let (numbers, suffix) = text.split_once('-').map_or((text, None), |(n, s)| (n, Some(s)));
        let numbers: Vec<u64> = numbers.split('.').map(|n| n.parse().ok()).collect::<Option<_>>()?;
        let (channel, count) = match suffix.map(|s| s.split_once('.')) {
            None => (Channel::Stable, 0),
            Some(Some(("beta", count))) => (Channel::Beta, count.parse().ok()?),
            Some(Some(("alpha", count))) => (Channel::Alpha, count.parse().ok()?),
            Some(_) => return None,
        };
        Some(Version { numbers: numbers.try_into().ok()?, channel, count })
    }

    pub fn channel(self) -> Channel {
        self.channel
    }
}

pub fn is_newer(candidate: &str, current: &str) -> bool {
    match (Version::parse(candidate), Version::parse(current)) {
        (Some(a), Some(b)) => a > b,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_follow_the_semantic_versioning_order() {
        let sorted = [
            "0.9.3",
            "0.12.2",
            "0.13.0-alpha.2",
            "0.13.0-alpha.12",
            "0.13.0-beta.1",
            "0.13.0-beta.2",
            "0.13.0-beta.10",
            "0.13.0",
            "0.13.1-beta.1",
            "1.0.0",
        ];
        assert!(sorted.windows(2).all(|pair| is_newer(pair[1], pair[0]) && !is_newer(pair[0], pair[1])));
        assert!(!is_newer("0.13.0", "0.13.0"));
    }

    #[test]
    fn other_forms_are_not_versions() {
        for text in ["", "0.13", "0.13.0.1", "v0.13.0", "0.13.0-beta", "0.13.0-beta.x", "0.13.0-rc.1", "nightly"] {
            assert_eq!(Version::parse(text), None, "{text:?}");
        }
        assert!(!is_newer("nightly", "0.13.0"));
    }

    #[test]
    fn channels_accept_more_stable_versions() {
        let accepts = |channel: Channel, text| channel.accepts(Version::parse(text).unwrap());
        assert!(accepts(Channel::Stable, "0.13.0") && !accepts(Channel::Stable, "0.13.0-beta.1"));
        assert!(accepts(Channel::Beta, "0.13.0") && accepts(Channel::Beta, "0.13.0-beta.1"));
        assert!(!accepts(Channel::Beta, "0.13.0-alpha.1"));
        assert!(["0.13.0", "0.13.0-beta.1", "0.13.0-alpha.1"].iter().all(|v| accepts(Channel::Alpha, v)));
        assert_eq!(Channel::of("0.13.0-beta.3"), Channel::Beta);
        assert_eq!(Channel::of("0.12.2"), Channel::Stable);
    }
}
