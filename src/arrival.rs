//! Commande d'arrivée : programme choisi par l'utilisateur, qui reçoit la
//! position que le curseur vient de quitter et répond où le poser (format
//! dans le README). Elle est lancée par le shell du système, sans son profil :
//! le lire prendrait plus de temps que n'en a la commande pour répondre.

use crate::config::Settings;
use crate::platform::{self, ProcessTree};
use crate::protocol::Spot;
use baskul_core::arrival::{Departure, Locate, TIMEOUT};
use crossbeam_channel::{Receiver, bounded};
use serde_json::{Value, json};
use std::fmt;
use std::io::Read;
use std::process::{Child, ExitStatus, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

const MAX_OUTPUT: u64 = 4096;
const POLL: Duration = Duration::from_millis(5);

/// Pourquoi la commande n'a pas donné de point.
#[derive(Debug, PartialEq)]
enum Failure {
    Launch(String),
    Timeout,
    /// Code de sortie autre que 0 (`None` : arrêtée par un signal).
    Exit(Option<i32>),
    Unreadable(String),
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Failure::Launch(e) => write!(f, "lancement impossible : {e}"),
            Failure::Timeout => write!(f, "pas de réponse à temps, ou nouvelle bascule"),
            Failure::Exit(Some(code)) => write!(f, "code de sortie {code}"),
            Failure::Exit(None) => write!(f, "arrêtée par un signal"),
            Failure::Unreadable(output) => write!(f, "réponse illisible : {output:?}"),
        }
    }
}

/// `None` : aucune commande n'est réglée.
pub fn locate(settings: &Settings) -> Option<Arc<Locate>> {
    let command = settings.arrival_command.clone()?;
    Some(Arc::new(move |departure, keep_waiting| match run(&command, departure, keep_waiting) {
        Ok(spot) => Some(spot),
        Err(failure) => {
            log::debug!("commande d'arrivée : {failure}");
            None
        }
    }))
}

/// Essai depuis les réglages, comme si le curseur venait de quitter le centre
/// de l'écran de `machine`.
pub fn test(command: &str, machine: String) -> Value {
    let departure = Departure { machine, at: Some(Spot { x: 0.5, y: 0.5, display: None }) };
    let start = Instant::now();
    let result = run(command, &departure, &|| start.elapsed() < TIMEOUT);
    let ms = start.elapsed().as_millis() as u64;
    match result {
        Ok(Spot { display: Some(id), .. }) if !platform::has_display(&id) => {
            json!({ "result": "unknownDisplay", "display": id })
        }
        Ok(Spot { x, y, display }) => json!({ "result": "spot", "x": x, "y": y, "display": display, "ms": ms }),
        Err(Failure::Launch(error)) => json!({ "result": "launchFailed", "error": error }),
        Err(Failure::Timeout) => json!({ "result": "timeout", "ms": TIMEOUT.as_millis() as u64 }),
        Err(Failure::Exit(code)) => json!({ "result": "noAnswer", "code": code }),
        Err(Failure::Unreadable(output)) => json!({ "result": "unreadable", "output": output }),
    }
}

/// Variables d'environnement de la commande. Une valeur inconnue est vide.
fn variables(departure: &Departure) -> [(&'static str, String); 4] {
    let at = departure.at.as_ref();
    let fraction = |value: Option<f32>| value.map(|v| format!("{v:.6}")).unwrap_or_default();
    let display = at.and_then(|at| at.display.as_deref()).unwrap_or_default();
    [
        ("BASKUL_FROM", safe(&departure.machine, "")),
        ("BASKUL_FROM_X", fraction(at.map(|at| at.x))),
        ("BASKUL_FROM_Y", fraction(at.map(|at| at.y))),
        // Les chemins d'écran de Windows contiennent des "&".
        ("BASKUL_FROM_DISPLAY", safe(display, "&")),
    ]
}

/// Ces textes viennent d'une autre machine : ceux que le shell pourrait
/// interpréter sont vidés, même quand la commande oublie les guillemets.
fn safe(value: &str, allowed: &str) -> String {
    let is_special = |c: char| c.is_control() || (platform::SHELL_SPECIAL.contains(c) && !allowed.contains(c));
    if value.contains(is_special) { String::new() } else { value.to_string() }
}

/// Lance la commande et attend sa réponse, tant que `keep_waiting` le permet.
fn run(command: &str, departure: &Departure, keep_waiting: &dyn Fn() -> bool) -> Result<Spot, Failure> {
    let mut child = platform::shell(command)
        .envs(variables(departure))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| Failure::Launch(e.to_string()))?;
    let tree = ProcessTree::new(&child);
    let output = read_output(&mut child);
    match wait(&mut child, &output, keep_waiting) {
        Some((status, _)) if !status.success() => Err(Failure::Exit(status.code())),
        Some((_, text)) => parse(&text).ok_or(Failure::Unreadable(text)),
        None => {
            tree.kill();
            let _ = child.kill();
            let _ = child.wait();
            Err(Failure::Timeout)
        }
    }
}

fn read_output(child: &mut Child) -> Receiver<String> {
    let (tx, rx) = bounded(1);
    let stdout = child.stdout.take();
    let _ = std::thread::Builder::new().name("baskul-arrival-out".into()).spawn(move || {
        let mut bytes = Vec::new();
        if let Some(stdout) = stdout {
            let _ = stdout.take(MAX_OUTPUT).read_to_end(&mut bytes);
        }
        let _ = tx.send(String::from_utf8_lossy(&bytes).into_owned());
    });
    rx
}

/// Fin de la commande et texte écrit ; `None` si elle n'a pas fini à temps.
fn wait(child: &mut Child, output: &Receiver<String>, keep_waiting: &dyn Fn() -> bool) -> Option<(ExitStatus, String)> {
    let mut text = None;
    while keep_waiting() {
        match &text {
            None => text = output.recv_timeout(POLL).ok(),
            Some(_) => {
                if let Ok(Some(status)) = child.try_wait() {
                    return text.map(|text| (status, text));
                }
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }
    None
}

/// Réponse `X,Y` ou `X,Y ÉCRAN`, sur une seule ligne.
fn parse(output: &str) -> Option<Spot> {
    let line = output.trim();
    if line.contains(['\n', '\r']) {
        return None;
    }
    let (position, display) = match line.split_once(char::is_whitespace) {
        Some((position, display)) => (position, Some(display.trim().to_string())),
        None => (line, None),
    };
    let (x, y) = position.split_once(',')?;
    let fraction = |text: &str| text.parse::<f32>().ok().filter(|v| (0.0..=1.0).contains(v));
    Some(Spot { x: fraction(x)?, y: fraction(y)?, display })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn departure(machine: &str, display: Option<&str>) -> Departure {
        let at = Spot { x: 0.5 / 1920.0, y: 0.75, display: display.map(str::to_string) };
        Departure { machine: machine.into(), at: Some(at) }
    }

    fn spot(x: f32, y: f32, display: Option<&str>) -> Option<Spot> {
        Some(Spot { x, y, display: display.map(str::to_string) })
    }

    #[test]
    fn answers() {
        assert_eq!(parse("0.250000,0.783333 1\n"), spot(0.25, 0.783333, Some("1")));
        assert_eq!(parse("0,1\r\n"), spot(0.0, 1.0, None));
        assert_eq!(parse(r"0.5,0.5 \\?\DISPLAY#A#5&1"), spot(0.5, 0.5, Some(r"\\?\DISPLAY#A#5&1")));
        for unreadable in ["", "\n", "0.5", "0.5,", "0.5 0.5", "a,b", "1.01,0", "-0.1,0", "NaN,0", "0.5,0.5\n0.1,0.1"] {
            assert_eq!(parse(unreadable), None, "{unreadable:?}");
        }
    }

    #[test]
    fn unknown_values_are_empty() {
        let values = |d: &Departure| variables(d).map(|(_, value)| value);
        let known = values(&departure("Tom's Mac", Some("37D8832A-2D66-02CA-B9F7-8F30A301B230")));
        assert_eq!(known, ["Tom's Mac", "0.000260", "0.750000", "37D8832A-2D66-02CA-B9F7-8F30A301B230"]);
        assert_eq!(values(&Departure { machine: "Bureau".into(), at: None }), ["Bureau", "", "", ""]);
        // Un nom à plusieurs lignes ne vient pas d'un réglage normal.
        assert_eq!(values(&departure("a\nb", None))[0], "");
    }

    #[cfg(unix)]
    mod with_a_shell {
        use super::*;

        fn run_for(command: &str, limit: Duration) -> (Result<Spot, Failure>, Duration) {
            let start = Instant::now();
            let result = run(command, &departure("Bureau", Some("ecran-1")), &|| start.elapsed() < limit);
            (result, start.elapsed())
        }

        fn run_now(command: &str) -> Result<Spot, Failure> {
            run_for(command, Duration::from_secs(10)).0
        }

        #[test]
        fn command_reads_the_variables_and_answers() {
            let command = r#"test "$BASKUL_FROM" = Bureau && echo "0.5,$BASKUL_FROM_Y $BASKUL_FROM_DISPLAY""#;
            assert_eq!(run_now(command).ok(), spot(0.5, 0.75, Some("ecran-1")));
        }

        #[test]
        fn names_are_never_executed() {
            let name = r#"$(echo 0.1,0.1); echo "0.2,0.2" `echo 0.3,0.3`"#;
            let command = r#"test "$BASKUL_FROM" = "$EXPECTED" && echo 0.5,0.5"#;
            let command = format!("EXPECTED='{name}'; {command}");
            let result = run(&command, &departure(name, None), &|| true);
            assert_eq!(result.ok(), spot(0.5, 0.5, None));
        }

        #[test]
        fn failures() {
            assert_eq!(run_now("echo 0.5,0.5; exit 3"), Err(Failure::Exit(Some(3))));
            assert_eq!(run_now("/n/existe/pas"), Err(Failure::Exit(Some(127))));
            assert_eq!(run_now("true"), Err(Failure::Unreadable(String::new())));
            assert!(matches!(run_now("yes"), Err(Failure::Exit(_) | Failure::Unreadable(_))));
        }

        #[test]
        fn slow_command_is_stopped_with_its_children() {
            let marker = std::env::temp_dir().join(format!("baskul-arrival-{}", std::process::id()));
            let command = format!("(sleep 1; touch '{}') & sleep 5; echo 0.5,0.5", marker.display());
            let (result, elapsed) = run_for(&command, Duration::from_millis(100));
            assert_eq!(result, Err(Failure::Timeout));
            assert!(elapsed < Duration::from_secs(1), "{elapsed:?}");
            std::thread::sleep(Duration::from_millis(1500));
            assert!(!marker.exists());
        }
    }
}
