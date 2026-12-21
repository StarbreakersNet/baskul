//! Commandes pour d'autres applications (Keyboard Maestro, Raccourcis,
//! AutoHotkey, scripts…). Elles s'adressent au Baskul en cours d'exécution
//! par son API locale :
//!
//! - `baskul switch MACHINE` : le clavier et la souris passent sur la machine
//!   de ce nom, ou sur celle où la commande est lancée (`here`) ;
//! - `baskul status` : état de Baskul, une information par ligne.
//!
//! Code de sortie : 0 si tout va bien, 1 sinon (message sur la sortie
//! d'erreur).

use crate::api;
use serde_json::{Value, json};
use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Switch(Switch),
    Status,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Switch {
    pub to: String,
    pub at: Option<(f32, f32)>,
    pub display: Option<String>,
    pub no_bubble: bool,
}

impl Switch {
    /// Une position ou un écran vide compte comme non donné : l'application
    /// qui lance la commande n'en a pas toujours un à transmettre.
    pub fn set_option(&mut self, option: &str, mut value: impl FnMut() -> Option<String>) -> Result<(), String> {
        match option {
            "--at" => self.at = parse_position(&value().ok_or("--at attend une position X,Y")?)?,
            "--display" => {
                let id = value().ok_or("--display attend un écran")?;
                self.display = Some(id.trim().to_string()).filter(|id| !id.is_empty());
            }
            _ => self.no_bubble = true,
        }
        Ok(())
    }

    fn body(&self) -> Value {
        json!({ "to": self.to, "at": self.at, "display": self.display, "bubble": !self.no_bubble })
    }
}

fn parse_position(text: &str) -> Result<Option<(f32, f32)>, String> {
    let invalid = || format!("position invalide : {text:?} (attendu : X,Y, entre 0 et 1, comme 0.25,0.6)");
    let (x, y) = match text.split_once(',') {
        Some((x, y)) => (x.trim(), y.trim()),
        None if text.trim().is_empty() => return Ok(None),
        None => return Err(invalid()),
    };
    if x.is_empty() && y.is_empty() {
        return Ok(None);
    }
    let number = |s: &str| s.parse::<f32>().ok().filter(|n| n.is_finite()).ok_or_else(invalid);
    Ok(Some((number(x)?, number(y)?)))
}

/// Noms des commandes (premier argument).
pub const NAMES: [&str; 2] = ["switch", "status"];

/// La ligne de commande demande une commande (et non le lancement de Baskul).
pub fn requested() -> bool {
    std::env::args().skip(1).any(|a| NAMES.contains(&a.as_str()))
}

/// Exécute la commande ; renvoie le code de sortie du processus.
pub fn run(cmd: &Command, config_path: &Path) -> i32 {
    let result = match cmd {
        // Rien n'est affiché en cas de succès (pas de fenêtre de résultat
        // dans Keyboard Maestro).
        Command::Switch(switch) => api::call(config_path, "POST", "/api/switch", Some(&switch.body())).map(drop),
        Command::Status => api::call(config_path, "GET", "/api/status", None).map(|v| print!("{}", status_text(&v))),
    };
    match result {
        Ok(()) => 0,
        Err(e) => fail(&e),
    }
}

/// Erreur d'une commande : message sur la sortie d'erreur, code 1.
pub fn fail(msg: &str) -> i32 {
    eprintln!("baskul : {msg}");
    1
}

/// `baskul status` : clés et valeurs en anglais, faciles à lire dans un
/// script (`baskul status | grep active`). `active` : machine où agissent le
/// clavier et la souris (son nom ; sur une pilotée : `here` ou `elsewhere`).
fn status_text(v: &Value) -> String {
    let role = v["role"].as_str().unwrap_or("unknown");
    let peers: Vec<&str> = v["peers"].as_array().into_iter().flatten().filter_map(|p| p["name"].as_str()).collect();
    let remote = v["remote_active"].as_bool().unwrap_or(false);
    let active = match (role, v["active_peer"].as_str()) {
        ("secondary", _) => {
            if remote {
                "here"
            } else {
                "elsewhere"
            }
        }
        (_, Some(name)) => name,
        _ => v["name"].as_str().unwrap_or("unknown"),
    };
    format!(
        "role: {role}\nconnected: {}\npeers: {}\nactive: {active}\nlocked: {}\n",
        yes(!peers.is_empty()),
        peers.join(", "),
        yes(v["locked"].as_bool().unwrap_or(false))
    )
}

fn yes(b: bool) -> &'static str {
    if b { "yes" } else { "no" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_is_easy_to_parse() {
        let v = json!({
            "role": "primary",
            "peers": [{ "name": "Atelier" }, { "name": "Salon" }],
            "remote_active": true,
            "active_peer": "Salon",
            "locked": false
        });
        assert_eq!(
            status_text(&v),
            "role: primary\nconnected: yes\npeers: Atelier, Salon\nactive: Salon\nlocked: no\n"
        );
        let v =
            json!({ "role": "primary", "name": "Bureau", "peers": [{ "name": "Atelier" }], "remote_active": false });
        assert!(status_text(&v).contains("active: Bureau\n"));
        let v = json!({ "role": "secondary", "peers": [], "remote_active": false });
        assert_eq!(status_text(&v), "role: secondary\nconnected: no\npeers: \nactive: elsewhere\nlocked: no\n");
    }

    #[test]
    fn positions() {
        assert_eq!(parse_position("0.25,0.60"), Ok(Some((0.25, 0.6))));
        assert_eq!(parse_position(" 1 , 0 "), Ok(Some((1.0, 0.0))));
        for empty in ["", " ", ",", " , "] {
            assert_eq!(parse_position(empty), Ok(None), "{empty:?}");
        }
        for invalid in ["0.5", "0.5,", ",0.5", "a,b", "0,25,0,60", "NaN,0", "inf,0"] {
            assert!(parse_position(invalid).is_err(), "{invalid:?}");
        }
    }
}
