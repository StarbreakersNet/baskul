//! API locale de Baskul. La fenêtre de réglages (Tauri + Vue, dans `app/`)
//! l'appelle directement, dans le même processus ([`call_local`]) ; les
//! commandes `baskul switch`, `baskul status` et un second lancement de
//! Baskul passent par HTTP ([`call`]).
//!
//! Un petit serveur HTTP écoute sur 127.0.0.1 (port aléatoire). Son port et un
//! jeton aléatoire sont écrits dans `api.json`, à côté du fichier de
//! configuration, lisible par l'utilisateur seulement. Chaque requête doit
//! présenter ce jeton, et l'en-tête `Host` est vérifié (contre le "DNS
//! rebinding ») : une page web ne peut ni lire ni modifier la configuration.

use crate::config::{self, Config};
use crate::protocol::{Landing, Role, Spot, SwitchTo};
use crate::services;
use crate::status::{self, Conn};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const API_FILE: &str = "api.json";
const CAPTURE: &str = "/api/hotkey/capture";
const MAX_LINE: u64 = 8 * 1024;
const MAX_HEADERS: usize = 64;
const MAX_BODY: usize = 256 * 1024;

struct Server {
    path: PathBuf,
    port: u16,
    token: String,
    /// Démarrage de ce processus (ms) : la fenêtre de réglages voit ainsi qu'un
    /// redémarrage a eu lieu.
    started: u64,
}

static RESTART: OnceLock<fn()> = OnceLock::new();

/// L'API de ce processus, une fois démarrée.
static SERVER: OnceLock<Arc<Server>> = OnceLock::new();

/// Fonction appelée pour redémarrer Baskul (après un enregistrement…).
/// Elle est appelée depuis un thread du serveur : elle doit seulement
/// prévenir la boucle principale.
pub fn set_restart_handler(f: fn()) {
    let _ = RESTART.set(f);
}

/// Redémarre Baskul (après l'installation d'une mise à jour…).
pub fn request_restart() {
    if let Some(restart) = RESTART.get() {
        restart();
    }
}

/// Démarre l'API et écrit son fichier de découverte.
pub fn start(config_path: &Path) -> Result<(), String> {
    let server = spawn(config_path.to_path_buf())?;
    let _ = SERVER.set(server.clone());
    let file = api_file(config_path);
    write_api_file(&file, server.port, &server.token)?;
    log::info!("API locale sur 127.0.0.1:{} ({})", server.port, file.display());
    Ok(())
}

/// Fichier de découverte de l'API, à côté du fichier de configuration.
pub fn api_file(config_path: &Path) -> PathBuf {
    config_path.parent().unwrap_or(Path::new(".")).join(API_FILE)
}

fn spawn(path: PathBuf) -> Result<Arc<Server>, String> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(|e| format!("API locale : {e}"))?;
    let port = listener.local_addr().map_err(|e| format!("API locale : {e}"))?.port();
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|e| format!("générateur aléatoire : {e}"))?;
    let token = bytes.iter().map(|b| format!("{b:02x}")).collect();
    let started = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
    let server = Arc::new(Server { path, port, token, started });
    let s = server.clone();
    std::thread::Builder::new()
        .name("baskul-api".into())
        .spawn(move || {
            for stream in listener.incoming().flatten() {
                let s = s.clone();
                let _ = std::thread::Builder::new().name("baskul-api-req".into()).spawn(move || serve(stream, &s));
            }
        })
        .map_err(|e| format!("API locale : {e}"))?;
    Ok(server)
}

/// Écrit `api.json`, lisible par l'utilisateur seulement.
fn write_api_file(path: &Path, port: u16, token: &str) -> Result<(), String> {
    let text = json!({ "port": port, "token": token, "pid": std::process::id(), "version": crate::VERSION });
    let tmp = path.with_extension("json.tmp");
    let _ = std::fs::remove_file(&tmp);
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut opts, 0o600);
    let err = |e: std::io::Error| format!("écriture de {} impossible : {e}", path.display());
    opts.open(&tmp).and_then(|mut f| f.write_all(text.to_string().as_bytes())).map_err(err)?;
    std::fs::rename(&tmp, path).map_err(err)
}

// ---------------------------------------------------------------------------
// HTTP minimal
// ---------------------------------------------------------------------------

struct Request {
    method: String,
    target: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Request {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }
}

struct Response {
    status: u16,
    body: Value,
    /// Redémarrer Baskul une fois la réponse envoyée.
    restart: bool,
}

impl Response {
    fn json(status: u16, body: Value) -> Response {
        Response { status, body, restart: false }
    }

    fn error(status: u16, msg: &str) -> Response {
        Response::json(status, json!({ "error": msg }))
    }
}

fn read_line(r: &mut impl BufRead) -> Result<String, String> {
    let mut buf = Vec::new();
    r.by_ref().take(MAX_LINE).read_until(b'\n', &mut buf).map_err(|e| e.to_string())?;
    if !buf.ends_with(b"\n") {
        return Err("ligne trop longue ou incomplète".into());
    }
    let s = String::from_utf8(buf).map_err(|_| "en-tête invalide".to_string())?;
    Ok(s.trim_end_matches(['\r', '\n']).to_string())
}

fn read_request(stream: &mut TcpStream) -> Result<Request, String> {
    let mut r = BufReader::new(stream);
    let line = read_line(&mut r)?;
    let mut parts = line.split(' ');
    let (Some(method), Some(target), Some(_)) = (parts.next(), parts.next(), parts.next()) else {
        return Err("requête invalide".into());
    };
    let mut headers = Vec::new();
    loop {
        let l = read_line(&mut r)?;
        if l.is_empty() {
            break;
        }
        if headers.len() >= MAX_HEADERS {
            return Err("trop d'en-têtes".into());
        }
        if let Some((k, v)) = l.split_once(':') {
            headers.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
        }
    }
    let mut req = Request { method: method.into(), target: target.into(), headers, body: Vec::new() };
    if req.header("transfer-encoding").is_some() {
        return Err("encodage de transfert non pris en charge".into());
    }
    let len: usize = match req.header("content-length") {
        Some(v) => v.parse().map_err(|_| "longueur invalide".to_string())?,
        None => 0,
    };
    if len > MAX_BODY {
        return Err("requête trop grande".into());
    }
    req.body = vec![0; len];
    r.read_exact(&mut req.body).map_err(|e| e.to_string())?;
    Ok(req)
}

fn write_response(stream: &mut TcpStream, resp: &Response) -> std::io::Result<()> {
    let reason = match resp.status {
        200 => "OK",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        409 => "Conflict",
        422 => "Unprocessable Content",
        503 => "Service Unavailable",
        _ => "Internal Server Error",
    };
    let body = resp.body.to_string();
    let head = format!(
        "HTTP/1.1 {} {reason}\r\n\
         Content-Type: application/json; charset=utf-8\r\n\
         Content-Length: {}\r\n\
         Cache-Control: no-store\r\n\
         X-Content-Type-Options: nosniff\r\n\
         Connection: close\r\n\r\n",
        resp.status,
        body.len()
    );
    stream.write_all(head.as_bytes())?;
    stream.write_all(body.as_bytes())?;
    stream.flush()
}

fn serve(mut stream: TcpStream, server: &Server) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
    let resp = match read_request(&mut stream) {
        Ok(req) => route(&req, server),
        Err(e) => Response::error(400, &e),
    };
    let sent = write_response(&mut stream, &resp).is_ok();
    let _ = stream.shutdown(Shutdown::Write);
    if sent && resp.restart {
        if let Some(restart) = RESTART.get() {
            log::info!("redémarrage demandé par l'app de réglages");
            restart();
        }
    }
}

// ---------------------------------------------------------------------------
// Routes
// ---------------------------------------------------------------------------

fn route(req: &Request, server: &Server) -> Response {
    let local = [format!("127.0.0.1:{}", server.port), format!("localhost:{}", server.port)];
    if !req.header("host").is_some_and(|h| local.iter().any(|l| l == h)) {
        return Response::error(403, "hôte non autorisé");
    }
    if req.header("x-baskul-token") != Some(server.token.as_str()) {
        return Response::error(403, "jeton invalide");
    }
    if let Some(origin) = req.header("origin") {
        if !local.iter().any(|l| origin == format!("http://{l}")) {
            return Response::error(403, "origine non autorisée");
        }
    }
    let path = req.target.split('?').next().unwrap_or_default();
    dispatch(&req.method, path, &req.body, server)
}

/// Appel de l'API dans ce processus (fenêtre de réglages), sans HTTP.
/// Renvoie le JSON de la réponse, ou le message d'erreur.
pub fn call_local(method: &str, path: &str, body: Option<&Value>) -> Result<Value, String> {
    let server = SERVER.get().ok_or("Baskul n'est pas encore prêt")?;
    let body = body.map(|b| b.to_string().into_bytes()).unwrap_or_default();
    let resp = dispatch(method, path, &body, server);
    if resp.restart {
        // Après la réponse : la fenêtre reçoit d'abord le résultat.
        let _ = std::thread::Builder::new().name("baskul-restart".into()).spawn(|| {
            std::thread::sleep(Duration::from_millis(300));
            if let Some(restart) = RESTART.get() {
                log::info!("redémarrage demandé par les réglages");
                restart();
            }
        });
    }
    match resp.status {
        200 => Ok(resp.body),
        _ => Err(resp.body["error"].as_str().unwrap_or("erreur inconnue").to_string()),
    }
}

fn dispatch(method: &str, path: &str, body: &[u8], server: &Server) -> Response {
    let can_restart = RESTART.get().is_some();
    match (method, path) {
        ("GET", "/api/status") => Response::json(200, status_info(server)),
        ("GET", "/api/config") => Response::json(200, config_info(&server.path)),
        ("POST", "/api/config") => match save(&server.path, body) {
            Ok(()) => Response { restart: can_restart, ..Response::json(200, json!({ "restart": can_restart })) },
            Err(e) => Response::error(422, &e),
        },
        ("POST", "/api/restart") => {
            Response { restart: can_restart, ..Response::json(200, json!({ "restart": can_restart })) }
        }
        ("POST", "/api/switch") => switch(body),
        ("POST", "/api/arrival/test") => match arrival_command(body) {
            Ok(command) => Response::json(200, crate::arrival::test(&command, other_machine())),
            Err(e) => Response::error(400, &e),
        },
        // Second lancement de Baskul : la fenêtre de réglages s'ouvre ici.
        ("POST", "/api/show-settings") => {
            crate::platform::open_settings(&server.path, false);
            Response::json(200, json!({}))
        }
        ("GET", "/api/network") => Response::json(200, network_info()),
        ("GET", "/api/update") => Response::json(200, crate::update::info()),
        ("POST", "/api/update/check") => {
            crate::update::check_in_background();
            Response::json(200, crate::update::info())
        }
        ("POST", "/api/update/install") => match crate::update::install(Some(server.path.clone())) {
            Ok(()) => Response::json(200, crate::update::info()),
            Err(e) => Response::error(409, &e),
        },
        ("POST", "/api/update/go-back") => match crate::update_all::go_back() {
            Ok(()) => Response::json(200, crate::update::info()),
            Err(e) => Response::error(409, &e),
        },
        ("POST", "/api/update/install-all") => match crate::update_all::launch() {
            Ok(()) => Response::json(200, crate::update_all::info()),
            Err(e) => Response::error(409, &e),
        },
        ("POST", "/api/open-file") => {
            crate::platform::open_in_editor(&server.path);
            Response::json(200, json!({}))
        }
        ("GET", "/api/log") => Response::json(200, log_tail()),
        ("GET", "/api/profiles") => Response::json(200, crate::profiles::info(&server.path)),
        ("POST", "/api/profiles") => {
            match profile_name(body).and_then(|n| crate::profiles::save_current(&server.path, &n)) {
                Ok(()) => Response::json(200, crate::profiles::info(&server.path)),
                Err(e) => Response::error(422, &e),
            }
        }
        ("DELETE", "/api/profiles") => match profile_name(body).and_then(|n| crate::profiles::delete(&server.path, &n))
        {
            Ok(()) => Response::json(200, crate::profiles::info(&server.path)),
            Err(e) => Response::error(422, &e),
        },
        ("POST", "/api/profiles/apply") => {
            match profile_name(body).and_then(|n| crate::profiles::apply(&server.path, &n)) {
                Ok(()) => Response { restart: can_restart, ..Response::json(200, json!({ "restart": can_restart })) },
                Err(e) => Response::error(422, &e),
            }
        }
        ("POST", "/api/export") => match file_path(body).and_then(|f| crate::transfer::export(&server.path, &f)) {
            Ok(()) => Response::json(200, json!({})),
            Err(e) => Response::error(422, &e),
        },
        ("POST", "/api/import") => match file_path(body).and_then(|f| crate::transfer::import(&server.path, &f)) {
            Ok(()) => Response { restart: can_restart, ..Response::json(200, json!({ "restart": can_restart })) },
            Err(e) => Response::error(422, &e),
        },
        ("GET", "/api/pairing") => Response::json(200, json!(crate::pair::state())),
        ("POST", "/api/pairing") => match crate::pair::start(&server.path) {
            Ok(state) => Response::json(200, json!(state)),
            Err(e) => Response::error(422, &e),
        },
        ("DELETE", "/api/pairing") => {
            crate::pair::cancel();
            Response::json(200, json!(crate::pair::state()))
        }
        ("POST", "/api/pairing/join") => match join_request(body) {
            Ok((address, code)) => match crate::pair::join(&server.path, &address, &code) {
                Ok(name) => Response {
                    restart: can_restart,
                    ..Response::json(200, json!({ "restart": can_restart, "primary": name }))
                },
                Err(e) => Response::error(422, &e),
            },
            Err(e) => Response::error(400, &e),
        },
        ("GET", "/api/latency") => Response::json(200, latency_info()),
        ("GET", "/api/activity") => Response::json(200, json!({ "events": crate::activity::list() })),
        ("DELETE", "/api/activity") => {
            crate::history::clear();
            Response::json(200, json!({}))
        }
        ("POST", "/api/open-log") => match crate::logging::log_path() {
            Some(p) => {
                crate::platform::open_in_editor(&p);
                Response::json(200, json!({}))
            }
            None => Response::error(404, "pas de journal"),
        },
        // Saisie d'un raccourci par le crochet clavier (voir capture.rs).
        ("POST", CAPTURE) => {
            if crate::capture::start() {
                Response::json(200, json!({}))
            } else {
                Response::error(501, "saisie des raccourcis indisponible sur cette machine")
            }
        }
        ("GET", CAPTURE) => Response::json(
            200,
            match crate::capture::poll() {
                crate::capture::State::Idle => json!({ "state": "idle" }),
                crate::capture::State::Waiting => json!({ "state": "waiting" }),
                crate::capture::State::Done(hotkey) => json!({ "state": "done", "hotkey": hotkey }),
            },
        ),
        ("DELETE", CAPTURE) => {
            crate::capture::cancel();
            Response::json(200, json!({}))
        }
        (
            _,
            "/api/status"
            | "/api/config"
            | "/api/restart"
            | "/api/switch"
            | "/api/arrival/test"
            | "/api/show-settings"
            | "/api/network"
            | "/api/open-file"
            | "/api/log"
            | "/api/activity"
            | "/api/latency"
            | "/api/pairing"
            | "/api/pairing/join"
            | "/api/profiles"
            | "/api/profiles/apply"
            | "/api/export"
            | "/api/import"
            | "/api/open-log"
            | "/api/update"
            | "/api/update/check"
            | "/api/update/install"
            | "/api/update/go-back"
            | "/api/update/install-all"
            | CAPTURE,
        ) => Response::error(405, "méthode non autorisée"),
        _ => Response::error(404, "introuvable"),
    }
}

/// Corps `{"path": "…"}` de l'export et de l'import (fichier choisi dans la fenêtre).
fn file_path(body: &[u8]) -> Result<PathBuf, String> {
    let v: Value = serde_json::from_slice(body).map_err(|e| format!("données reçues invalides : {e}"))?;
    v["path"].as_str().map(PathBuf::from).ok_or_else(|| "fichier manquant".into())
}

/// Corps `{"address": "…", "code": "…"}` d'un appairage, côté pilotée.
fn join_request(body: &[u8]) -> Result<(String, String), String> {
    let v: Value = serde_json::from_slice(body).map_err(|e| format!("données reçues invalides : {e}"))?;
    match (v["address"].as_str(), v["code"].as_str()) {
        (Some(address), Some(code)) => Ok((address.to_string(), code.to_string())),
        _ => Err("adresse ou code manquant".into()),
    }
}

/// Corps `{"name": "…"}` des requêtes sur les profils.
fn profile_name(body: &[u8]) -> Result<String, String> {
    let v: Value = serde_json::from_slice(body).map_err(|e| format!("données reçues invalides : {e}"))?;
    v["name"].as_str().map(str::to_string).ok_or_else(|| "nom de profil manquant".into())
}

/// Corps `{"command": "…"}` de l'essai de la commande d'arrivée : celle du
/// champ, pas encore enregistrée.
fn arrival_command(body: &[u8]) -> Result<String, String> {
    let v: Value = serde_json::from_slice(body).map_err(|e| format!("données reçues invalides : {e}"))?;
    let command = v["command"].as_str().unwrap_or_default().trim();
    if command.is_empty() { Err("commande manquante".into()) } else { Ok(command.to_string()) }
}

/// Machine que l'essai de la commande d'arrivée dit avoir quittée.
fn other_machine() -> String {
    status::snapshot().peers.into_iter().next().map(|p| p.name).unwrap_or_default()
}

/// Commande `baskul switch` : `{"to": "here" | nom d'une machine, "at": [x, y],
/// "display": "…", "bubble": true}`, seul `to` étant obligatoire.
fn switch(body: &[u8]) -> Response {
    let Some(switcher) = services::switcher() else {
        return Response::error(503, "Baskul n'est pas encore prêt");
    };
    let (to, landing) = match switch_request(body) {
        Ok(request) => request,
        Err(e) => return Response::error(400, &e),
    };
    if !status::snapshot().is_connected() {
        return Response::error(409, "pas de connexion avec une autre machine");
    }
    match switcher.switch(to, landing) {
        Ok(()) => Response::json(200, json!({})),
        Err(e) => Response::error(409, &e),
    }
}

fn switch_request(body: &[u8]) -> Result<(SwitchTo, Landing), String> {
    let v: Value = serde_json::from_slice(body).map_err(|e| format!("données reçues invalides : {e}"))?;
    let to = match v["to"].as_str().unwrap_or_default().trim() {
        "" => return Err("machine manquante (son nom, ou here)".into()),
        "here" => SwitchTo::Here,
        name => SwitchTo::Named(name.to_string()),
    };
    let display = v["display"].as_str().map(str::trim).filter(|d| !d.is_empty()).map(str::to_string);
    let at = match &v["at"] {
        Value::Null => None,
        at => {
            let (x, y) = serde_json::from_value(at.clone()).map_err(|e| format!("position invalide : {e}"))?;
            Some(Spot { x, y, display })
        }
    };
    Ok((to, Landing { at, bubble: v["bubble"].as_bool().unwrap_or(true) }))
}

/// Cartes réseau de la machine et machines principales trouvées sur le
/// réseau, pour la fenêtre de réglages.
fn network_info() -> Value {
    json!({
        "interfaces": crate::iface::list(),
        "primaries": crate::discovery::primaries(),
        "protocol": crate::protocol::PROTOCOL_VERSION,
        "defaultPort": crate::protocol::DEFAULT_PORT,
    })
}

/// Requête à l'API du Baskul en cours d'exécution (commandes `baskul …`).
pub fn call(config_path: &Path, method: &str, path: &str, body: Option<&Value>) -> Result<Value, String> {
    let not_running = || "Baskul n'est pas lancé".to_string();
    let text = std::fs::read_to_string(api_file(config_path)).map_err(|_| not_running())?;
    let api: Value = serde_json::from_str(&text).map_err(|_| not_running())?;
    let (Some(port), Some(token)) = (api["port"].as_u64(), api["token"].as_str()) else {
        return Err(not_running());
    };
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port as u16));
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(2)).map_err(|_| not_running())?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let body = body.map(Value::to_string).unwrap_or_default();
    let head = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nX-Baskul-Token: {token}\r\n\
         Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let mut resp = Vec::new();
    stream
        .write_all(head.as_bytes())
        .and_then(|_| stream.write_all(body.as_bytes()))
        .and_then(|_| stream.read_to_end(&mut resp))
        .map_err(|e| format!("pas de réponse de Baskul : {e}"))?;
    let resp = String::from_utf8_lossy(&resp);
    let (head, body) = resp.split_once("\r\n\r\n").ok_or("réponse de Baskul illisible")?;
    let status: u16 = head.get(9..12).and_then(|c| c.parse().ok()).ok_or("réponse de Baskul illisible")?;
    let value: Value = serde_json::from_str(body).unwrap_or(Value::Null);
    match status {
        200 => Ok(value),
        _ => Err(value["error"].as_str().unwrap_or("erreur inconnue").to_string()),
    }
}

/// État de la connexion, pour l'affichage en direct.
fn status_info(server: &Server) -> Value {
    let s = status::snapshot();
    let machine = services::switcher();
    let (state, detail) = match &s.conn {
        Conn::Waiting(d) => ("waiting", d),
        Conn::Connected(d) => ("connected", d),
        Conn::Error(d) => ("error", d),
    };
    json!({
        "state": state,
        "detail": detail,
        "summary": s.summary(),
        "remote_active": s.remote_active,
        "locked": s.locked,
        "warning": s.warning,
        "peers": s.peers.iter().map(|p| json!({ "name": p.name, "os": p.os, "since": p.since })).collect::<Vec<_>>(),
        "active_peer": s.active_peer,
        "name": machine.as_ref().map(|m| &m.name),
        "role": machine.as_ref().map(|m| match m.role {
            Role::Primary => "primary",
            Role::Secondary => "secondary",
        }),
        "version": crate::VERSION,
        "started": server.started,
        "activity": crate::activity::revision(),
        "edges_paused_by": s.edges_paused_by,
        "foreground": crate::programs::last_foreground(),
        "update": crate::update::info(),
        "update_all": crate::update_all::info(),
    })
}

/// Allers-retours mesurés avec chaque machine connectée, en millisecondes.
fn latency_info() -> Value {
    let peers: Vec<Value> = crate::latency::snapshot()
        .into_iter()
        .map(|(name, samples)| {
            let samples: Vec<Value> =
                samples.iter().map(|s| json!({ "at": s.at, "ms": s.rtt_us as f64 / 1000.0 })).collect();
            json!({ "name": name, "samples": samples })
        })
        .collect();
    json!({ "peers": peers })
}

/// Fin du journal (environ 64 Kio), pour la fenêtre de réglages.
fn log_tail() -> Value {
    let Some(path) = crate::logging::log_path() else {
        return json!({ "path": null, "text": "" });
    };
    crate::logging::flush();
    let text = read_tail(&path, 64 * 1024).unwrap_or_default();
    json!({ "path": path.display().to_string(), "text": text })
}

/// Derniers octets d'un fichier, à partir d'un début de ligne.
fn read_tail(path: &Path, max: u64) -> std::io::Result<String> {
    use std::io::{Seek, SeekFrom};
    let mut f = std::fs::File::open(path)?;
    let len = f.metadata()?.len();
    let start = len.saturating_sub(max);
    f.seek(SeekFrom::Start(start))?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf)?;
    let text = String::from_utf8_lossy(&buf);
    Ok(match text.split_once('\n') {
        Some((_, rest)) if start > 0 => rest.to_string(),
        _ => text.into_owned(),
    })
}

/// Configuration actuelle et informations utiles à la fenêtre de réglages.
fn config_info(path: &Path) -> Value {
    let (config, error) = match config::load_or_create(path) {
        Ok((cfg, _)) => (serde_json::to_value(&cfg).unwrap_or(Value::Null), Value::Null),
        Err(e) => (Value::Null, Value::String(e)),
    };
    json!({
        "config": config,
        "error": error,
        "path": path.display().to_string(),
        "os": std::env::consts::OS,
        "hostname": config::hostname(),
        "address": local_address(),
        "version": crate::VERSION,
        // Pour les commandes `baskul switch …` affichées par l'app.
        "exe": std::env::current_exe().ok().map(|p| p.display().to_string()),
    })
}

fn save(path: &Path, body: &[u8]) -> Result<(), String> {
    let cfg = Config::from_json(body)?;
    cfg.validate()?;
    let old = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("impossible de lire {} : {e}", path.display())),
    };
    let text = config::update_text(&old, &cfg)?;
    // Le fichier écrit doit redonner exactement la configuration reçue.
    let written = serde_json::to_value(Config::parse(&text)?).map_err(|e| e.to_string())?;
    if written != serde_json::to_value(&cfg).map_err(|e| e.to_string())? {
        return Err("erreur interne : le fichier produit ne correspond pas aux réglages".into());
    }
    let tmp = path.with_extension("toml.tmp");
    std::fs::write(&tmp, text).map_err(|e| format!("impossible d'écrire {} : {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("impossible d'écrire {} : {e}", path.display()))?;
    log::info!("configuration modifiée depuis l'app de réglages");
    Ok(())
}

/// Adresse IP de cette machine sur le réseau local (celle de l'interface
/// de la route par défaut ; aucun paquet n'est envoyé).
fn local_address() -> Option<String> {
    let socket = std::net::UdpSocket::bind(("0.0.0.0", 0)).ok()?;
    socket.connect(("192.0.2.1", 9)).ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (!ip.is_unspecified() && !ip.is_loopback()).then(|| ip.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> TempDir {
            let mut b = [0u8; 8];
            getrandom::fill(&mut b).unwrap();
            let dir = std::env::temp_dir().join(format!("baskul-test-{}", u64::from_le_bytes(b)));
            std::fs::create_dir_all(&dir).unwrap();
            TempDir(dir)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// Envoie une requête brute ; renvoie le code et le corps de la réponse.
    fn request(port: u16, head: &str, body: &str) -> (u16, String) {
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let req = format!("{head}\r\nContent-Length: {}\r\n\r\n{body}", body.len());
        s.write_all(req.as_bytes()).unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).unwrap();
        let status = out[9..12].parse().unwrap();
        let body = out.split_once("\r\n\r\n").unwrap().1.to_string();
        (status, body)
    }

    #[test]
    fn log_tail_starts_on_a_line() {
        let tmp = TempDir::new();
        let path = tmp.0.join("baskul.log");
        std::fs::write(&path, "première ligne\ndeuxième\ntroisième\n").unwrap();
        assert_eq!(read_tail(&path, 1000).unwrap(), "première ligne\ndeuxième\ntroisième\n");
        assert_eq!(read_tail(&path, 15).unwrap(), "troisième\n");
    }

    #[test]
    fn api_file_is_private() {
        let tmp = TempDir::new();
        let file = api_file(&tmp.0.join("config.toml"));
        write_api_file(&file, 1234, "abcd").unwrap();
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!((v["port"].as_u64(), v["token"].as_str()), (Some(1234), Some("abcd")));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
        }
        // Réécriture (redémarrage).
        write_api_file(&file, 5678, "efgh").unwrap();
        assert!(std::fs::read_to_string(&file).unwrap().contains("5678"));
    }

    #[test]
    fn api_requests() {
        let tmp = TempDir::new();
        let path = tmp.0.join("config.toml");
        std::fs::write(&path, config::default_config_text("primary", "abcd-efgh-jkmn-pqrs")).unwrap();
        let server = spawn(path.clone()).unwrap();
        let (port, token) = (server.port, server.token.clone());
        let host = format!("Host: 127.0.0.1:{port}");
        let auth = format!("{host}\r\nX-Baskul-Token: {token}");

        // Sans jeton, depuis un autre nom d'hôte ou une autre origine : refusé.
        assert_eq!(request(port, &format!("GET /api/config HTTP/1.1\r\n{host}"), "").0, 403);
        let rebinding = format!("GET /api/config HTTP/1.1\r\nHost: attaquant.example\r\nX-Baskul-Token: {token}");
        assert_eq!(request(port, &rebinding, "").0, 403);
        let evil = format!("POST /api/config HTTP/1.1\r\n{auth}\r\nOrigin: http://attaquant.example");
        assert_eq!(request(port, &evil, "{}").0, 403);
        assert_eq!(request(port, &format!("GET / HTTP/1.1\r\n{auth}"), "").0, 404);

        // Saisie d'un raccourci : impossible sans crochet clavier.
        assert_eq!(request(port, &format!("POST {CAPTURE} HTTP/1.1\r\n{auth}"), "").0, 501);
        let (code, body) = request(port, &format!("GET {CAPTURE} HTTP/1.1\r\n{auth}"), "");
        assert_eq!((code, body.contains("idle")), (200, true));
        assert_eq!(request(port, &format!("DELETE {CAPTURE} HTTP/1.1\r\n{auth}"), "").0, 200);
        assert_eq!(request(port, &format!("GET /api/log HTTP/1.1\r\n{auth}"), "").0, 200);

        let (code, body) = request(port, &format!("GET /api/status HTTP/1.1\r\n{auth}"), "");
        assert_eq!(code, 200);
        let st: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(st["version"], crate::VERSION);
        assert!(st["started"].as_u64().unwrap() > 0);

        let (code, body) = request(port, &format!("GET /api/config HTTP/1.1\r\n{auth}"), "");
        assert_eq!(code, 200);
        let info: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(info["config"]["network"]["secret"], "abcd-efgh-jkmn-pqrs");
        assert_eq!(info["config"]["hotkeys"]["switch_to_secondary"], "Shift+F12");

        // Enregistrement.
        let mut cfg = info["config"].clone();
        cfg["network"]["connect"] = json!("192.168.1.30");
        cfg["screen"]["edge_switching"] = json!(false);
        let post = format!("POST /api/config HTTP/1.1\r\n{auth}");
        let (code, body) = request(port, &post, &cfg.to_string());
        assert_eq!(code, 200, "{body}");
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("connect = \"192.168.1.30\"\n"));
        assert!(text.contains("edge_switching = false\n"));
        assert!(text.contains("# Secret partagé"));

        // Réglage invalide : refusé avec un message, fichier inchangé.
        cfg["mouse"]["speed"] = json!(100);
        let (code, body) = request(port, &post, &cfg.to_string());
        assert_eq!(code, 422);
        assert!(body.contains("speed"), "{body}");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
        // Champ inconnu : refusé.
        cfg["mouse"]["speed"] = json!(1.0);
        cfg["mouse"]["vitesse"] = json!(2);
        assert_eq!(request(port, &post, &cfg.to_string()).0, 422);
    }

    #[test]
    fn switch_requests() {
        let parse = |v: Value| switch_request(v.to_string().as_bytes());
        assert_eq!(parse(json!({ "to": "here" })), Ok((SwitchTo::Here, Landing::default())));
        // Les anciens mots-clés sont des noms comme les autres.
        assert_eq!(parse(json!({ "to": " primary " })), Ok((SwitchTo::Named("primary".into()), Landing::default())));
        assert_eq!(
            parse(json!({ "to": "Atelier", "at": [0.25, 0.5], "display": "1A2B", "bubble": false })),
            Ok((
                SwitchTo::Named("Atelier".into()),
                Landing { at: Some(Spot { x: 0.25, y: 0.5, display: Some("1A2B".into()) }), bubble: false }
            ))
        );
        // Un écran sans position ne change rien.
        let unset = json!({ "to": "Atelier", "at": null, "display": "1A2B" });
        assert_eq!(parse(unset), Ok((SwitchTo::Named("Atelier".into()), Landing::default())));
        let empty = parse(json!({ "to": "Atelier", "at": [0, 1], "display": "" })).unwrap().1;
        assert_eq!(empty.at, Some(Spot { x: 0.0, y: 1.0, display: None }));
        assert!(parse(json!({ "to": "" })).is_err());
        assert!(parse(json!({ "to": "Atelier", "at": [0.5] })).is_err());
    }
}
