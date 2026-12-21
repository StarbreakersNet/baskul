//! Commande `baskul switch` : machine désignée par son nom, sur la
//! principale, la seule à connaître toutes les machines connectées.

use crate::i18n::tf;
use crate::primary::Destination;
use crate::protocol::{SwitchError, SwitchTo};

/// Machine visée par une demande de `sender` (`None` : la principale).
pub fn destination(
    to: SwitchTo,
    sender: Option<&str>,
    primary: &str,
    clients: &[String],
) -> Result<Destination, SwitchError> {
    match to {
        SwitchTo::Primary => Ok(Destination::Primary),
        SwitchTo::Here => Ok(sender.map_or(Destination::Primary, |name| Destination::Client(name.to_string()))),
        SwitchTo::Named(name) => find(&name, primary, clients),
    }
}

/// Le nom exact passe avant le même nom aux majuscules près.
fn find(name: &str, primary: &str, clients: &[String]) -> Result<Destination, SwitchError> {
    let machines: Vec<(&str, Destination)> = std::iter::once((primary, Destination::Primary))
        .chain(clients.iter().map(|c| (c.as_str(), Destination::Client(c.clone()))))
        .collect();
    let lower = name.to_lowercase();
    let mut matches: Vec<&(&str, Destination)> = machines.iter().filter(|(n, _)| *n == name).collect();
    if matches.is_empty() {
        matches = machines.iter().filter(|(n, _)| n.to_lowercase() == lower).collect();
    }
    match matches.as_slice() {
        [(_, found)] => Ok(found.clone()),
        [] => Err(SwitchError::UnknownName {
            name: name.to_string(),
            connected: machines.iter().map(|(n, _)| n.to_string()).collect(),
        }),
        several => Err(SwitchError::AmbiguousName {
            name: name.to_string(),
            matches: several.iter().map(|(n, _)| n.to_string()).collect(),
        }),
    }
}

/// Texte affiché à l'utilisateur, dans la langue de cette machine.
pub fn describe(error: &SwitchError) -> String {
    let quoted = |names: &[String]| names.iter().map(|n| format!("\"{n}\"")).collect::<Vec<_>>().join(", ");
    match error {
        SwitchError::UnknownName { name, connected } => {
            tf("switch.unknownName", &[("name", name), ("machines", &quoted(connected))])
        }
        SwitchError::AmbiguousName { name, matches } => {
            tf("switch.ambiguousName", &[("name", name), ("machines", &quoted(matches))])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(name: &str, clients: &[&str]) -> Result<Destination, SwitchError> {
        let clients: Vec<String> = clients.iter().map(ToString::to_string).collect();
        destination(SwitchTo::Named(name.into()), None, "Bureau", &clients)
    }

    fn client(name: &str) -> Result<Destination, SwitchError> {
        Ok(Destination::Client(name.into()))
    }

    #[test]
    fn every_machine_has_a_name() {
        assert_eq!(named("Bureau", &["Atelier"]), Ok(Destination::Primary));
        assert_eq!(named("bureau", &["Atelier"]), Ok(Destination::Primary));
        assert_eq!(named("ATELIER", &["Atelier", "Salon"]), client("Atelier"));
        assert_eq!(named("été", &["Été"]), client("Été"));
    }

    #[test]
    fn here_is_the_sender() {
        assert_eq!(destination(SwitchTo::Here, None, "Bureau", &[]), Ok(Destination::Primary));
        assert_eq!(destination(SwitchTo::Here, Some("Salon"), "Bureau", &["Salon".into()]), client("Salon"));
    }

    #[test]
    fn exact_name_wins_over_case() {
        assert_eq!(named("atelier", &["Atelier", "atelier"]), client("atelier"));
        let ambiguous = |name: &str, matches: &[&str]| {
            Err(SwitchError::AmbiguousName {
                name: name.into(),
                matches: matches.iter().map(ToString::to_string).collect(),
            })
        };
        assert_eq!(named("ATELIER", &["Atelier", "atelier"]), ambiguous("ATELIER", &["Atelier", "atelier"]));
        // Rien n'empêche une pilotée de porter le nom de la principale.
        assert_eq!(named("Bureau", &["Bureau"]), ambiguous("Bureau", &["Bureau", "Bureau"]));
    }

    #[test]
    fn unknown_name_lists_the_connected_machines() {
        let error = named("Grenier", &["Atelier"]).unwrap_err();
        assert_eq!(
            error,
            SwitchError::UnknownName { name: "Grenier".into(), connected: vec!["Bureau".into(), "Atelier".into()] }
        );
        let text = describe(&error);
        assert!(text.contains("\"Grenier\"") && text.contains("\"Bureau\", \"Atelier\""), "{text}");
    }
}
