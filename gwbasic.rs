// @author: Sylvain Maltais (support@gladir.com)
// @created: 2026
// @website(https://www.gladir.com/corail-brown)
// @abstract(Target: Rust 1.70+, sans aucune dépendance)
//
// Clone Rust de la commande GWBASIC.PAS du projet Corail.
//
// Compilation : rustc -O --edition 2021 gwbasic.rs
// Utilisation : ./gwbasic [fichier]

use std::collections::{HashMap, VecDeque};
use std::fs::{self, File, OpenOptions};
use std::io::{self, IsTerminal, Read, Seek, SeekFrom, Write};
use std::rc::Rc;
use std::time::{Duration, Instant};

const VERSION: &str = "0.83";
const MAX_LINE: usize = 2000;
const MAX_FILE: i32 = 15;
const MAX_DIM: usize = 8;
const MAX_FOR: usize = 32;
const MAX_GOSUB: usize = 100;
const MAX_WHILE: usize = 32;
const MAX_PARM: usize = 8;
const MAX_STR: usize = 255;
const MAX_NUM: f64 = 1.701411834604692E+38;
const NK: usize = 215;
const EOL: &[u8] = if cfg!(windows) { b"\r\n" } else { b"\n" };

/// Table des mots réservés : les index 1 à 116 correspondent aux jetons $81 à
/// $F4 du GW-BASIC, 128 à 164 aux jetons $FF81 à $FFA5, 165 à 204 aux jetons
/// $FE81 à $FEA8 et 205 à 215 aux jetons $FD81 à $FD8B.
#[rustfmt::skip]
const KW: [&str; NK + 1] = [
    "",
    "END", "FOR", "NEXT", "DATA", "INPUT", "DIM", "READ", "LET", "GOTO", "RUN",
    "IF", "RESTORE", "GOSUB", "RETURN", "REM", "STOP", "PRINT", "CLEAR", "LIST", "NEW",
    "ON", "WAIT", "DEF", "POKE", "CONT", "", "", "OUT", "LPRINT", "LLIST",
    "", "WIDTH", "ELSE", "TRON", "TROFF", "SWAP", "ERASE", "EDIT", "ERROR", "RESUME",
    "DELETE", "AUTO", "RENUM", "DEFSTR", "DEFINT", "DEFSNG", "DEFDBL", "LINE", "WHILE", "WEND",
    "CALL", "", "", "", "WRITE", "OPTION", "RANDOMIZE", "OPEN", "CLOSE", "LOAD",
    "MERGE", "SAVE", "COLOR", "CLS", "MOTOR", "BSAVE", "BLOAD", "SOUND", "BEEP", "PSET",
    "PRESET", "SCREEN", "KEY", "LOCATE", "", "TO", "THEN", "TAB(", "STEP", "USR",
    "FN", "SPC(", "NOT", "ERL", "ERR", "STRING$", "USING", "INSTR", "", "VARPTR",
    "CSRLIN", "POINT", "OFF", "INKEY$", "", "", "", "", "", "",
    "", "", "", "", "", "", "", "", "", "AND",
    "OR", "XOR", "EQV", "IMP", "MOD", "", "HELP", "SLEEP", "CAT", "CLR",
    "LTRIM$", "RTRIM$", "TRIM$", "", "", "", "", "LEFT$", "RIGHT$", "MID$",
    "SGN", "INT", "ABS", "SQR", "RND", "SIN", "LOG", "EXP", "COS", "TAN",
    "ATN", "FRE", "INP", "POS", "LEN", "STR$", "VAL", "ASC", "CHR$", "PEEK",
    "SPACE$", "OCT$", "HEX$", "LPOS", "CINT", "CSNG", "CDBL", "FIX", "PEN", "STICK",
    "STRIG", "EOF", "LOC", "LOF", "FILES", "FIELD", "SYSTEM", "NAME", "LSET", "RSET",
    "KILL", "PUT", "GET", "RESET", "COMMON", "CHAIN", "DATE$", "TIME$", "PAINT", "COM",
    "CIRCLE", "DRAW", "PLAY", "TIMER", "ERDEV", "IOCTL", "CHDIR", "MKDIR", "RMDIR", "SHELL",
    "ENVIRON", "VIEW", "WINDOW", "PMAP", "PALETTE", "LCOPY", "CALLS", "", "", "",
    "PCOPY", "", "LOCK", "UNLOCK", "CVI", "CVS", "CVD", "MKI$", "MKS$", "MKD$",
    "", "", "", "", "EXTERR",
];

#[allow(non_upper_case_globals, dead_code)]
mod k {
    pub const END: u16 = 1; pub const FOR: u16 = 2; pub const NEXT: u16 = 3; pub const DATA: u16 = 4;
    pub const INPUT: u16 = 5; pub const DIM: u16 = 6; pub const READ: u16 = 7; pub const LET: u16 = 8;
    pub const GOTO: u16 = 9; pub const RUN: u16 = 10; pub const IF: u16 = 11; pub const RESTORE: u16 = 12;
    pub const GOSUB: u16 = 13; pub const RETURN: u16 = 14; pub const REM: u16 = 15; pub const STOP: u16 = 16;
    pub const PRINT: u16 = 17; pub const CLEAR: u16 = 18; pub const LIST: u16 = 19; pub const NEW: u16 = 20;
    pub const ON: u16 = 21; pub const WAIT: u16 = 22; pub const DEF: u16 = 23; pub const POKE: u16 = 24;
    pub const CONT: u16 = 25; pub const OUT: u16 = 28; pub const LPRINT: u16 = 29; pub const LLIST: u16 = 30;
    pub const WIDTH: u16 = 32; pub const ELSE: u16 = 33; pub const TRON: u16 = 34; pub const TROFF: u16 = 35;
    pub const SWAP: u16 = 36; pub const ERASE: u16 = 37; pub const EDIT: u16 = 38; pub const ERROR: u16 = 39;
    pub const RESUME: u16 = 40; pub const DELETE: u16 = 41; pub const AUTO: u16 = 42; pub const RENUM: u16 = 43;
    pub const DEFSTR: u16 = 44; pub const DEFDBL: u16 = 47; pub const LINE: u16 = 48; pub const WHILE: u16 = 49;
    pub const WEND: u16 = 50; pub const CALL: u16 = 51; pub const WRITE: u16 = 55; pub const OPTION: u16 = 56;
    pub const RANDOMIZE: u16 = 57; pub const OPEN: u16 = 58; pub const CLOSE: u16 = 59; pub const LOAD: u16 = 60;
    pub const MERGE: u16 = 61; pub const SAVE: u16 = 62; pub const COLOR: u16 = 63; pub const CLS: u16 = 64;
    pub const MOTOR: u16 = 65; pub const BSAVE: u16 = 66; pub const BLOAD: u16 = 67; pub const SOUND: u16 = 68;
    pub const BEEP: u16 = 69; pub const PSET: u16 = 70; pub const PRESET: u16 = 71; pub const SCREEN: u16 = 72;
    pub const KEY: u16 = 73; pub const LOCATE: u16 = 74; pub const TO: u16 = 76; pub const THEN: u16 = 77;
    pub const TAB: u16 = 78; pub const STEP: u16 = 79; pub const USR: u16 = 80; pub const FN: u16 = 81;
    pub const SPC: u16 = 82; pub const NOT: u16 = 83; pub const ERL: u16 = 84; pub const ERR: u16 = 85;
    pub const STRING: u16 = 86; pub const USING: u16 = 87; pub const INSTR: u16 = 88; pub const VARPTR: u16 = 90;
    pub const CSRLIN: u16 = 91; pub const POINT: u16 = 92; pub const OFF: u16 = 93; pub const INKEY: u16 = 94;
    pub const AND: u16 = 110; pub const OR: u16 = 111; pub const XOR: u16 = 112; pub const EQV: u16 = 113;
    pub const IMP: u16 = 114; pub const MOD: u16 = 115; pub const HELP: u16 = 117; pub const SLEEP: u16 = 118;
    pub const CAT: u16 = 119; pub const CLR: u16 = 120; pub const LTRIM: u16 = 121; pub const RTRIM: u16 = 122;
    pub const TRIM: u16 = 123; pub const LEFT: u16 = 128; pub const RIGHT: u16 = 129; pub const MID: u16 = 130;
    pub const RND: u16 = 135; pub const FRE: u16 = 142; pub const LEN: u16 = 145; pub const VAL: u16 = 147;
    pub const HEX: u16 = 153; pub const PEN: u16 = 159; pub const STICK: u16 = 160; pub const STRIG: u16 = 161;
    pub const FILES: u16 = 165; pub const FIELD: u16 = 166; pub const SYSTEM: u16 = 167; pub const NAME: u16 = 168;
    pub const LSET: u16 = 169; pub const RSET: u16 = 170; pub const KILL: u16 = 171; pub const PUT: u16 = 172;
    pub const GET: u16 = 173; pub const RESET: u16 = 174; pub const COMMON: u16 = 175; pub const CHAIN: u16 = 176;
    pub const DATE: u16 = 177; pub const TIME: u16 = 178; pub const PAINT: u16 = 179; pub const COM: u16 = 180;
    pub const CIRCLE: u16 = 181; pub const DRAW: u16 = 182; pub const PLAY: u16 = 183; pub const TIMER: u16 = 184;
    pub const ERDEV: u16 = 185; pub const IOCTL: u16 = 186; pub const CHDIR: u16 = 187; pub const MKDIR: u16 = 188;
    pub const RMDIR: u16 = 189; pub const SHELL: u16 = 190; pub const ENVIRON: u16 = 191; pub const VIEW: u16 = 192;
    pub const WINDOW: u16 = 193; pub const PMAP: u16 = 194; pub const PALETTE: u16 = 195; pub const LCOPY: u16 = 196;
    pub const CALLS: u16 = 197; pub const PCOPY: u16 = 201; pub const LOCK: u16 = 203; pub const UNLOCK: u16 = 204;
    pub const MKI: u16 = 208; pub const EXTERR: u16 = 215;
}

/// Messages d'erreur (numéros identiques à ceux du GW-BASIC)
fn err_text(n: u8) -> &'static str {
    const LOW: [&str; 30] = [
        "NEXT sans FOR", "Erreur de syntaxe", "RETURN sans GOSUB", "Plus de DATA",
        "Appel de fonction illégal", "Dépassement de capacité", "Mémoire insuffisante",
        "Numéro de ligne indéfini", "Indice hors limites", "Définition en double",
        "Division par zéro", "Illégal en mode direct", "Types incompatibles",
        "Plus d'espace pour les chaînes", "Chaîne trop longue",
        "Formule de chaîne trop complexe", "Impossible de continuer",
        "Fonction utilisateur non définie", "Pas de RESUME", "RESUME sans erreur", "",
        "Opérande manquant", "Débordement du tampon de ligne",
        "Délai du périphérique dépassé", "Défaillance du périphérique", "FOR sans NEXT",
        "Plus de papier", "", "WHILE sans WEND", "WEND sans WHILE",
    ];
    const HIGH: [&str; 27] = [
        "Débordement de FIELD", "Erreur interne", "Mauvais numéro de fichier",
        "Fichier introuvable", "Mauvais mode de fichier", "Fichier déjà ouvert", "",
        "Erreur d'E/S du périphérique", "Le fichier existe déjà", "", "", "Disque plein",
        "Lecture au-delà de la fin", "Mauvais numéro d'enregistrement",
        "Mauvais nom de fichier", "", "Instruction directe dans le fichier",
        "Trop de fichiers", "Périphérique non disponible",
        "Débordement du tampon de communication", "Permission refusée", "Disque pas prêt",
        "Erreur de support du disque", "Fonction avancée", "Renommage entre disques",
        "Erreur d'accès chemin/fichier", "Chemin introuvable",
    ];
    let s = match n {
        1..=30 => LOW[n as usize - 1],
        50..=76 => HIGH[n as usize - 50],
        _ => "",
    };
    if s.is_empty() { "Erreur non imprimable" } else { s }
}

/// Code d'erreur GW-BASIC (les opérations retournent Err(code))
type Res<T = ()> = Result<T, u8>;

fn syn<T>() -> Res<T> { Err(2) }

// ---------------------------------------------------------------------------
// Utilitaires
// ---------------------------------------------------------------------------

fn spaces(n: i64) -> Vec<u8> { vec![b' '; n.clamp(0, 255) as usize] }

/// Équivalent de Copy() du Pascal : position à partir de 1
fn copy(s: &[u8], start: usize, len: usize) -> Vec<u8> {
    let a = start.max(1) - 1;
    if a >= s.len() { return Vec::new(); }
    s[a..(a.saturating_add(len)).min(s.len())].to_vec()
}

fn ltrim(s: &[u8]) -> &[u8] {
    let i = s.iter().position(|&c| c != b' ' && c != 9).unwrap_or(s.len());
    &s[i..]
}

fn rtrim(s: &[u8]) -> &[u8] {
    let i = s.iter().rposition(|&c| c != b' ' && c != 9).map_or(0, |i| i + 1);
    &s[..i]
}

fn upper(s: &[u8]) -> Vec<u8> { s.to_ascii_uppercase() }

fn lossy(s: &[u8]) -> String { String::from_utf8_lossy(s).into_owned() }

fn num_base(l: i64, base: u32) -> String {
    if base == 16 { format!("{:X}", l) } else { format!("{:o}", l) }
}

/// Conversion d'une chaîne d'octets pour l'écran : l'UTF-8 valide est conservé,
/// sinon les octets sont interprétés selon la page de code 437 du PC.
fn to_utf8(s: &[u8]) -> String {
    const HIGH: &str = "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐\
                        └┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\u{a0}";
    match std::str::from_utf8(s) {
        Ok(t) => t.to_string(),
        Err(_) => {
            let high: Vec<char> = HIGH.chars().collect();
            s.iter().map(|&c| if c < 128 { c as char } else { high[c as usize - 128] }).collect()
        }
    }
}

/// Les 18 premiers chiffres décimaux de X (X > 0) : X = d,ddd x 10^E
fn digits(x: f64) -> (Vec<u8>, i32) {
    let s = format!("{:.17e}", x);
    let (m, e) = s.split_once('e').unwrap_or((&s, "0"));
    (m.bytes().filter(u8::is_ascii_digit).collect(), e.parse().unwrap_or(0))
}

/// Ajoute une unité au dernier chiffre ; vrai s'il y a une retenue finale
fn round_up(d: &mut [u8]) -> bool {
    for c in d.iter_mut().rev() {
        if *c == b'9' { *c = b'0'; } else { *c += 1; return false; }
    }
    true
}

/// Équivalent de Str(X:0:N) pour X >= 0, avec arrondi commercial
fn fixed(x: f64, n: usize) -> String {
    let n = n.min(30);
    let (d, e) = if x > 0.0 { digits(x) } else { (vec![b'0'], 0) };
    // Chiffres de la partie entière suivis de N décimales
    let int_len = (e + 1).max(1) as usize;
    let mut all = vec![b'0'; (-e).max(0) as usize];
    all.extend_from_slice(&d);
    let want = int_len + n;
    let up = all.len() > want && all[want] >= b'5';
    all.resize(want, b'0');
    let mut il = int_len;
    if up && round_up(&mut all) {
        all.insert(0, b'1');
        il += 1;
    }
    let mut s = lossy(&all[..il]);
    if n > 0 {
        s.push('.');
        s.push_str(&lossy(&all[il..]));
    }
    s
}

/// Conversion d'un nombre en texte selon les règles du GW-BASIC :
/// 7 chiffres en simple précision, 16 en double précision.
fn num_to_str(x: f64, t: u8) -> String {
    let neg = x < 0.0;
    let x = x.abs();
    let s = if t == b'%' {
        format!("{}", x.round() as i64)
    } else if x == 0.0 {
        "0".to_string()
    } else {
        let p: usize = if t == b'#' { 16 } else { 7 };
        let (mut d, mut e) = digits(x);
        if d.len() > p {
            let up = d[p] >= b'5';
            d.truncate(p);
            if up && round_up(&mut d) {
                d.insert(0, b'1');
                d.truncate(p);
                e += 1;
            }
        }
        while d.len() > 1 && d.last() == Some(&b'0') { d.pop(); }
        let n = d.len() as i32;
        let k = e + 1;
        let d = lossy(&d);
        if k > p as i32 || (k <= 0 && n - k > p as i32) {
            let mut s = d[..1].to_string();
            if n > 1 {
                s.push('.');
                s.push_str(&d[1..]);
            }
            s.push(if t == b'#' { 'D' } else { 'E' });
            s.push(if k < 1 { '-' } else { '+' });
            s + &format!("{:02}", (k - 1).abs())
        } else if k <= 0 {
            format!(".{}{}", "0".repeat((-k) as usize), d)
        } else if n <= k {
            d + &"0".repeat((k - n) as usize)
        } else {
            format!("{}.{}", &d[..k as usize], &d[k as usize..])
        }
    };
    format!("{}{}", if neg { '-' } else { ' ' }, s)
}

/// Format binaire Microsoft (MBF) utilisé par CVS/CVD/MKS$/MKD$
fn mbf_to_num(s: &[u8], n: usize) -> f64 {
    let e = s[n] as i32;
    if e == 0 { return 0.0; }
    let mut m = 0.0f64;
    for i in 0..n {
        let b = if i == n - 1 { s[i] | 0x80 } else { s[i] };
        m = (m + b as f64) / 256.0;
    }
    m *= 2f64.powi(e - 128);
    if s[n - 1] & 0x80 != 0 { -m } else { m }
}

fn num_to_mbf(x: f64, n: usize) -> Vec<u8> {
    let mut s = vec![0u8; n + 1];
    if x != 0.0 && x.is_finite() {
        let neg = x < 0.0;
        let mut x = x.abs();
        let mut e = 128i32;
        while x >= 1.0 { x /= 2.0; e += 1; }
        while x < 0.5 { x *= 2.0; e -= 1; }
        if e > 0 && e < 256 {
            for i in (0..n).rev() {
                x *= 256.0;
                let b = x.trunc();
                x -= b;
                s[i] = b as u8;
            }
            s[n - 1] = (s[n - 1] & 0x7F) | if neg { 0x80 } else { 0 };
            s[n] = e as u8;
        }
    }
    s
}

/// Comparaison avec les jokers * et ? du DOS (sans égard à la casse)
fn wildcard(pat: &str, name: &str) -> bool {
    fn m(p: &[char], n: &[char]) -> bool {
        // Algorithme à retour arrière sur le dernier « * » rencontré
        let (mut i, mut j, mut star, mut mark) = (0, 0, None, 0);
        while j < n.len() {
            if i < p.len() && p[i] == '*' {
                star = Some(i);
                mark = j;
                i += 1;
            } else if i < p.len() && (p[i] == '?' || p[i] == n[j]) {
                i += 1;
                j += 1;
            } else if let Some(s) = star {
                i = s + 1;
                mark += 1;
                j = mark;
            } else {
                return false;
            }
        }
        p[i..].iter().all(|&c| c == '*')
    }
    let lower = |s: &str| s.chars().flat_map(char::to_lowercase).collect::<Vec<_>>();
    pat == "*.*" || m(&lower(pat), &lower(name))
}

/// Fichiers correspondant à un motif : (répertoire, noms triés)
fn find_files(pat: &str, dirs: bool) -> (std::path::PathBuf, Vec<(String, bool)>) {
    let path = std::path::Path::new(pat);
    let (dir, mask) = if path.is_dir() {
        (path.to_path_buf(), "*".to_string())
    } else {
        let d = path.parent().filter(|p| !p.as_os_str().is_empty());
        (d.map_or_else(|| ".".into(), |p| p.to_path_buf()),
         path.file_name().map_or_else(|| "*".into(), |n| n.to_string_lossy().into_owned()))
    };
    let mut names = Vec::new();
    if let Ok(rd) = fs::read_dir(&dir) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let is_dir = e.path().is_dir();
            if (dirs || !is_dir) && wildcard(&mask, &name) { names.push((name, is_dir)); }
        }
    }
    names.sort();
    (dir, names)
}

fn io_err(e: &io::Error) -> u8 {
    use io::ErrorKind as K;
    match e.kind() {
        K::NotFound => 53,
        K::PermissionDenied => 75,
        K::AlreadyExists => 58,
        K::UnexpectedEof => 62,
        K::WriteZero => 61,
        K::InvalidInput => 64,
        _ => 57,
    }
}

// ---------------------------------------------------------------------------
// Services du système (terminal, horloge, son, disque) sans dépendance
// ---------------------------------------------------------------------------

#[cfg(unix)]
mod sys {
    use std::io::Read;
    use std::process::{Command, Stdio};

    #[repr(C)]
    struct Tm {
        sec: i32, min: i32, hour: i32, mday: i32, mon: i32, year: i32,
        wday: i32, yday: i32, isdst: i32,
        gmtoff: isize,
        zone: *const u8,
    }
    extern "C" {
        fn localtime_r(time: *const isize, tm: *mut Tm) -> *mut Tm;
    }

    /// Décalage en secondes entre l'heure locale et UTC
    pub fn utc_offset(t: i64) -> i64 {
        let time = t as isize;
        let mut tm = Tm { sec: 0, min: 0, hour: 0, mday: 0, mon: 0, year: 0, wday: 0,
                          yday: 0, isdst: 0, gmtoff: 0, zone: std::ptr::null() };
        // SAFETY: les deux pointeurs désignent des variables locales valides
        let ok = unsafe { !localtime_r(&time, &mut tm).is_null() };
        if ok { tm.gmtoff as i64 } else { 0 }
    }

    fn stty(args: &[&str]) -> Option<String> {
        let out = Command::new("stty").args(args).stdin(Stdio::inherit()).output().ok()?;
        if !out.status.success() { return None; }
        Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
    }

    pub struct Console { saved: Option<String>, pub raw: bool }

    impl Console {
        pub fn new() -> Console { Console { saved: None, raw: false } }
        /// Mode touche par touche, sans écho ni attente
        pub fn set_raw(&mut self, on: bool) {
            if on == self.raw { return; }
            if on {
                if self.saved.is_none() { self.saved = stty(&["-g"]); }
                if self.saved.is_some() {
                    self.raw = stty(&["-icanon", "-echo", "-isig", "-icrnl", "-ixon",
                                      "min", "0", "time", "0"]).is_some();
                }
            } else if let Some(s) = &self.saved {
                stty(&[s]);
                self.raw = false;
            }
        }
        /// Nombre de rangées et de colonnes du terminal
        pub fn size(&self) -> Option<(usize, usize)> {
            let s = stty(&["size"])?;
            let (r, c) = s.split_once(' ')?;
            Some((r.parse().ok()?, c.parse().ok()?))
        }
        /// Touches disponibles, converties à la manière du PC (0 + code)
        pub fn read_keys(&mut self, keys: &mut std::collections::VecDeque<u8>) {
            if !self.raw { return; }
            let mut buf = [0u8; 256];
            let mut data = Vec::new();
            let mut stdin = std::io::stdin().lock();
            if let Ok(n) = stdin.read(&mut buf) { data.extend_from_slice(&buf[..n]); }
            // Une séquence d'échappement peut arriver en plusieurs morceaux
            while data.len() < 4096 && super::partial_escape(&data) {
                std::thread::sleep(std::time::Duration::from_millis(30));
                match stdin.read(&mut buf) {
                    Ok(n) if n > 0 => data.extend_from_slice(&buf[..n]),
                    _ => break,
                }
            }
            super::map_keys(&data, keys);
        }
    }

    pub fn beep(_freq: u32, ms: u32) -> bool {
        let _ = ms;
        false
    }

    pub fn disk_free() -> u64 {
        Command::new("df").args(["-Pk", "."]).output().ok()
            .and_then(|o| {
                String::from_utf8_lossy(&o.stdout).lines().nth(1)?
                    .split_whitespace().nth(3)?.parse::<u64>().ok()
            })
            .map_or(0, |k| k * 1024)
    }
}

#[cfg(windows)]
mod sys {
    use std::ffi::c_void;

    #[repr(C)]
    struct SystemTime { year: u16, month: u16, dow: u16, day: u16, hour: u16, min: u16, sec: u16, ms: u16 }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetStdHandle(n: u32) -> *mut c_void;
        fn GetConsoleMode(h: *mut c_void, mode: *mut u32) -> i32;
        fn SetConsoleMode(h: *mut c_void, mode: u32) -> i32;
        fn SetConsoleOutputCP(cp: u32) -> i32;
        fn GetLocalTime(t: *mut SystemTime);
        fn Beep(freq: u32, ms: u32) -> i32;
        fn GetDiskFreeSpaceExW(dir: *const u16, avail: *mut u64, total: *mut u64, free: *mut u64) -> i32;
    }
    extern "C" {
        fn _kbhit() -> i32;
        fn _getwch() -> u16;
    }

    const STD_INPUT: u32 = -10i32 as u32;
    const STD_OUTPUT: u32 = -11i32 as u32;

    /// Décalage en secondes entre l'heure locale et UTC
    pub fn utc_offset(t: i64) -> i64 {
        let mut st = SystemTime { year: 0, month: 0, dow: 0, day: 0, hour: 0, min: 0, sec: 0, ms: 0 };
        // SAFETY: la structure locale a la disposition attendue par Windows
        unsafe { GetLocalTime(&mut st) };
        let local = super::days_from_civil(st.year as i64, st.month as i64, st.day as i64) * 86400
            + st.hour as i64 * 3600 + st.min as i64 * 60 + st.sec as i64;
        ((local - t) as f64 / 900.0).round() as i64 * 900
    }

    pub struct Console { saved: Option<u32>, pub raw: bool }

    impl Console {
        pub fn new() -> Console {
            // SAFETY: appels de l'API console avec des pointeurs locaux valides
            unsafe {
                SetConsoleOutputCP(65001);
                let h = GetStdHandle(STD_OUTPUT);
                let mut mode = 0;
                if GetConsoleMode(h, &mut mode) != 0 { SetConsoleMode(h, mode | 4); }
            }
            Console { saved: None, raw: false }
        }
        pub fn set_raw(&mut self, on: bool) {
            if on == self.raw { return; }
            // SAFETY: idem ci-dessus
            unsafe {
                let h = GetStdHandle(STD_INPUT);
                if on {
                    let mut mode = 0;
                    if GetConsoleMode(h, &mut mode) != 0 {
                        self.saved = Some(mode);
                        SetConsoleMode(h, mode & !7); // ni ligne, ni écho, ni Ctrl+C
                        self.raw = true;
                    }
                } else if let Some(mode) = self.saved {
                    SetConsoleMode(h, mode);
                    self.raw = false;
                }
            }
        }
        pub fn size(&self) -> Option<(usize, usize)> { None }
        pub fn read_keys(&mut self, keys: &mut std::collections::VecDeque<u8>) {
            if !self.raw { return; }
            // SAFETY: fonctions de la bibliothèque C sans argument
            unsafe {
                while _kbhit() != 0 {
                    let c = _getwch();
                    if c == 0 || c == 0xE0 {
                        keys.push_back(0);
                        keys.push_back(_getwch() as u8);
                    } else if let Some(ch) = char::from_u32(c as u32) {
                        let mut b = [0u8; 4];
                        keys.extend(ch.encode_utf8(&mut b).bytes());
                    }
                }
            }
        }
    }

    pub fn beep(freq: u32, ms: u32) -> bool {
        // SAFETY: fonction sans pointeur
        unsafe { Beep(freq, ms) != 0 }
    }

    pub fn disk_free() -> u64 {
        let dir = [b'.' as u16, 0];
        let (mut a, mut t, mut f) = (0, 0, 0);
        // SAFETY: chaîne terminée par zéro et pointeurs locaux
        unsafe { GetDiskFreeSpaceExW(dir.as_ptr(), &mut a, &mut t, &mut f) };
        a
    }
}

/// Convertit les séquences d'un terminal en touches étendues du PC
#[cfg(unix)]
fn map_keys(data: &[u8], keys: &mut VecDeque<u8>) {
    const SEQ: [(&[u8], u8); 28] = [
        (b"[A", 72), (b"[B", 80), (b"[C", 77), (b"[D", 75), (b"OA", 72), (b"OB", 80),
        (b"OC", 77), (b"OD", 75), (b"[H", 71), (b"[F", 79), (b"OH", 71), (b"OF", 79),
        (b"[1~", 71), (b"[4~", 79), (b"[2~", 82), (b"[3~", 83), (b"OP", 59), (b"OQ", 60),
        (b"OR", 61), (b"OS", 62), (b"[15~", 63), (b"[17~", 64), (b"[18~", 65),
        (b"[19~", 66), (b"[20~", 67), (b"[21~", 68), (b"[5~", 73), (b"[6~", 81),
    ];
    let mut i = 0;
    while i < data.len() {
        let c = data[i];
        i += 1;
        match c {
            27 => {
                let rest = &data[i..];
                if let Some((s, code)) = SEQ.iter().find(|(s, _)| rest.starts_with(s)) {
                    keys.extend([0, *code]);
                    i += s.len();
                } else if let Some(code) = rest.first().and_then(|&c| alt_code(c)) {
                    keys.extend([0, code]);
                    i += 1;
                } else {
                    keys.push_back(27);
                }
            }
            b'\n' => keys.push_back(b'\r'),
            127 => keys.push_back(8),
            _ => keys.push_back(c),
        }
    }
}

/// Vrai si les données se terminent au milieu d'une séquence d'échappement
#[cfg(unix)]
fn partial_escape(data: &[u8]) -> bool {
    let Some(i) = data.iter().rposition(|&c| c == 27) else { return false };
    match &data[i + 1..] {
        [] | [b'O'] => true,
        [b'[', rest @ ..] => rest.iter().all(|c| c.is_ascii_digit() || *c == b';'),
        _ => false,
    }
}

/// Code de balayage d'Alt+lettre
#[cfg(unix)]
fn alt_code(c: u8) -> Option<u8> {
    for (row, first) in [(&b"qwertyuiop"[..], 16u8), (b"asdfghjkl", 30), (b"zxcvbnm", 44)] {
        if let Some(i) = row.iter().position(|&x| x == c) { return Some(first + i as u8); }
    }
    None
}

/// Nombre de jours depuis le 1er janvier 1970
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + if m <= 2 { 1 } else { 0 }, m, d)
}

// ---------------------------------------------------------------------------
// Données de l'interpréteur
// ---------------------------------------------------------------------------

#[derive(Clone)]
enum Val {
    /// Nombre et son type : %, ! ou #
    N(f64, u8),
    S(Vec<u8>),
}

struct Scalar { name: Vec<u8>, val: Val }

enum ArrData {
    /// Tableaux numériques conservés en octets (GET/PUT, PALETTE, BSAVE)
    Num(Vec<u8>),
    Str(Vec<Vec<u8>>),
}

struct Array { name: Vec<u8>, dims: Vec<i32>, data: ArrData }

/// Référence à une variable simple ou à un élément de tableau
#[derive(Clone, Copy, PartialEq)]
struct Ref { arr: bool, slot: usize, idx: usize, t: u8 }

fn elem_size(t: u8) -> usize {
    match t { b'%' => 2, b'!' | b'$' => 4, _ => 8 }
}

fn get_num(b: &[u8], o: usize, t: u8) -> f64 {
    let n = elem_size(t);
    let mut a = [0u8; 8];
    if o + n <= b.len() { a[..n].copy_from_slice(&b[o..o + n]); }
    match t {
        b'%' => i16::from_le_bytes([a[0], a[1]]) as f64,
        b'!' => f32::from_le_bytes([a[0], a[1], a[2], a[3]]) as f64,
        _ => f64::from_le_bytes(a),
    }
}

fn put_num(b: &mut [u8], o: usize, t: u8, x: f64) {
    let n = elem_size(t);
    if o + n > b.len() { return; }
    match t {
        b'%' => b[o..o + n].copy_from_slice(&(x as i16).to_le_bytes()),
        b'!' => b[o..o + n].copy_from_slice(&(x as f32).to_le_bytes()),
        _ => b[o..o + n].copy_from_slice(&x.to_le_bytes()),
    }
}

struct ForRec { r: Ref, lim: f64, step: f64, lp: usize, pos: usize }

#[derive(Clone, Copy)]
struct GosubRec { lp: usize, pos: usize, fsp: usize, wsp: usize, jmp: bool, ev: usize }

struct Field { f: i32, ofs: usize, len: usize, r: Ref }

enum Handle {
    Input { data: Vec<u8>, pos: usize },
    Output(File),
    Random { file: File, buf: Vec<u8>, rec: u64, eof: bool },
}

struct OpenFile { h: Handle, mode: u8, col: i64, cnt: u64 }

struct Line { num: u16, text: Rc<Vec<u8>> }

// ---------------------------------------------------------------------------
// Écran : texte, image du mode graphique et clavier
// ---------------------------------------------------------------------------

struct Screen {
    tty_in: bool,
    tty_out: bool,
    console: sys::Console,
    out: Vec<u8>,
    /// Touches en attente
    keys: VecDeque<u8>,
    // Texte
    w: usize,
    vtop: usize,
    vbot: usize,
    row: usize,
    col: usize,
    key_line: bool,
    // Graphique
    graph: bool,
    mode: i32,
    gw: i32,
    gh: i32,
    pix: Vec<u8>,
    text: Vec<Option<(char, u8)>>,
    palette: [u8; 16],
    back: u8,
    fore: u8,
    gcol: usize,
    grow: usize,
    dirty: bool,
    rendered: Instant,
    view: Option<(i32, i32, i32, i32)>,
}

impl Screen {
    fn new() -> Screen {
        Screen {
            tty_in: io::stdin().is_terminal(),
            tty_out: io::stdout().is_terminal(),
            console: sys::Console::new(),
            out: Vec::new(),
            keys: VecDeque::new(),
            w: 80, vtop: 1, vbot: 24, row: 1, col: 0,
            key_line: true,
            graph: false, mode: 0, gw: 640, gh: 200,
            pix: Vec::new(), text: Vec::new(),
            palette: Screen::default_palette(),
            back: 0, fore: 15, gcol: 0, grow: 0,
            dirty: false, rendered: Instant::now(), view: None,
        }
    }

    fn default_palette() -> [u8; 16] { [0, 1, 2, 3, 4, 5, 20, 7, 56, 57, 58, 59, 60, 61, 62, 63] }

    /// Vrai lorsque l'écran complet est géré (clavier et affichage sur terminal)
    fn full(&self) -> bool { self.tty_in && self.tty_out }

    fn flush(&mut self) {
        if self.out.is_empty() { return; }
        let mut so = io::stdout().lock();
        if so.write_all(&self.out).and_then(|_| so.flush()).is_err() {
            // Sortie fermée (tube rompu) : on termine comme une commande Unix
            self.console.set_raw(false);
            std::process::exit(0);
        }
        self.out.clear();
    }

    fn put(&mut self, s: &str) {
        self.out.extend_from_slice(s.as_bytes());
        if self.out.len() > 8192 { self.flush(); }
    }

    /// Séquence ANSI, seulement vers un terminal
    fn ansi(&mut self, code: &str) {
        if self.tty_out {
            self.put("\x1b[");
            self.put(code);
        }
    }

    fn goto(&mut self, row: usize, col: usize) {
        self.row = row;
        self.col = col;
        self.ansi(&format!("{};{}H", row, col + 1));
    }

    /// Passage à la ligne suivante dans la fenêtre de texte
    fn new_line(&mut self) {
        self.put("\n");
        self.col = 0;
        self.row = (self.row + 1).min(self.vbot);
    }

    /// Écrit du texte en suivant la position du curseur
    fn write(&mut self, s: &[u8]) {
        for c in to_utf8(s).chars() {
            match c {
                '\n' => self.new_line(),
                '\r' => {
                    self.put("\r");
                    self.col = 0;
                }
                '\x07' => self.put("\x07"),
                '\x08' => {
                    self.put("\x08");
                    self.col = self.col.saturating_sub(1);
                }
                _ => {
                    if self.col >= self.w {
                        // Sans terminal, la sortie n'est pas découpée
                        if self.tty_out { self.put("\r\n"); }
                        self.col = 0;
                        self.row = (self.row + 1).min(self.vbot);
                    }
                    let mut b = [0u8; 4];
                    self.put(c.encode_utf8(&mut b));
                    if c >= ' ' { self.col += 1; }
                }
            }
        }
    }

    fn clear_text(&mut self) {
        if self.full() {
            // Seules les rangées de la fenêtre de texte sont effacées
            if self.vtop == 1 && self.vbot == 24 {
                self.ansi("2J");
            } else {
                for r in self.vtop..=self.vbot {
                    self.ansi(&format!("{};1H", r));
                    self.ansi("2K");
                }
            }
        } else {
            self.ansi("2J");
            if !self.tty_out && self.col > 0 { self.put("\n"); }
        }
        self.goto(self.vtop, 0);
    }

    fn set_region(&mut self) {
        if self.full() {
            self.ansi(&format!("{};{}r", self.vtop, self.vbot));
            self.goto(self.vtop, 0);
        }
    }

    // ----- Texte en mode graphique -----------------------------------------

    /// En mode graphique sur un terminal, le texte fait partie de l'image
    fn graph_text(&self) -> bool { self.graph && self.tty_out }

    fn gr_new_line(&mut self) {
        self.gcol = 0;
        if self.grow < 23 { self.grow += 1; }
    }

    fn gr_out(&mut self, s: &[u8]) {
        for c in to_utf8(s).chars() {
            if c == '\r' {
                self.gr_new_line();
            } else if c >= ' ' {
                if self.gcol >= self.w { self.gr_new_line(); }
                let i = self.grow * 80 + self.gcol;
                if i < self.text.len() { self.text[i] = Some((c, self.fore)); }
                self.gcol += 1;
            }
        }
        self.dirty = true;
    }

    // ----- Image ------------------------------------------------------------
    // Les coordonnées sont relatives à la fenêtre VIEW

    fn view_rect(&self) -> (i32, i32, i32, i32) {
        self.view.unwrap_or((0, 0, self.gw - 1, self.gh - 1))
    }

    fn set_pixel(&mut self, x: i32, y: i32, c: u8) {
        let (x1, y1, x2, y2) = self.view_rect();
        let (x, y) = (x.saturating_add(x1), y.saturating_add(y1));
        if x < x1 || y < y1 || x > x2 || y > y2 { return; }
        let i = (y * self.gw + x) as usize;
        if i < self.pix.len() {
            self.pix[i] = c;
            self.dirty = true;
        }
    }

    fn get_pixel(&self, x: i32, y: i32) -> u8 {
        let (x1, y1, ..) = self.view_rect();
        let (x, y) = (x.saturating_add(x1), y.saturating_add(y1));
        if x < 0 || y < 0 || x >= self.gw || y >= self.gh { return 0; }
        self.pix.get((y * self.gw + x) as usize).copied().unwrap_or(0)
    }

    fn bar(&mut self, x1: i32, y1: i32, x2: i32, y2: i32, c: u8) {
        for y in y1.max(-self.gh)..=y2.min(2 * self.gh) {
            for x in x1.max(-self.gw)..=x2.min(2 * self.gw) {
                self.set_pixel(x, y, c);
            }
        }
    }

    fn line(&mut self, mut x1: i32, mut y1: i32, x2: i32, y2: i32, c: u8) {
        let (dx, dy) = ((x2 - x1).abs(), -(y2 - y1).abs());
        let sx = if x1 < x2 { 1 } else { -1 };
        let sy = if y1 < y2 { 1 } else { -1 };
        let mut e = dx + dy;
        for _ in 0..200000 {
            self.set_pixel(x1, y1, c);
            if x1 == x2 && y1 == y2 { break; }
            let e2 = 2 * e;
            if e2 >= dy { e += dy; x1 += sx; }
            if e2 <= dx { e += dx; y1 += sy; }
        }
    }

    fn rectangle(&mut self, x1: i32, y1: i32, x2: i32, y2: i32, c: u8) {
        self.line(x1, y1, x2, y1, c);
        self.line(x2, y1, x2, y2, c);
        self.line(x2, y2, x1, y2, c);
        self.line(x1, y2, x1, y1, c);
    }

    /// Arc d'ellipse, angles en degrés dans le sens antihoraire
    fn ellipse(&mut self, x: i32, y: i32, a1: i32, mut a2: i32, rx: f64, ry: f64, c: u8) {
        if a2 < a1 { a2 += 360; }
        let steps = (((rx + ry) * (a2 - a1) as f64 / 45.0) as i64).clamp(8, 4000);
        let mut last: Option<(i32, i32)> = None;
        for i in 0..=steps {
            let t = (a1 as f64 + (a2 - a1) as f64 * i as f64 / steps as f64).to_radians();
            let nx = (x as f64 + rx * t.cos()).round().clamp(-32000.0, 32000.0) as i32;
            let ny = (y as f64 - ry * t.sin()).round().clamp(-32000.0, 32000.0) as i32;
            match last {
                None => self.set_pixel(nx, ny, c),
                Some((px, py)) => self.line(px, py, nx, ny, c),
            }
            last = Some((nx, ny));
        }
    }

    fn clear_graph(&mut self) {
        self.pix.iter_mut().for_each(|p| *p = 0);
        self.text.iter_mut().for_each(|t| *t = None);
        self.gcol = 0;
        self.grow = 0;
        self.dirty = true;
    }

    /// Couleur RVB d'une des 64 couleurs EGA
    fn rgb(&self, c: u8) -> String {
        let v = self.palette[(c & 15) as usize] as u32;
        let part = |hi: u32, lo: u32| ((v >> hi) & 1) * 170 + ((v >> lo) & 1) * 85;
        format!("{};{};{}", part(2, 5), part(1, 4), part(0, 3))
    }

    /// Affiche l'écran graphique dans le terminal : 80 colonnes sur 25 lignes,
    /// deux points par caractère (demi-blocs, couleurs 24 bits).
    fn render(&mut self) {
        if !self.graph_text() || !self.dirty { return; }
        self.dirty = false;
        self.rendered = Instant::now();
        let (gw, gh) = (self.gw as usize, self.gh as usize);
        let bw = gw / 80;
        let mut count = vec![[0u16; 16]; 80 * 50];
        for (p, &c) in self.pix.iter().enumerate() {
            if c != 0 {
                let sx = (p % gw) / bw;
                let sy = (p / gw) * 50 / gh;
                count[sy * 80 + sx][(c & 15) as usize] += 1;
            }
        }
        // La couleur la plus fréquente du bloc, pour conserver les traits fins
        let color = |x: usize, y: usize| {
            let (mut best, mut n) = (0u8, 0u16);
            for (c, &v) in count[y * 80 + x].iter().enumerate() {
                if v > n { best = c as u8; n = v; }
            }
            if n == 0 { self.back } else { best }
        };
        let text_w = (80 / self.w).max(1);
        let mut out = String::new();
        // Chaque rangée est positionnée : aucun saut de ligne, donc aucun défilement
        for row in 0..25 {
            out.push_str(&format!("\x1b[{};1H", row + 1));
            for x in 0..80 {
                let cell = x / text_w;
                if let Some(Some((ch, col))) = self.text.get(row * 80 + cell) {
                    if x % text_w == 0 {
                        out.push_str(&format!("\x1b[48;2;{};38;2;{}m{}{}", self.rgb(self.back),
                                              self.rgb(*col), ch, " ".repeat(text_w - 1)));
                    }
                    continue;
                }
                out.push_str(&format!("\x1b[38;2;{};48;2;{}m▀",
                                      self.rgb(color(x, 2 * row)), self.rgb(color(x, 2 * row + 1))));
            }
            out.push_str("\x1b[0m");
        }
        // Le curseur est placé là où le texte suivant sera écrit
        out.push_str(&format!("\x1b[{};{}H", self.grow + 1, self.gcol * text_w + 1));
        self.put(&out);
        self.flush();
    }

    // ----- Clavier ----------------------------------------------------------

    /// Active la lecture touche par touche ; faux si le clavier n'est pas un terminal
    fn raw(&mut self) -> bool {
        if !self.tty_in { return false; }
        self.console.set_raw(true);
        self.console.raw
    }

    /// Lit une ligne sur l'entrée redirigée, None à la fin
    fn read_line(&mut self) -> Option<Vec<u8>> {
        let mut s = Vec::new();
        let mut b = [0u8; 1];
        let mut stdin = io::stdin().lock();
        loop {
            match stdin.read(&mut b) {
                Ok(1) if b[0] == b'\n' => break,
                Ok(1) => s.push(b[0]),
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                _ if s.is_empty() => return None,
                _ => break,
            }
        }
        while s.last() == Some(&b'\r') { s.pop(); }
        Some(s)
    }
}

// ---------------------------------------------------------------------------
// Conversion en jetons (comme le « cruncher » du GW-BASIC)
// ---------------------------------------------------------------------------

fn tok_str(k: u16, r: &mut Vec<u8>) {
    if k <= 126 {
        r.push(0x80 + k as u8);
    } else {
        r.push(0xFF);
        r.push(k as u8);
    }
}

/// Mot réservé à la position i : (jeton, longueur)
fn match_kw(s: &[u8], i: usize) -> Option<(u16, usize)> {
    let up = |j: usize| s.get(j).map_or(0, |c| c.to_ascii_uppercase());
    // « GO TO » et « GO SUB »
    if i + 3 < s.len() && up(i) == b'G' && up(i + 1) == b'O' && up(i + 2) == b' ' {
        let mut j = i + 2;
        while j + 1 < s.len() && s[j] == b' ' { j += 1; }
        if up(j) == b'T' && up(j + 1) == b'O' { return Some((k::GOTO, j + 2 - i)); }
        if up(j) == b'S' && up(j + 1) == b'U' && up(j + 2) == b'B' { return Some((k::GOSUB, j + 3 - i)); }
    }
    for (kw_index, kw) in KW.iter().enumerate().skip(1) {
        let w = kw.as_bytes();
        let n = w.len();
        if n == 0 || i + n > s.len() || !s[i..i + n].eq_ignore_ascii_case(w) { continue; }
        let t = kw_index as u16;
        let after = up(i + n);
        if w[n - 1] == b'(' || t == k::FN || t == k::USR || i + n >= s.len()
            || !(after.is_ascii_alphanumeric() || after == b'.')
        {
            return Some((t, n));
        }
    }
    None
}

fn crunch(s: &[u8]) -> Vec<u8> {
    let mut r = Vec::new();
    let mut i = 0;
    let (mut in_q, mut lit, mut data) = (false, false, false);
    let name_ch = |c: u8| c.is_ascii_alphanumeric() || c == b'.';
    while i < s.len() {
        let c = s[i];
        if lit {
            r.push(c);
        } else if c == b'"' {
            in_q = !in_q;
            r.push(c);
        } else if in_q {
            r.push(c);
        } else if data {
            r.push(c);
            if c == b':' { data = false; }
        } else if c == b'\'' {
            lit = true;
            r.push(c);
        } else if c == b'?' {
            tok_str(k::PRINT, &mut r);
        } else if c.is_ascii_alphabetic() {
            if let Some((t, n)) = match_kw(s, i) {
                tok_str(t, &mut r);
                i += n;
                if t == k::REM { lit = true; }
                if t == k::DATA { data = true; }
                continue;
            }
            while i < s.len() && name_ch(s[i]) {
                r.push(s[i].to_ascii_uppercase());
                i += 1;
            }
            continue;
        } else if c.is_ascii_digit() || c == b'.' {
            while i < s.len() && (s[i].is_ascii_digit() || s[i] == b'.') {
                r.push(s[i]);
                i += 1;
            }
            if i + 1 < s.len() && matches!(s[i].to_ascii_uppercase(), b'E' | b'D')
                && (s[i + 1].is_ascii_digit() || matches!(s[i + 1], b'+' | b'-'))
            {
                r.push(s[i].to_ascii_uppercase());
                r.push(s[i + 1]);
                i += 2;
                while i < s.len() && s[i].is_ascii_digit() {
                    r.push(s[i]);
                    i += 1;
                }
            }
            continue;
        } else if c == b'&' {
            r.push(c);
            i += 1;
            while i < s.len() && (s[i].is_ascii_hexdigit() || matches!(s[i], b'H' | b'h' | b'O' | b'o')) {
                r.push(s[i].to_ascii_uppercase());
                i += 1;
            }
            continue;
        } else if c < 0x80 {
            r.push(c);
        }
        i += 1;
    }
    r
}

/// Conversion inverse pour LIST et SAVE
fn detok(s: &[u8]) -> Vec<u8> {
    let mut r = Vec::new();
    let mut i = 0;
    let (mut in_q, mut lit, mut data) = (false, false, false);
    while i < s.len() {
        let c = s[i];
        if lit {
            r.push(c);
        } else if c == b'"' {
            in_q = !in_q;
            r.push(c);
        } else if in_q {
            r.push(c);
        } else if data {
            r.push(c);
            if c == b':' { data = false; }
        } else if c == b'\'' {
            lit = true;
            r.push(c);
        } else if c >= 0x81 {
            let t = if c == 0xFF {
                i += 1;
                s.get(i).copied().unwrap_or(0) as usize
            } else {
                c as usize - 0x80
            };
            if t <= NK { r.extend_from_slice(KW[t].as_bytes()); }
            if t as u16 == k::REM { lit = true; }
            if t as u16 == k::DATA { data = true; }
        } else {
            r.push(c);
        }
        i += 1;
    }
    r
}

// ---------------------------------------------------------------------------
// Interpréteur
// ---------------------------------------------------------------------------

struct Basic {
    scr: Screen,
    // Programme et position courante
    lines: Vec<Line>,
    cur_line: Rc<Vec<u8>>,
    direct: Rc<Vec<u8>>,
    pos: usize,
    /// Index de la ligne courante à partir de 1, 0 en mode direct
    lp: usize,
    stmt_ptr: usize,
    stmt_pos: usize,
    // Erreurs
    err_num: u8,
    err_lin: u16,
    on_err_line: u16,
    force_line: Option<u16>,
    in_handler: bool,
    res_ptr: usize,
    res_pos: usize,
    // Déroulement
    jumped: bool,
    stop_exec: bool,
    terminated: bool,
    tron: bool,
    break_flag: bool,
    cont_ok: bool,
    cont_jump: bool,
    cont_ptr: usize,
    cont_pos: usize,
    // Variables
    vars: Vec<Option<Scalar>>,
    var_map: HashMap<Vec<u8>, usize>,
    arrays: Vec<Option<Array>>,
    arr_map: HashMap<Vec<u8>, usize>,
    fns: HashMap<Vec<u8>, (usize, usize)>,
    def_t: [u8; 26],
    opt_base: i32,
    fn_depth: u32,
    ev_depth: u32,
    for_stk: Vec<ForRec>,
    gosub_stk: Vec<GosubRec>,
    while_stk: Vec<(usize, usize)>,
    data_ptr: usize,
    data_pos: usize,
    data_line: u16,
    data_in: bool,
    rnd_x: u32,
    // Entrées-sorties
    out_f: i32,
    lp_col: i64,
    files: HashMap<i32, OpenFile>,
    fields: Vec<Field>,
    file_name: String,
    key_list: [Vec<u8>; 10],
    auto_line: u32,
    auto_step: u32,
    is_auto: bool,
    is_edit: bool,
    edit_buf: Vec<u8>,
    show_ok: bool,
    eof_count: u32,
    // Graphiques
    glx: i32,
    gly: i32,
    win: Option<(f64, f64, f64, f64)>,
    win_scr: bool,
    vox: i32,
    voy: i32,
    draw_scale: i32,
    // Divers
    mem: Vec<u8>,
    ticks: u32,
    last_tick: Instant,
    oct: i32,
    plen: i32,
    tempo: i32,
    style: i32,
    ev_line: [u16; 30],
    ev_st: [u8; 30],
    ev_pend: [bool; 30],
    timer_int: f64,
    timer_ref: f64,
    common: Vec<Vec<u8>>,
    env: Vec<(Vec<u8>, Vec<u8>)>,
    var_ptrs: VecDeque<(u16, Ref)>,
    clock_shift: i64,
}

impl Basic {
    fn new() -> Basic {
        let empty = Rc::new(Vec::new());
        let keys: [&[u8]; 10] = [b"LIST ", b"RUN\r", b"LOAD\"", b"SAVE\"", b"CONT\r",
                                 b",\"LPT1", b"TRON\r", b"TROFF\r", b"KEY ", b"SCREEN"];
        let mut b = Basic {
            scr: Screen::new(),
            lines: Vec::new(), cur_line: empty.clone(), direct: empty, pos: 0, lp: 0,
            stmt_ptr: 0, stmt_pos: 0,
            err_num: 0, err_lin: 0, on_err_line: 0, force_line: None, in_handler: false,
            res_ptr: 0, res_pos: 0,
            jumped: false, stop_exec: false, terminated: false, tron: false, break_flag: false,
            cont_ok: false, cont_jump: false, cont_ptr: 0, cont_pos: 0,
            vars: Vec::new(), var_map: HashMap::new(), arrays: Vec::new(), arr_map: HashMap::new(),
            fns: HashMap::new(), def_t: [b'!'; 26], opt_base: 0, fn_depth: 0, ev_depth: 0,
            for_stk: Vec::new(), gosub_stk: Vec::new(), while_stk: Vec::new(),
            data_ptr: 1, data_pos: 0, data_line: 0, data_in: false, rnd_x: 0x4FC752,
            out_f: 0, lp_col: 0, files: HashMap::new(), fields: Vec::new(),
            file_name: String::new(), key_list: keys.map(|k| k.to_vec()),
            auto_line: 10, auto_step: 10, is_auto: false, is_edit: false, edit_buf: Vec::new(),
            show_ok: true, eof_count: 0,
            glx: 0, gly: 0, win: None, win_scr: false, vox: 0, voy: 0, draw_scale: 4,
            mem: vec![0; 65536], ticks: 0, last_tick: Instant::now(),
            oct: 4, plen: 4, tempo: 120, style: 7,
            ev_line: [0; 30], ev_st: [0; 30], ev_pend: [false; 30], timer_int: 1.0, timer_ref: 0.0,
            common: Vec::new(), env: Vec::new(), var_ptrs: VecDeque::new(),
            clock_shift: 0,
        };
        b.clear_all();
        b
    }

    // ----- Analyse du texte de la ligne courante ---------------------------

    fn cur(&self) -> u8 { self.cur_line.get(self.pos).copied().unwrap_or(0) }

    fn skip_sp(&mut self) {
        while matches!(self.cur_line.get(self.pos), Some(b' ' | 9)) { self.pos += 1; }
    }

    fn next_ch(&mut self) -> u8 {
        self.skip_sp();
        self.cur()
    }

    fn tok_at(&self, p: usize) -> u16 {
        match self.cur_line.get(p) {
            Some(0xFF) => self.cur_line.get(p + 1).map_or(0, |&c| c as u16),
            Some(&c) if c >= 0x81 => c as u16 - 0x80,
            _ => 0,
        }
    }

    fn peek_tok(&mut self) -> u16 {
        self.skip_sp();
        self.tok_at(self.pos)
    }

    fn skip_tok(&mut self) { self.pos += if self.cur() == 0xFF { 2 } else { 1 }; }

    fn accept_tok(&mut self, t: u16) -> bool {
        if self.peek_tok() != t { return false; }
        self.skip_tok();
        true
    }

    fn expect_tok(&mut self, t: u16) -> Res {
        if self.accept_tok(t) { Ok(()) } else { syn() }
    }

    fn accept(&mut self, c: u8) -> bool {
        if self.next_ch() != c { return false; }
        self.pos += 1;
        true
    }

    fn expect(&mut self, c: u8) -> Res {
        if self.accept(c) { Ok(()) } else { syn() }
    }

    fn is_digit(&mut self) -> bool { self.next_ch().is_ascii_digit() }

    fn end_of_stmt(&mut self) -> bool {
        let c = self.next_ch();
        c == 0 || c == b':' || c == b'\'' || self.tok_at(self.pos) == k::ELSE
    }

    /// Vrai si un argument facultatif est présent
    fn has_arg(&mut self) -> bool { !self.end_of_stmt() && self.next_ch() != b',' }

    fn skip_to_eol(&mut self) { self.pos = self.cur_line.len(); }

    fn skip_string(&mut self) {
        self.pos += 1;
        while self.pos < self.cur_line.len() && self.cur_line[self.pos] != b'"' { self.pos += 1; }
        self.pos += 1;
    }

    /// Avance jusqu'à la fin d'un DATA (« : » hors guillemets)
    fn skip_data(&mut self) {
        let mut q = false;
        while self.pos < self.cur_line.len() {
            match self.cur_line[self.pos] {
                b'"' => q = !q,
                b':' if !q => return,
                _ => {}
            }
            self.pos += 1;
        }
    }

    /// Avance jusqu'à la fin de l'instruction courante
    fn skip_stmt(&mut self) {
        while self.pos < self.cur_line.len() {
            let c = self.cur_line[self.pos];
            if c == b'"' {
                self.skip_string();
            } else if c == b':' || c == b'\'' || self.tok_at(self.pos) == k::ELSE {
                return;
            } else {
                self.pos += if c == 0xFF { 2 } else { 1 };
            }
        }
    }

    fn def_type(&self, c: u8) -> u8 {
        if c.is_ascii_uppercase() { self.def_t[(c - b'A') as usize] } else { b'!' }
    }

    /// Lecture d'un nom de variable (avec son suffixe de type)
    fn read_name(&mut self) -> Vec<u8> {
        let mut name = Vec::new();
        self.skip_sp();
        while matches!(self.cur(), b'A'..=b'Z' | b'0'..=b'9' | b'.') {
            if name.len() < 40 { name.push(self.cur()); }
            self.pos += 1;
        }
        let mut t = self.cur();
        if matches!(t, b'%' | b'!' | b'#' | b'$') {
            self.pos += 1;
        } else {
            t = self.def_type(name.first().copied().unwrap_or(0));
        }
        name.push(t);
        name
    }

    /// Lit un nom de variable qui doit commencer par une lettre
    fn need_name(&mut self) -> Res<Vec<u8>> {
        if !self.next_ch().is_ascii_uppercase() { return syn(); }
        Ok(self.read_name())
    }

    fn read_word(&mut self) -> Vec<u8> {
        let mut w = Vec::new();
        self.skip_sp();
        while self.cur().is_ascii_uppercase() {
            w.push(self.cur());
            self.pos += 1;
        }
        w
    }

    fn expect_word(&mut self, w: &str) -> Res {
        if self.read_word() == w.as_bytes() { Ok(()) } else { syn() }
    }

    fn parse_line_num(&mut self) -> Res<u16> {
        if !self.is_digit() { return syn(); }
        let mut l: u32 = 0;
        while self.cur().is_ascii_digit() {
            if l < 100000 { l = l * 10 + (self.cur() - b'0') as u32; }
            self.pos += 1;
        }
        if l > 65529 { return syn(); }
        Ok(l as u16)
    }

    // ----- Gestion de la liste des lignes du programme ----------------------

    /// Ok(index à partir de 1) si la ligne existe, sinon Err(position d'insertion)
    fn find_line(&self, n: u16) -> Result<usize, usize> {
        self.lines.binary_search_by_key(&n, |l| l.num).map(|i| i + 1).map_err(|i| i + 1)
    }

    fn store_line(&mut self, num: u16, text: Vec<u8>) -> Res {
        let at = match self.find_line(num) {
            Ok(i) => {
                self.lines.remove(i - 1);
                i
            }
            Err(i) => i,
        };
        if text.is_empty() { return Ok(()); }
        if self.lines.len() >= MAX_LINE { return Err(7); }
        self.lines.insert(at - 1, Line { num, text: Rc::new(text) });
        Ok(())
    }

    fn load_line(&mut self, p: usize) {
        self.cur_line = match p.checked_sub(1) {
            None => self.direct.clone(),
            Some(i) => self.lines.get(i).map_or_else(|| Rc::new(Vec::new()), |l| l.text.clone()),
        };
        self.lp = p;
    }

    fn line_num(&self, p: usize) -> Option<u16> {
        p.checked_sub(1).and_then(|i| self.lines.get(i)).map(|l| l.num)
    }

    // ----- Sorties vers l'écran, l'imprimante ou un fichier -----------------

    fn emit(&mut self, data: &[u8]) -> Res {
        match self.out_f {
            0 => {
                if self.scr.graph_text() { self.scr.gr_out(data); } else { self.scr.write(data); }
            }
            -1 => {
                printer(data);
                self.lp_col += data.len() as i64;
            }
            n => {
                if let Some(f) = self.files.get_mut(&n) {
                    if let Handle::Output(file) = &mut f.h {
                        file.write_all(data).map_err(|_| 57u8)?;
                    }
                    f.col += data.len() as i64;
                    f.cnt += data.len() as u64;
                }
            }
        }
        Ok(())
    }

    fn out_ln(&mut self) -> Res {
        match self.out_f {
            0 => {
                if self.scr.graph_text() { self.scr.gr_new_line(); } else { self.scr.new_line(); }
            }
            -1 => {
                printer(EOL);
                self.lp_col = 0;
            }
            n => {
                self.emit(EOL)?;
                if let Some(f) = self.files.get_mut(&n) { f.col = 0; }
            }
        }
        Ok(())
    }

    /// Texte vers la sortie courante, sans signaler les erreurs d'écriture
    fn say(&mut self, s: &str) { let _ = self.emit(s.as_bytes()); }

    fn out_col(&self) -> i64 {
        match self.out_f {
            0 => (if self.scr.graph_text() { self.scr.gcol } else { self.scr.col }) as i64,
            -1 => self.lp_col,
            n => self.files.get(&n).map_or(0, |f| f.col),
        }
    }

    fn out_width(&self) -> i64 {
        match self.out_f {
            0 => self.scr.w as i64,
            -1 => 80,
            _ => 255,
        }
    }

    fn screen_msg(&mut self, s: &str) {
        self.out_f = 0;
        if self.out_col() > 0 { let _ = self.out_ln(); }
        self.say(s);
        let _ = self.out_ln();
    }

    /// Erreurs « douces » : division par zéro et dépassement en virgule
    /// flottante affichent un message et l'exécution continue.
    fn soft_err(&mut self, n: u8) -> Res {
        if self.on_err_line != 0 && !self.in_handler { return Err(n); }
        let f = self.out_f;
        self.screen_msg(err_text(n));
        self.out_f = f;
        Ok(())
    }

    // ----- Valeurs numériques ------------------------------------------------

    fn fix(&mut self, mut x: f64, mut t: u8) -> Res<Val> {
        if x.abs() > MAX_NUM || x.is_nan() {
            self.soft_err(6)?;
            x = if x < 0.0 { -MAX_NUM } else { MAX_NUM };
        }
        if t == b'%' && !(-32768.0..=32767.0).contains(&x) { t = b'!'; }
        if t == b'!' { x = x as f32 as f64; }
        Ok(Val::N(x, t))
    }

    fn int_val(i: i32) -> Val {
        let t = if (-32768..=32767).contains(&i) { b'%' } else { b'!' };
        Val::N(i as f64, t)
    }

    // ----- Variables et tableaux --------------------------------------------

    fn var_slot(&mut self, name: &[u8]) -> usize {
        if let Some(&i) = self.var_map.get(name) { return i; }
        let t = *name.last().unwrap_or(&b'!');
        let val = if t == b'$' { Val::S(Vec::new()) } else { Val::N(0.0, t) };
        self.vars.push(Some(Scalar { name: name.to_vec(), val }));
        self.var_map.insert(name.to_vec(), self.vars.len() - 1);
        self.vars.len() - 1
    }

    fn make_arr(&mut self, name: &[u8], dims: &[i32]) -> Res<usize> {
        let t = *name.last().unwrap_or(&b'!');
        let mut size: i64 = elem_size(t) as i64;
        for &d in dims {
            if d < self.opt_base { return Err(9); }
            size *= (d - self.opt_base + 1) as i64;
            if size > 65520 { return Err(7); }
        }
        let size = size as usize;
        let data = if t == b'$' {
            ArrData::Str(vec![Vec::new(); size / elem_size(t)])
        } else {
            ArrData::Num(vec![0; size])
        };
        self.arrays.push(Some(Array { name: name.to_vec(), dims: dims.to_vec(), data }));
        self.arr_map.insert(name.to_vec(), self.arrays.len() - 1);
        Ok(self.arrays.len() - 1)
    }

    /// Analyse d'une référence de variable (scalaire ou élément de tableau)
    fn var_ref(&mut self) -> Res<Ref> {
        let name = self.need_name()?;
        let t = *name.last().unwrap_or(&b'!');
        if !matches!(self.cur(), b'(' | b'[') {
            let slot = self.var_slot(&name);
            return Ok(Ref { arr: false, slot, idx: 0, t });
        }
        self.pos += 1;
        let mut sub = Vec::new();
        loop {
            if sub.len() >= MAX_DIM { return Err(9); }
            sub.push(self.eval_i()?);
            if !self.accept(b',') { break; }
        }
        if !(self.accept(b')') || self.accept(b']')) { return syn(); }
        let slot = match self.arr_map.get(&name) {
            Some(&s) => s,
            None => self.make_arr(&name, &vec![10; sub.len()])?,
        };
        let a = self.arrays[slot].as_ref().ok_or(5u8)?;
        if a.dims.len() != sub.len() { return Err(9); }
        let mut idx: usize = 0;
        for (&s, &d) in sub.iter().zip(&a.dims) {
            if s < self.opt_base || s > d { return Err(9); }
            idx = idx * (d - self.opt_base + 1) as usize + (s - self.opt_base) as usize;
        }
        Ok(Ref { arr: true, slot, idx, t })
    }

    fn load(&self, r: Ref) -> Val {
        let zero = || if r.t == b'$' { Val::S(Vec::new()) } else { Val::N(0.0, r.t) };
        if r.arr {
            match self.arrays.get(r.slot).and_then(|a| a.as_ref()).map(|a| &a.data) {
                Some(ArrData::Num(b)) => Val::N(get_num(b, r.idx * elem_size(r.t), r.t), r.t),
                Some(ArrData::Str(v)) => Val::S(v.get(r.idx).cloned().unwrap_or_default()),
                None => zero(),
            }
        } else {
            self.vars.get(r.slot).and_then(|v| v.as_ref()).map_or_else(zero, |v| v.val.clone())
        }
    }

    fn load_n(&self, r: Ref) -> f64 {
        match self.load(r) { Val::N(x, _) => x, _ => 0.0 }
    }

    fn load_s(&self, r: Ref) -> Vec<u8> {
        match self.load(r) { Val::S(s) => s, _ => Vec::new() }
    }

    /// Range une valeur déjà convertie au type de la référence
    fn put(&mut self, r: Ref, val: Val) {
        if r.arr {
            match self.arrays.get_mut(r.slot).and_then(|a| a.as_mut()).map(|a| &mut a.data) {
                Some(ArrData::Num(b)) => {
                    if let Val::N(x, _) = val { put_num(b, r.idx * elem_size(r.t), r.t, x); }
                }
                Some(ArrData::Str(v)) => {
                    if let (Some(slot), Val::S(s)) = (v.get_mut(r.idx), val) { *slot = s; }
                }
                None => {}
            }
        } else if let Some(Some(v)) = self.vars.get_mut(r.slot) {
            v.val = val;
        }
    }

    fn store(&mut self, r: Ref, val: Val) -> Res {
        match val {
            Val::S(s) if r.t == b'$' => self.put(r, Val::S(s)),
            Val::N(x, _) if r.t != b'$' => self.store_num(r, x)?,
            _ => return Err(13),
        }
        Ok(())
    }

    fn store_num(&mut self, r: Ref, x: f64) -> Res {
        let x = match r.t {
            b'%' => cint(x)? as f64,
            b'!' => x as f32 as f64,
            _ => x,
        };
        self.put(r, Val::N(x, r.t));
        Ok(())
    }

    fn drop_fields(&mut self, file: Option<i32>, r: Option<Ref>) {
        self.fields.retain(|f| !(file.map_or(true, |n| f.f == n) && r.map_or(true, |r| f.r == r)));
    }

    fn clear_vars(&mut self) {
        self.fields.clear();
        self.vars.clear();
        self.var_map.clear();
        self.arrays.clear();
        self.arr_map.clear();
        self.fns.clear();
        self.var_ptrs.clear();
        self.for_stk.clear();
    }

    fn reset_run(&mut self) {
        self.for_stk.clear();
        self.gosub_stk.clear();
        self.while_stk.clear();
        self.data_ptr = 1;
        self.data_pos = 0;
        self.data_in = false;
    }

    fn clear_all(&mut self) {
        self.clear_vars();
        self.def_t = [b'!'; 26];
        self.opt_base = 0;
        self.reset_run();
        self.rnd_x = 0x4FC752;
        self.on_err_line = 0;
        self.in_handler = false;
        self.cont_ok = false;
        self.close_all();
        self.ev_st = [0; 30];
        self.ev_pend = [false; 30];
        self.ev_line = [0; 30];
        self.common.clear();
    }

    fn close_file(&mut self, n: i32) {
        if self.files.remove(&n).is_some() { self.drop_fields(Some(n), None); }
    }

    fn close_all(&mut self) {
        self.files.clear();
        self.fields.clear();
    }

    fn check_file(&self, n: i32, mode: u8) -> Res<i32> {
        if !(1..=MAX_FILE).contains(&n) { return Err(52); }
        let m = self.files.get(&n).ok_or(52u8)?.mode;
        if (mode == b'I' && m != b'I') || (mode == b'O' && m != b'O' && m != b'A')
            || (mode == b'R' && m != b'R')
        {
            return Err(54);
        }
        Ok(n)
    }

    fn file_arg(&mut self, mode: u8) -> Res<i32> {
        let n = self.eval_i()?;
        self.check_file(n, mode)
    }

    fn file_len(&mut self, n: i32) -> u64 {
        match self.files.get_mut(&n) {
            Some(f) => match &f.h {
                Handle::Input { data, .. } => data.len() as u64,
                Handle::Output(file) | Handle::Random { file, .. } =>
                    file.metadata().map_or(0, |m| m.len()),
            },
            None => 0,
        }
    }

    fn file_peek(&self, n: i32) -> u8 {
        match self.files.get(&n).map(|f| &f.h) {
            Some(Handle::Input { data, pos }) => data.get(*pos).copied().unwrap_or(26),
            _ => 26,
        }
    }

    fn file_get(&mut self, n: i32) -> u8 {
        let c = self.file_peek(n);
        if let Some(OpenFile { h: Handle::Input { data, pos }, cnt, .. }) = self.files.get_mut(&n) {
            if *pos < data.len() {
                *pos += 1;
                *cnt += 1;
            }
        }
        c
    }

    fn file_eof(&self, n: i32) -> bool { self.file_peek(n) == 26 }
}

/// L'imprimante LPT1 est simulée par le fichier LPT1.TXT
fn printer(data: &[u8]) {
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open("LPT1.TXT") {
        let _ = f.write_all(data);
    }
}

fn cint(x: f64) -> Res<i32> {
    if x <= -32768.5 || x >= 32767.5 || x.is_nan() { return Err(6); }
    Ok(x.round() as i32)
}

/// Équivalent de Word(RoundI(X))
fn word(x: f64) -> u16 { x.round() as i64 as u16 }

// ---------------------------------------------------------------------------
// Horloge, mémoire et clavier
// ---------------------------------------------------------------------------

impl Basic {
    /// Heure locale en secondes depuis 1970 et centièmes
    fn now(&self) -> (i64, u32) {
        let d = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default();
        let t = d.as_secs() as i64;
        (t + sys::utc_offset(t) + self.clock_shift, d.subsec_millis() / 10)
    }

    /// Secondes écoulées depuis minuit
    fn secs(&self) -> f64 {
        let (t, cs) = self.now();
        t.rem_euclid(86400) as f64 + cs as f64 / 100.0
    }

    /// Lit les touches sans attendre, repère Ctrl+C et les touches interceptées
    fn poll_key(&mut self) {
        if !self.scr.raw() { return; }
        let mut new = VecDeque::new();
        self.scr.console.read_keys(&mut new);
        while let Some(c) = new.pop_front() {
            let mut e = 0;
            let mut n = 0usize;
            if c == 0 {
                e = new.pop_front().unwrap_or(0);
                n = match e {
                    59..=68 => e as usize - 58,
                    72 => 11,
                    75 => 12,
                    77 => 13,
                    80 => 14,
                    _ => 0,
                };
            }
            if n > 0 && self.ev_st[n] > 0 {
                self.ev_pend[n] = true;
            } else if c == 3 {
                self.break_flag = true;
            } else if self.scr.keys.len() < 256 {
                self.scr.keys.push_back(c);
                if c == 0 { self.scr.keys.push_back(e); }
            }
        }
    }

    /// Rafraîchit périodiquement l'affichage et le clavier
    fn tick(&mut self) {
        if self.last_tick.elapsed() < Duration::from_millis(30) { return; }
        self.last_tick = Instant::now();
        self.poll_key();
        if self.scr.rendered.elapsed() > Duration::from_millis(100) { self.scr.render(); }
        self.scr.flush();
    }

    /// Attente interruptible par Ctrl+C
    fn delay(&mut self, ms: u64) {
        self.scr.render();
        self.scr.flush();
        let end = Instant::now() + Duration::from_millis(ms);
        while !self.break_flag {
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() { break; }
            std::thread::sleep(left.min(Duration::from_millis(20)));
            self.poll_key();
        }
    }

    /// INKEY$ : une touche si disponible, sinon la chaîne vide
    fn inkey(&mut self) -> Vec<u8> {
        if self.scr.tty_in {
            self.poll_key();
            if self.scr.keys.is_empty() {
                self.scr.render();
                self.scr.flush();
                std::thread::sleep(Duration::from_millis(1));
            }
        } else if self.scr.keys.is_empty() {
            let mut b = [0u8; 1];
            match io::stdin().read(&mut b) {
                Ok(1) => self.scr.keys.push_back(if b[0] == b'\n' { b'\r' } else { b[0] }),
                _ => {
                    // Évite une boucle sans fin quand l'entrée redirigée est épuisée
                    self.eof_count += 1;
                    if self.eof_count > 10000 {
                        self.terminated = true;
                        self.break_flag = true;
                    }
                }
            }
        }
        let n = if self.scr.keys.front() == Some(&0) { 2 } else { 1 };
        let n = n.min(self.scr.keys.len());
        self.scr.keys.drain(..n).collect()
    }

    /// Attend une touche ; None à la fin de l'entrée
    fn get_key(&mut self) -> Option<u8> {
        self.scr.render();
        self.scr.flush();
        loop {
            if let Some(c) = self.scr.keys.pop_front() { return Some(c); }
            if self.scr.raw() {
                self.poll_key();
                if self.break_flag {
                    self.break_flag = false;
                    return Some(3);
                }
                if self.scr.keys.is_empty() { std::thread::sleep(Duration::from_millis(10)); }
            } else {
                let mut b = [0u8; 1];
                match io::stdin().read(&mut b) {
                    Ok(1) => return Some(if b[0] == b'\n' { b'\r' } else { b[0] }),
                    _ => {
                        self.terminated = true;
                        return None;
                    }
                }
            }
        }
    }

    /// Éditeur de ligne (invite, INPUT, LINE INPUT, AUTO, EDIT).
    /// Retourne None après Ctrl+C ou à la fin de l'entrée.
    fn edit_line(&mut self, prefill: &[u8]) -> Option<Vec<u8>> {
        self.scr.render();
        self.scr.flush();
        if !self.scr.raw() {
            // Entrée redirigée (ou terminal sans mode direct) : lecture par ligne
            let line = self.scr.read_line();
            let Some(line) = line else {
                self.terminated = true;
                return None;
            };
            let mut s = prefill.to_vec();
            s.extend_from_slice(&line);
            s.truncate(254);
            if !self.scr.tty_in && !self.scr.graph_text() {
                self.scr.write(&line);
                self.scr.new_line();
            }
            self.scr.col = 0;
            return Some(s);
        }
        let graph = self.scr.graph_text();
        let sx = if graph { self.scr.gcol } else { self.scr.col };
        let mut sy = if graph { self.scr.grow } else { self.scr.row };
        let mut s: Vec<u8> = prefill.to_vec();
        let mut i = s.len();
        let mut old = 0;
        let mut ins = false;
        let mut done = false;
        loop {
            // Réaffichage de la ligne et du curseur
            let text: Vec<char> = to_utf8(&s).chars().collect();
            let len = text.len();
            if graph {
                // La ligne repart toujours de sa première rangée
                let w = self.scr.w;
                let rows = (sx + len.max(old)).saturating_sub(1) / w;
                sy = sy.min(23usize.saturating_sub(rows));
                for n in sx..sx + len.max(old) {
                    if let Some(t) = self.scr.text.get_mut((sy + n / w) * 80 + n % w) { *t = None; }
                }
                self.scr.grow = sy;
                self.scr.gcol = sx;
                self.scr.dirty = true;
                self.scr.gr_out(&s);
                self.scr.render();
            } else {
                let w = self.scr.w;
                self.scr.goto(sy, sx.min(w - 1));
                self.scr.write(&s);
                if old > len { self.scr.write(&spaces((old - len) as i64)); }
                let rows = (sx + len.max(old)).saturating_sub(1) / w;
                if sy + rows > self.scr.vbot { sy = self.scr.vbot.saturating_sub(rows).max(1); }
                if !done {
                    let p = sx + to_utf8(&s[..i]).chars().count();
                    self.scr.goto(sy + p / w, p % w);
                } else {
                    let p = sx + len;
                    self.scr.goto(sy + p.saturating_sub(1) / w, if p == 0 { 0 } else { (p - 1) % w + 1 });
                }
            }
            old = len;
            if done { break; }
            let key = self.get_key()?;
            let mut ext: Vec<u8> = Vec::new();
            match key {
                0 => match self.get_key()? {
                    c @ 16..=50 => {
                        let t = alt_keyword(c);
                        if !t.is_empty() {
                            ext.extend_from_slice(t.as_bytes());
                            ext.push(b' ');
                        }
                    }
                    c @ 59..=68 => ext = self.key_list[c as usize - 59].clone(),
                    71 => i = 0,
                    75 => i = prev_char(&s, i),
                    77 => i = next_char(&s, i),
                    79 => i = s.len(),
                    82 => ins = !ins,
                    83 => {
                        let n = next_char(&s, i);
                        s.drain(i..n);
                    }
                    _ => {}
                },
                3 | 4 if key == 3 || s.is_empty() => {
                    if key == 4 { self.terminated = true; }
                    return None;
                }
                8 => {
                    let p = prev_char(&s, i);
                    s.drain(p..i);
                    i = p;
                }
                b'\r' => done = true,
                27 => {
                    s.clear();
                    i = 0;
                }
                c if c >= b' ' => {
                    ext.push(c);
                    // Les octets suivants d'un caractère UTF-8 sont insérés d'un bloc
                    while (0x80..0xC0).contains(self.scr.keys.front().unwrap_or(&0)) {
                        ext.extend(self.scr.keys.pop_front());
                    }
                }
                _ => {}
            }
            if !ext.is_empty() {
                if ext.last() == Some(&b'\r') {
                    ext.pop();
                    done = true;
                }
                if !ins && i < s.len() {
                    let mut n = i;
                    for _ in 0..to_utf8(&ext).chars().count() { n = next_char(&s, n); }
                    s.drain(i..n);
                }
                s.splice(i..i, ext.iter().copied());
                i += ext.len();
                s.truncate(254);
                i = i.min(s.len());
            }
            if done { i = s.len(); }
        }
        Some(s)
    }

    fn env_get(&self, name: &[u8]) -> Vec<u8> {
        let n = upper(name);
        match self.env.iter().find(|e| e.0 == n) {
            Some(e) => e.1.clone(),
            None => std::env::var(lossy(&n)).or_else(|_| std::env::var(lossy(name)))
                .unwrap_or_default().into_bytes(),
        }
    }

    // ----- Événements --------------------------------------------------------

    fn ev_parse(&mut self, t: u16, is_on: bool) -> Res<usize> {
        let mut x = 0.0;
        if t != k::PEN && (is_on || (t != k::TIMER && t != k::PLAY)) {
            self.expect(b'(')?;
            x = self.eval_n()?;
            self.expect(b')')?;
        }
        let n = x.round() as i64;
        Ok(match t {
            k::KEY => {
                if !(1..=20).contains(&n) { return Err(5); }
                n as usize
            }
            k::TIMER => {
                if is_on {
                    if x <= 0.0 || x > 86400.0 { return Err(5); }
                    self.timer_int = x;
                }
                21
            }
            k::COM => {
                if !(1..=2).contains(&n) { return Err(5); }
                21 + n as usize
            }
            k::PEN => 24,
            k::PLAY => 25,
            _ => {
                if !(0..=6).contains(&n) || n % 2 != 0 { return Err(5); }
                26 + n as usize / 2
            }
        })
    }

    fn ev_set(&mut self, i: usize) -> Res {
        if self.accept_tok(k::ON) {
            self.ev_st[i] = 1;
            if i == 21 { self.timer_ref = self.secs(); }
        } else if self.accept_tok(k::OFF) {
            self.ev_st[i] = 0;
            self.ev_pend[i] = false;
        } else if self.accept_tok(k::STOP) {
            self.ev_st[i] = 2;
        } else {
            return syn();
        }
        Ok(())
    }

    /// Déclenche un événement en attente : GOSUB implicite
    fn fire_event(&mut self) {
        if self.ev_st[21] == 1 {
            let mut s = self.secs() - self.timer_ref;
            if s < 0.0 { s += 86400.0; }
            if s >= self.timer_int {
                self.ev_pend[21] = true;
                self.timer_ref = self.secs();
            }
        }
        for i in 1..30 {
            if self.ev_pend[i] && self.ev_st[i] == 1 && self.ev_line[i] != 0 {
                self.ev_pend[i] = false;
                if let Ok(j) = self.find_line(self.ev_line[i]) {
                    if self.gosub_stk.len() < MAX_GOSUB {
                        self.gosub_stk.push(GosubRec {
                            lp: self.lp, pos: self.pos, fsp: self.for_stk.len(),
                            wsp: self.while_stk.len(), jmp: true, ev: i,
                        });
                        self.ev_st[i] = 2;
                        self.goto_idx(j);
                    }
                }
                return;
            }
        }
    }
}

/// Raccourcis Alt+lettre (code de balayage 16 à 50) vers un mot réservé
fn alt_keyword(c: u8) -> &'static str {
    #[rustfmt::skip]
    const ALT: [u16; 35] = [
        0, k::WIDTH, k::ELSE, k::RUN, k::THEN, 0, k::USING, k::INPUT, k::OPEN, k::PRINT, 0, 0, 0, 0,
        k::AUTO, k::SCREEN, k::DELETE, k::FOR, k::GOTO, k::HEX, 0, k::KEY, k::LOCATE, 0, 0, 0, 0, 0, 0,
        k::XOR, k::COLOR, k::VAL, k::BSAVE, k::NEXT, k::MOTOR,
    ];
    KW[ALT[c as usize - 16] as usize]
}

fn prev_char(s: &[u8], mut i: usize) -> usize {
    if i == 0 { return 0; }
    i -= 1;
    // Recule au début d'un caractère UTF-8
    if std::str::from_utf8(s).is_ok() {
        while i > 0 && (s[i] & 0xC0) == 0x80 { i -= 1; }
    }
    i
}

fn next_char(s: &[u8], mut i: usize) -> usize {
    if i >= s.len() { return s.len(); }
    i += 1;
    if std::str::from_utf8(s).is_ok() {
        while i < s.len() && (s[i] & 0xC0) == 0x80 { i += 1; }
    }
    i
}

// ---------------------------------------------------------------------------
// Évaluation des expressions
// ---------------------------------------------------------------------------

fn as_num(v: Val) -> Res<(f64, u8)> {
    match v { Val::N(x, t) => Ok((x, t)), Val::S(_) => Err(13) }
}

fn as_str(v: Val) -> Res<Vec<u8>> {
    match v { Val::S(s) => Ok(s), Val::N(..) => Err(13) }
}

fn max_t(a: u8, b: u8) -> u8 {
    if a == b'#' || b == b'#' { b'#' } else if a == b'!' || b == b'!' { b'!' } else { b'%' }
}

impl Basic {
    fn eval(&mut self) -> Res<Val> {
        self.ev_depth += 1;
        let r = if self.ev_depth > 30 { Err(7) } else { self.eval_log(0) };
        self.ev_depth -= 1;
        r
    }

    fn eval_s(&mut self) -> Res<Vec<u8>> { as_str(self.eval()?) }

    fn eval_n(&mut self) -> Res<f64> { Ok(as_num(self.eval()?)?.0) }

    fn eval_i(&mut self) -> Res<i32> {
        let x = self.eval_n()?;
        cint(x)
    }

    fn eval_b(&mut self) -> Res<i32> {
        let i = self.eval_i()?;
        if !(0..=255).contains(&i) { return Err(5); }
        Ok(i)
    }

    fn eval_string(&mut self) -> Res<String> { Ok(lossy(&self.eval_s()?)) }

    /// AND, OR, XOR, EQV et IMP (NOT est traité comme opérande)
    fn eval_log(&mut self, lev: usize) -> Res<Val> {
        const OPS: [u16; 5] = [k::IMP, k::EQV, k::XOR, k::OR, k::AND];
        let next = |b: &mut Basic| if lev == 4 { b.eval_rel() } else { b.eval_log(lev + 1) };
        let mut v = next(self)?;
        while self.accept_tok(OPS[lev]) {
            let a = cint(as_num(v)?.0)?;
            let w = next(self)?;
            let b = cint(as_num(w)?.0)?;
            v = Basic::int_val(match lev {
                0 => !a | b,
                1 => !(a ^ b),
                2 => a ^ b,
                3 => a | b,
                _ => a & b,
            });
        }
        Ok(v)
    }

    /// Opérateurs relationnels : = <> >< < > <= =< >= =>
    fn eval_rel(&mut self) -> Res<Val> {
        let mut v = self.eval_add()?;
        loop {
            let mut op = 0;
            loop {
                match self.next_ch() {
                    b'<' => op |= 1,
                    b'=' => op |= 2,
                    b'>' => op |= 4,
                    _ => break,
                }
                self.pos += 1;
            }
            if op == 0 { return Ok(v); }
            let w = self.eval_add()?;
            let ord = match (&v, &w) {
                (Val::S(a), Val::S(b)) => a.cmp(b),
                (Val::N(a, _), Val::N(b, _)) => a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Greater),
                _ => return Err(13),
            };
            let cmp = match ord {
                std::cmp::Ordering::Less => 1,
                std::cmp::Ordering::Equal => 2,
                std::cmp::Ordering::Greater => 4,
            };
            v = Basic::int_val(if op & cmp != 0 { -1 } else { 0 });
        }
    }

    fn eval_add(&mut self) -> Res<Val> {
        let mut v = self.eval_mod()?;
        loop {
            let c = self.next_ch();
            if c != b'+' && c != b'-' { return Ok(v); }
            self.pos += 1;
            v = match v {
                Val::S(mut a) => {
                    if c == b'-' { return Err(13); }
                    let b = as_str(self.eval_mod()?)?;
                    if a.len() + b.len() > MAX_STR { return Err(15); }
                    a.extend_from_slice(&b);
                    Val::S(a)
                }
                Val::N(a, at) => {
                    let (b, bt) = as_num(self.eval_mod()?)?;
                    self.fix(if c == b'+' { a + b } else { a - b }, max_t(at, bt))?
                }
            };
        }
    }

    fn eval_mod(&mut self) -> Res<Val> {
        let mut v = self.eval_int_div()?;
        while self.accept_tok(k::MOD) {
            let a = cint(as_num(v)?.0)?;
            let w = self.eval_int_div()?;
            let b = cint(as_num(w)?.0)?;
            v = self.int_result(a, b, true)?;
        }
        Ok(v)
    }

    /// Division entière \
    fn eval_int_div(&mut self) -> Res<Val> {
        let mut v = self.eval_mul()?;
        while self.next_ch() == b'\\' {
            self.pos += 1;
            let a = cint(as_num(v)?.0)?;
            let w = self.eval_mul()?;
            let b = cint(as_num(w)?.0)?;
            v = self.int_result(a, b, false)?;
        }
        Ok(v)
    }

    fn int_result(&mut self, a: i32, b: i32, is_mod: bool) -> Res<Val> {
        if b == 0 {
            self.soft_err(11)?;
            return Ok(Basic::int_val(if a < 0 { -32768 } else { 32767 }));
        }
        Ok(Basic::int_val(if is_mod { a % b } else { a / b }))
    }

    fn eval_mul(&mut self) -> Res<Val> {
        let mut v = self.eval_neg()?;
        loop {
            let c = self.next_ch();
            if c != b'*' && c != b'/' { return Ok(v); }
            self.pos += 1;
            let (a, at) = as_num(v)?;
            let (b, bt) = as_num(self.eval_neg()?)?;
            v = if c == b'*' {
                self.fix(a * b, max_t(at, bt))?
            } else {
                let t = if max_t(at, bt) == b'#' { b'#' } else { b'!' };
                if b == 0.0 {
                    self.soft_err(11)?;
                    self.fix(if a < 0.0 { -MAX_NUM } else { MAX_NUM }, t)?
                } else {
                    self.fix(a / b, t)?
                }
            };
        }
    }

    fn eval_neg(&mut self) -> Res<Val> {
        match self.next_ch() {
            b'-' => {
                self.pos += 1;
                let (x, t) = as_num(self.eval_neg()?)?;
                self.fix(-x, t)
            }
            b'+' => {
                self.pos += 1;
                self.eval_neg()
            }
            _ => self.eval_pow(),
        }
    }

    fn do_pow(&mut self, mut x: f64, y: f64) -> Res<f64> {
        if y == 0.0 { return Ok(1.0); }
        if x == 0.0 {
            if y < 0.0 {
                self.soft_err(11)?;
                return Ok(MAX_NUM);
            }
            return Ok(0.0);
        }
        let mut neg = false;
        if x < 0.0 {
            if y.fract() != 0.0 { return Err(5); }
            x = -x;
            neg = (y.abs() / 2.0).fract() != 0.0;
        }
        let t = y * x.ln();
        let r = if t > 88.03 {
            self.soft_err(6)?;
            MAX_NUM
        } else if t < -104.0 {
            0.0
        } else if y.fract() == 0.0 && y.abs() <= 64.0 {
            x.powi(y as i32)
        } else {
            t.exp()
        };
        Ok(if neg { -r } else { r })
    }

    fn eval_pow(&mut self) -> Res<Val> {
        let mut v = self.eval_primary()?;
        while self.next_ch() == b'^' {
            self.pos += 1;
            let (a, at) = as_num(v)?;
            let c = self.next_ch();
            let w = if c == b'-' || c == b'+' { self.eval_neg()? } else { self.eval_primary()? };
            let (b, bt) = as_num(w)?;
            let r = self.do_pow(a, b)?;
            v = self.fix(r, if max_t(at, bt) == b'#' { b'#' } else { b'!' })?;
        }
        Ok(v)
    }

    /// Texte entre guillemets, la position étant sur le premier guillemet
    fn quoted(&mut self) -> Vec<u8> {
        self.pos += 1;
        let start = self.pos.min(self.cur_line.len());
        while self.pos < self.cur_line.len() && self.cur_line[self.pos] != b'"' { self.pos += 1; }
        let s = self.cur_line[start..self.pos.min(self.cur_line.len())].to_vec();
        if self.pos < self.cur_line.len() { self.pos += 1; }
        s
    }

    fn eval_primary(&mut self) -> Res<Val> {
        let c = self.next_ch();
        match c {
            b'0'..=b'9' | b'.' | b'&' => {
                let line = self.cur_line.clone();
                let mut p = self.pos;
                let n = self.scan_num(&line, &mut p, false)?;
                self.pos = p;
                match n {
                    Some((x, t)) => Ok(Val::N(x, t)),
                    None => syn(),
                }
            }
            b'"' => Ok(Val::S(self.quoted())),
            b'(' => {
                self.pos += 1;
                let v = self.eval()?;
                self.expect(b')')?;
                Ok(v)
            }
            b'A'..=b'Z' => {
                let r = self.var_ref()?;
                Ok(self.load(r))
            }
            0x81.. => {
                let t = self.tok_at(self.pos);
                self.skip_tok();
                self.eval_func(t)
            }
            0 | b':' => Err(22),
            _ => syn(),
        }
    }

    /// Lecture d'un nombre (constante, VAL, INPUT, READ)
    fn scan_num(&mut self, s: &[u8], p: &mut usize, lenient: bool) -> Res<Option<(f64, u8)>> {
        // En mode tolérant, les blancs sont ignorés à l'intérieur du nombre
        let ch = |p: &mut usize| {
            if lenient {
                while matches!(s.get(*p), Some(b' ' | 9)) { *p += 1; }
            }
            s.get(*p).map_or(0, |c| c.to_ascii_uppercase())
        };
        let mut x = 0.0f64;
        let mut t = b'!';
        let mut neg = false;
        let mut any = false;
        let p0 = *p;
        let mut c = ch(p);
        if lenient && (c == b'+' || c == b'-') {
            neg = c == b'-';
            *p += 1;
            c = ch(p);
        }
        if c == b'&' {
            *p += 1;
            c = ch(p);
            let mut base = 8;
            if c == b'H' {
                base = 16;
                *p += 1;
            } else if c == b'O' {
                *p += 1;
            }
            let mut l: u32 = 0;
            while let Some(d) = (ch(p) as char).to_digit(base) {
                l = l * base + d;
                *p += 1;
                any = true;
                if l > 65535 { return Err(6); }
            }
            x = if l > 32767 { l as f64 - 65536.0 } else { l as f64 };
            t = b'%';
        } else {
            let mut m = String::new();
            let (mut dot, mut exp_s) = (false, false);
            let (mut dig, mut frac, mut exp) = (0i64, 0i64, 0i64);
            loop {
                c = ch(p);
                if c.is_ascii_digit() {
                    any = true;
                    if m.is_empty() && c == b'0' {
                        if dot { frac += 1; }
                    } else if m.len() < 20 {
                        m.push(c as char);
                        if dot { frac += 1; }
                    } else if !dot {
                        frac -= 1;
                    }
                    if !m.is_empty() { dig += 1; }
                } else if c == b'.' && !dot {
                    dot = true;
                } else {
                    break;
                }
                *p += 1;
            }
            if any && (c == b'E' || c == b'D') {
                let mark = *p;
                *p += 1;
                c = ch(p);
                let mut exp_neg = false;
                if c == b'+' || c == b'-' {
                    exp_neg = c == b'-';
                    *p += 1;
                }
                if ch(p).is_ascii_digit() {
                    exp_s = true;
                    if s[mark].to_ascii_uppercase() == b'D' { t = b'#'; }
                    while ch(p).is_ascii_digit() {
                        if exp < 1000 { exp = exp * 10 + (ch(p) - b'0') as i64; }
                        *p += 1;
                    }
                    if exp_neg { exp = -exp; }
                } else {
                    *p = mark;
                }
            }
            c = ch(p);
            if !lenient && matches!(c, b'%' | b'!' | b'#') {
                t = c;
                *p += 1;
            } else if !exp_s {
                if dig > 7 { t = b'#'; } else if !dot { t = b'%'; }
            }
            if !m.is_empty() {
                exp -= frac;
                let mag = m.len() as i64 + exp;
                if mag > 39 {
                    self.soft_err(6)?;
                    x = MAX_NUM;
                } else if mag >= -38 {
                    x = format!("{}E{}", m, exp).parse().unwrap_or(0.0);
                }
                x = x.min(MAX_NUM);
            }
            if t == b'%' && x > 32767.0 {
                if c == b'%' && !lenient { return Err(6); }
                t = b'!';
            }
        }
        if !any { *p = p0; }
        if neg { x = -x; }
        if t == b'%' {
            x = cint(x)? as f64;
        } else if t == b'!' {
            x = x as f32 as f64;
        }
        Ok(if any { Some((x, t)) } else { None })
    }

    /// Appel d'une fonction définie par DEF FN
    fn call_fn(&mut self) -> Res<Val> {
        let name = self.need_name()?;
        let (line, start) = *self.fns.get(&name).ok_or(18u8)?;
        if self.fn_depth >= 8 { return Err(7); }
        let mut args = Vec::new();
        if self.accept(b'(') {
            loop {
                if args.len() >= MAX_PARM { return syn(); }
                args.push(self.eval()?);
                if !self.accept(b',') { break; }
            }
            self.expect(b')')?;
        }
        let save = (self.cur_line.clone(), self.lp, self.pos);
        self.fn_depth += 1;
        self.load_line(line);
        self.pos = start;
        let mut old: Vec<(Ref, Val)> = Vec::new();
        let result = self.fn_body(args, &mut old);
        for (r, v) in old.into_iter().rev() { self.put(r, v); }
        self.cur_line = save.0;
        self.lp = save.1;
        self.pos = save.2;
        self.fn_depth -= 1;
        let v = result?;
        let t = *name.last().unwrap_or(&b'!');
        match v {
            Val::S(s) if t == b'$' => Ok(Val::S(s)),
            Val::N(x, _) if t == b'%' => Ok(Basic::int_val(cint(x)?)),
            Val::N(x, _) if t != b'$' => self.fix(x, t),
            _ => Err(13),
        }
    }

    fn fn_body(&mut self, args: Vec<Val>, old: &mut Vec<(Ref, Val)>) -> Res<Val> {
        let n = args.len();
        let mut args = args.into_iter();
        if self.accept(b'(') {
            loop {
                let Some(v) = args.next() else { return syn() };
                let r = self.var_ref()?;
                if (r.t == b'$') != matches!(v, Val::S(_)) { return Err(13); }
                old.push((r, self.load(r)));
                self.store(r, v)?;
                if !self.accept(b',') { break; }
            }
            self.expect(b')')?;
        }
        if old.len() != n { return syn(); }
        self.expect(b'=')?;
        self.eval()
    }
}

// ---------------------------------------------------------------------------
// Fonctions prédéfinies
// ---------------------------------------------------------------------------

impl Basic {
    /// Fonctions dont le nom se termine par $ non compris dans le mot réservé
    fn dollar(&mut self) -> Res {
        if self.cur() != b'$' { return syn(); }
        self.pos += 1;
        Ok(())
    }

    /// Générateur aléatoire identique à celui du GW-BASIC (congruentiel 24 bits)
    fn do_rnd(&mut self, x: f64) -> f64 {
        if x < 0.0 {
            let l = (x as f32).to_bits();
            self.rnd_x = (l & 0xFFFF) | ((((l >> 16) & 0x7F) | ((l >> 24) & 0x80)) << 16);
        }
        if x != 0.0 {
            self.rnd_x = ((self.rnd_x as u64 * 214013 + 2531011) % 16777216) as u32;
        }
        self.rnd_x as f64 / 16777216.0
    }

    fn ptr_key(r: Ref) -> u16 {
        let base = if r.arr { 0x8000 + r.slot * 1024 } else { 0x1000 + r.slot * 8 };
        (base + r.idx * elem_size(r.t)) as u16
    }

    fn eval_func(&mut self, t: u16) -> Res<Val> {
        let int = Basic::int_val;
        Ok(match t {
            k::FN => self.call_fn()?,
            k::NOT => {
                let v = self.eval_rel()?;
                int(!cint(as_num(v)?.0)?)
            }
            k::ERL => Val::N(self.err_lin as f64, b'!'),
            k::ERR => int(self.err_num as i32),
            k::CSRLIN => {
                int(if self.scr.graph { self.scr.grow as i32 + 1 } else { self.scr.row as i32 })
            }
            k::INKEY => Val::S(self.inkey()),
            k::TIMER => Val::N(self.secs() as f32 as f64, b'!'),
            k::PMAP => {
                self.expect(b'(')?;
                let x = self.eval_n()?;
                self.expect(b',')?;
                let n = self.eval_i()?;
                self.expect(b')')?;
                match n {
                    0 => int(self.map_x(x)),
                    1 => int(self.map_y(x)),
                    2 => Val::N(self.un_x(clip(x)) as f32 as f64, b'!'),
                    3 => Val::N(self.un_y(clip(x)) as f32 as f64, b'!'),
                    _ => return Err(5),
                }
            }
            k::DATE => {
                let (y, m, d) = civil_from_days(self.now().0.div_euclid(86400));
                Val::S(format!("{:02}-{:02}-{}", m, d, y).into_bytes())
            }
            k::TIME => {
                let s = self.now().0.rem_euclid(86400);
                Val::S(format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60).into_bytes())
            }
            k::ERDEV => {
                if self.cur() == b'$' {
                    self.pos += 1;
                    Val::S(Vec::new())
                } else {
                    int(0)
                }
            }
            k::ENVIRON => {
                self.dollar()?;
                self.expect(b'(')?;
                let v = self.eval()?;
                self.expect(b')')?;
                Val::S(match v {
                    Val::S(n) => self.env_get(&n),
                    Val::N(x, _) => {
                        let n = cint(x)?;
                        std::env::vars_os()
                            .nth((n.max(1) - 1) as usize)
                            .filter(|_| n > 0)
                            .map_or_else(Vec::new, |(k, v)| {
                                format!("{}={}", k.to_string_lossy(), v.to_string_lossy()).into_bytes()
                            })
                    }
                })
            }
            k::INPUT => {
                // INPUT$(n[,#f])
                self.dollar()?;
                self.expect(b'(')?;
                let n = self.eval_b()?;
                if n == 0 { return Err(5); }
                let mut file = None;
                if self.accept(b',') {
                    self.accept(b'#');
                    file = Some(self.file_arg(b'I')?);
                }
                self.expect(b')')?;
                let mut s = Vec::new();
                for _ in 0..n {
                    match file {
                        Some(f) => {
                            if self.file_eof(f) { return Err(62); }
                            s.push(self.file_get(f));
                        }
                        None => match self.get_key() {
                            Some(c) => s.push(c),
                            None => break,
                        },
                    }
                }
                Val::S(s)
            }
            k::STRING => {
                self.expect(b'(')?;
                let n = self.eval_b()?;
                self.expect(b',')?;
                let c = match self.eval()? {
                    Val::S(s) => *s.first().ok_or(5u8)?,
                    Val::N(x, _) => {
                        let i = cint(x)?;
                        if !(0..=255).contains(&i) { return Err(5); }
                        i as u8
                    }
                };
                self.expect(b')')?;
                Val::S(vec![c; n as usize])
            }
            k::INSTR => {
                self.expect(b'(')?;
                let mut n = 1;
                let mut s = match self.eval()? {
                    Val::S(s) => Some(s),
                    Val::N(x, _) => {
                        n = cint(x)?;
                        if !(1..=255).contains(&n) { return Err(5); }
                        self.expect(b',')?;
                        None
                    }
                };
                if s.is_none() { s = Some(self.eval_s()?); }
                let s = s.unwrap_or_default();
                self.expect(b',')?;
                let sub = self.eval_s()?;
                self.expect(b')')?;
                let n = n as usize;
                let mut i = 0;
                if n <= s.len() {
                    if sub.is_empty() {
                        i = n;
                    } else if let Some(p) = s[n - 1..].windows(sub.len()).position(|w| w == &sub[..]) {
                        i = p + n;
                    }
                }
                int(i as i32)
            }
            k::LEFT | k::RIGHT | k::MID => {
                self.expect(b'(')?;
                let s = self.eval_s()?;
                self.expect(b',')?;
                let n = self.eval_b()? as usize;
                let mut i = 255;
                if t == k::MID {
                    if n == 0 { return Err(5); }
                    if self.accept(b',') { i = self.eval_b()? as usize; }
                }
                self.expect(b')')?;
                Val::S(match t {
                    k::LEFT => copy(&s, 1, n),
                    k::RIGHT => s[s.len() - n.min(s.len())..].to_vec(),
                    _ => copy(&s, n, i),
                })
            }
            k::RND => {
                let mut x = 1.0;
                if self.accept(b'(') {
                    x = self.eval_n()?;
                    self.expect(b')')?;
                }
                Val::N(self.do_rnd(x) as f32 as f64, b'!')
            }
            k::POINT => {
                self.expect(b'(')?;
                let x = self.eval_n()?;
                if self.accept(b',') {
                    let y = self.eval_n()?;
                    self.expect(b')')?;
                    self.need_graph()?;
                    let (i, n) = (self.map_x(x) - self.vox, self.map_y(y) - self.voy);
                    if i < 0 || n < 0 || i >= self.scr.gw || n >= self.scr.gh {
                        int(-1)
                    } else {
                        int(self.log_color(self.scr.get_pixel(i, n)) as i32)
                    }
                } else {
                    self.expect(b')')?;
                    match x.round() as i64 {
                        0 => int(self.glx),
                        1 => int(self.gly),
                        2 => Val::N(self.un_x(self.glx) as f32 as f64, b'!'),
                        3 => Val::N(self.un_y(self.gly) as f32 as f64, b'!'),
                        _ => return Err(5),
                    }
                }
            }
            k::SCREEN => {
                // SCREEN(ligne,colonne[,z])
                self.expect(b'(')?;
                let n = self.eval_i()?;
                self.expect(b',')?;
                let c = self.eval_i()?;
                let mut i = 0;
                if self.accept(b',') { i = self.eval_i()?; }
                self.expect(b')')?;
                if n < 1 || n > 25 || c < 1 || c > self.scr.w as i32 { return Err(5); }
                int(if i != 0 { 7 } else { 32 })
            }
            k::VARPTR => {
                let is_str = self.cur() == b'$';
                if is_str { self.pos += 1; }
                self.expect(b'(')?;
                if !is_str && self.accept(b'#') {
                    let n = self.file_arg(b' ')?;
                    self.expect(b')')?;
                    return Ok(Val::N((0x100 + n) as f64, b'!'));
                }
                let r = self.var_ref()?;
                self.expect(b')')?;
                let h = Basic::ptr_key(r);
                if !is_str {
                    Val::N(h as f64, b'!')
                } else {
                    self.var_ptrs.push_back((h, r));
                    if self.var_ptrs.len() > 16 { self.var_ptrs.pop_front(); }
                    let c = match r.t { b'%' => 2, b'$' => 3, b'!' => 4, _ => 8 };
                    Val::S(vec![c, h as u8, (h >> 8) as u8])
                }
            }
            k::USR => {
                if self.cur().is_ascii_digit() { self.pos += 1; }
                self.expect(b'(')?;
                let _ = self.eval()?;
                self.expect(b')')?;
                // Aucune routine en langage machine ne peut être appelée
                return Err(5);
            }
            k::IOCTL => {
                if self.cur() == b'$' { self.pos += 1; }
                self.expect(b'(')?;
                self.accept(b'#');
                self.file_arg(b' ')?;
                self.expect(b')')?;
                return Err(5);
            }
            k::LTRIM | k::RTRIM | k::TRIM => {
                self.expect(b'(')?;
                let mut s = self.eval_s()?;
                self.expect(b')')?;
                if t != k::RTRIM { s = ltrim(&s).to_vec(); }
                if t != k::LTRIM { s = rtrim(&s).to_vec(); }
                Val::S(s)
            }
            k::PLAY | k::PEN | k::STICK | k::STRIG | k::EXTERR => {
                self.expect(b'(')?;
                let n = self.eval_i()?;
                self.expect(b')')?;
                if n < 0 || (t == k::STICK && n > 3) || (t == k::STRIG && n > 7)
                    || (t == k::EXTERR && n > 3)
                {
                    return Err(5);
                }
                int(0)
            }
            131..=134 | 136..=158 | 162..=164 | 205..=210 => return self.num_func(t),
            _ => return syn(),
        })
    }

    /// Fonctions à un seul argument
    fn num_func(&mut self, t: u16) -> Res<Val> {
        let int = Basic::int_val;
        self.expect(b'(')?;
        if (162..=164).contains(&t) { self.accept(b'#'); }
        let v = self.eval()?;
        self.expect(b')')?;
        let wants_str = t == k::LEN || t == k::VAL || t == 148 || (205..=207).contains(&t);
        let (x, vt, s) = match v {
            Val::S(s) => {
                if !wants_str && t != k::FRE { return Err(13); }
                (0.0, b'$', s)
            }
            Val::N(x, vt) => {
                if wants_str { return Err(13); }
                (x, vt, Vec::new())
            }
        };
        Ok(match t {
            131 => int(if x > 0.0 { 1 } else if x < 0.0 { -1 } else { 0 }),
            132 => self.fix(x.floor(), vt)?,
            133 => self.fix(x.abs(), vt)?,
            134 => {
                if x < 0.0 { return Err(5); }
                self.fix(x.sqrt(), b'!')?
            }
            136 => self.fix(x.sin(), b'!')?,
            137 => {
                if x <= 0.0 { return Err(5); }
                self.fix(x.ln(), b'!')?
            }
            138 => {
                if x > 88.02969 {
                    self.soft_err(6)?;
                    self.fix(MAX_NUM, b'!')?
                } else {
                    self.fix(x.exp(), b'!')?
                }
            }
            139 => self.fix(x.cos(), b'!')?,
            140 => self.fix(if x.cos() == 0.0 { MAX_NUM } else { x.tan() }, b'!')?,
            141 => self.fix(x.atan(), b'!')?,
            k::FRE => Val::N(60000.0, b'!'),
            143 => int(255),
            144 => int(1 + if self.scr.graph { self.scr.gcol } else { self.scr.col } as i32),
            k::LEN => int(s.len() as i32),
            146 => Val::S(num_to_str(x, vt).into_bytes()),
            k::VAL => {
                let mut i = 0;
                match self.scan_num(&s, &mut i, true)? {
                    Some((x, t)) => self.fix(x, t)?,
                    None => Val::N(0.0, b'!'),
                }
            }
            148 => int(*s.first().ok_or(5u8)? as i32),
            149 => {
                let n = cint(x)?;
                if !(0..=255).contains(&n) { return Err(5); }
                Val::S(vec![n as u8])
            }
            150 => int(self.mem[word(x) as usize] as i32),
            151 => {
                let n = cint(x)?;
                if !(0..=255).contains(&n) { return Err(5); }
                Val::S(vec![b' '; n as usize])
            }
            152 | k::HEX => {
                let mut l = x.round() as i64;
                if !(-32768..=65535).contains(&l) { return Err(6); }
                if l < 0 { l += 65536; }
                Val::S(num_base(l, if t == k::HEX { 16 } else { 8 }).into_bytes())
            }
            154 => int(self.lp_col as i32 + 1),
            155 => int(cint(x)?),
            156 => self.fix(x, b'!')?,
            157 => self.fix(x, b'#')?,
            158 => self.fix(x.trunc(), vt)?,
            162..=164 => {
                let n = self.check_file(cint(x)?, b' ')?;
                let len = self.file_len(n);
                let eof_in = self.file_eof(n);
                let f = self.files.get(&n).ok_or(52u8)?;
                match t {
                    162 => int(match &f.h {
                        Handle::Input { .. } if eof_in => -1,
                        Handle::Random { eof: true, .. } => -1,
                        _ => 0,
                    }),
                    164 => Val::N(len as f64, b'!'),
                    _ => Val::N(match &f.h {
                        Handle::Random { rec, .. } => *rec,
                        _ => f.cnt / 128,
                    } as f64, b'!'),
                }
            }
            205 => {
                if s.len() < 2 { return Err(5); }
                int(i16::from_le_bytes([s[0], s[1]]) as i32)
            }
            206 => {
                if s.len() < 4 { return Err(5); }
                self.fix(mbf_to_num(&s, 3), b'!')?
            }
            207 => {
                if s.len() < 8 { return Err(5); }
                self.fix(mbf_to_num(&s, 7), b'#')?
            }
            k::MKI => Val::S((cint(x)? as i16).to_le_bytes().to_vec()),
            209 => Val::S(num_to_mbf(x, 3)),
            210 => Val::S(num_to_mbf(x, 7)),
            _ => return syn(),
        })
    }
}

// ---------------------------------------------------------------------------
// PRINT, WRITE, INPUT, DATA
// ---------------------------------------------------------------------------

/// Format numérique de PRINT USING
fn fmt_num(x: f64, b: i32, a: i32, fl: u32) -> String {
    let neg = x < 0.0;
    let mut x = x.abs();
    let decimals = a.max(0) as usize;
    let mut width = b + a + 1 + (fl & 2 != 0) as i32 + (fl & 97 != 0) as i32;
    let mut e = 0i32;
    let mut dg = 0i32;
    if fl & 16 != 0 {
        width += 4;
        dg = b;
        if fl & 97 == 0 { dg -= 1; }
        if x != 0.0 {
            e = x.log10().trunc() as i32 - dg + 1;
            let mut m = x / 10f64.powi(e);
            while m >= 10f64.powi(dg) { m /= 10.0; e += 1; }
            while m < 10f64.powi(dg - 1) && dg > 0 { m *= 10.0; e -= 1; }
            m = fixed(m, decimals).parse().unwrap_or(0.0);
            if m >= 10f64.powi(dg) { m /= 10.0; e += 1; }
            x = m;
        }
    }
    let mut s = fixed(x, decimals);
    if (b == 0 || (fl & 16 != 0 && dg == 0)) && s.starts_with("0.") { s.remove(0); }
    if a == 0 && fl & 16 == 0 { s.push('.'); }
    if fl & 8 != 0 {
        let p = s.find('.').unwrap_or(s.len());
        let mut i = p as i32 - 3;
        while i > 0 {
            s.insert(i as usize, ',');
            i -= 3;
        }
    }
    if fl & 16 != 0 {
        s.push('E');
        s.push(if e < 0 { '-' } else { '+' });
        s.push_str(&format!("{:02}", e.abs()));
    }
    if fl & 2 != 0 { s.insert(0, '$'); }
    let sign = if neg { "-" } else if fl & 33 != 0 { "+" } else if fl & 64 != 0 { " " } else { "" };
    if fl & 96 != 0 { s.push_str(sign); } else { s.insert_str(0, sign); }
    let len = s.len() as i32;
    if len > width {
        s.insert(0, '%');
    } else {
        let pad = if fl & 4 != 0 { "*" } else { " " }.repeat((width - len) as usize);
        s.insert_str(0, &pad);
    }
    s
}

/// Vrai si un champ de format PRINT USING commence à la position j.
/// Retourne aussi la fin d'un champ « \   \ ».
fn field_at(f: &[u8], j: usize) -> Option<usize> {
    let c = f[j];
    let n = f.get(j + 1).copied().unwrap_or(0);
    let found = match c {
        b'!' | b'&' | b'#' => true,
        b'\\' => {
            let mut q = j + 1;
            while f.get(q) == Some(&b' ') { q += 1; }
            return if f.get(q) == Some(&b'\\') { Some(q) } else { None };
        }
        b'.' => n == b'#',
        b'+' => matches!(n, b'#' | b'.' | b'$' | b'*'),
        b'$' => n == b'$',
        b'*' => n == b'*',
        _ => false,
    };
    if found { Some(j) } else { None }
}

impl Basic {
    /// Écrit le texte littéral du format jusqu'au prochain champ
    fn using_literal(&mut self, f: &[u8], p: &mut usize, wrap: bool) -> Res {
        loop {
            if *p >= f.len() {
                if !wrap { return Ok(()); }
                *p = 0;
            }
            if field_at(f, *p).is_some() { return Ok(()); }
            if f[*p] == b'_' && *p + 1 < f.len() { *p += 1; }
            self.emit(&f[*p..*p + 1])?;
            *p += 1;
        }
    }

    fn do_using(&mut self) -> Res {
        let f = self.eval_s()?;
        if !(self.accept(b';') || self.accept(b',')) { return syn(); }
        if !(0..f.len()).any(|j| field_at(&f, j).is_some()) { return Err(5); }
        let mut p = 0;
        let mut no_nl = false;
        let at = |p: usize| f.get(p).copied().unwrap_or(0);
        loop {
            self.using_literal(&f, &mut p, true)?;
            let v = self.eval()?;
            match at(p) {
                c @ (b'!' | b'&' | b'\\') => {
                    let s = as_str(v)?;
                    match c {
                        b'!' => {
                            self.emit(&[s.first().copied().unwrap_or(b' ')])?;
                            p += 1;
                        }
                        b'&' => {
                            self.emit(&s)?;
                            p += 1;
                        }
                        _ => {
                            let q = field_at(&f, p).ok_or(5u8)?;
                            let width = q - p + 1;
                            let mut out = copy(&s, 1, width);
                            out.resize(width, b' ');
                            self.emit(&out)?;
                            p = q + 1;
                        }
                    }
                }
                _ => {
                    let (x, _) = as_num(v)?;
                    let (mut fl, mut b, mut a) = (0u32, 0, -1);
                    if at(p) == b'+' {
                        fl = 1;
                        p += 1;
                    }
                    if f[p..].starts_with(b"**$") {
                        fl |= 6;
                        b = 2;
                        p += 3;
                    } else if f[p..].starts_with(b"**") {
                        fl |= 4;
                        b = 2;
                        p += 2;
                    } else if f[p..].starts_with(b"$$") {
                        fl |= 2;
                        b = 1;
                        p += 2;
                    }
                    while matches!(at(p), b'#' | b',') {
                        if at(p) == b',' { fl |= 8; }
                        b += 1;
                        p += 1;
                    }
                    if at(p) == b'.' {
                        a = 0;
                        p += 1;
                        while at(p) == b'#' {
                            a += 1;
                            p += 1;
                        }
                    }
                    if f[p.min(f.len())..].starts_with(b"^^^^") {
                        fl |= 16;
                        p += 4;
                    }
                    if fl & 1 == 0 {
                        if at(p) == b'+' {
                            fl |= 32;
                            p += 1;
                        } else if at(p) == b'-' {
                            fl |= 64;
                            p += 1;
                        }
                    }
                    let out = fmt_num(x, b, a, fl);
                    self.emit(out.as_bytes())?;
                }
            }
            if self.accept(b';') || self.accept(b',') {
                if self.end_of_stmt() {
                    no_nl = true;
                    break;
                }
            } else {
                if !self.end_of_stmt() { return syn(); }
                self.using_literal(&f, &mut p, false)?;
                break;
            }
        }
        if !no_nl { self.out_ln()?; }
        Ok(())
    }

    /// Destination « #n, » facultative de PRINT et WRITE
    fn file_target(&mut self) -> Res {
        if self.accept(b'#') {
            self.out_f = self.file_arg(b'O')?;
            if !self.accept(b',') && !self.end_of_stmt() { return syn(); }
        }
        Ok(())
    }

    /// PRINT, LPRINT, PRINT #
    fn do_print(&mut self, dev: i32) -> Res {
        self.out_f = dev;
        if dev == 0 { self.file_target()?; }
        if self.accept_tok(k::USING) { return self.do_using(); }
        let mut no_nl = false;
        let w = self.out_width();
        while !self.end_of_stmt() {
            let c = self.next_ch();
            no_nl = true;
            let t = self.tok_at(self.pos);
            if c == b';' {
                self.pos += 1;
            } else if c == b',' {
                self.pos += 1;
                let p = self.out_col();
                if w < 255 && p >= w - w % 14 - 14 {
                    self.out_ln()?;
                } else {
                    self.emit(&spaces(14 - p % 14))?;
                }
            } else if t == k::TAB || t == k::SPC {
                self.skip_tok();
                let mut p = self.eval_i()? as i64;
                self.expect(b')')?;
                p = p.max(0);
                if t == k::TAB && p > 0 { p -= 1; }
                if w < 255 { p %= w; }
                if t == k::SPC {
                    self.emit(&spaces(p))?;
                } else {
                    let n = self.out_col();
                    if p > n {
                        self.emit(&spaces(p - n))?;
                    } else if p < n {
                        self.out_ln()?;
                        self.emit(&spaces(p))?;
                    }
                }
            } else {
                no_nl = false;
                let s = match self.eval()? {
                    Val::S(s) => s,
                    Val::N(x, vt) => {
                        let mut s = num_to_str(x, vt).into_bytes();
                        let p = self.out_col() + s.len() as i64;
                        if self.next_ch() != b',' || (w < 255 && p >= w - w % 14 - 14) || (p + 1) % 14 != 0 {
                            s.push(b' ');
                        }
                        s
                    }
                };
                let p = self.out_col();
                if w < 255 && p > 0 && p + s.len() as i64 > w { self.out_ln()?; }
                self.emit(&s)?;
            }
        }
        if !no_nl { self.out_ln()?; }
        Ok(())
    }

    fn do_write(&mut self) -> Res {
        self.out_f = 0;
        self.file_target()?;
        while !self.end_of_stmt() {
            let s = match self.eval()? {
                Val::S(mut s) => {
                    s.insert(0, b'"');
                    s.push(b'"');
                    s
                }
                Val::N(x, t) => num_to_str(x, t).trim_start().as_bytes().to_vec(),
            };
            self.emit(&s)?;
            if self.accept(b',') || self.accept(b';') { self.emit(b",")?; } else { break; }
        }
        self.out_ln()
    }

    /// INPUT # et LINE INPUT #
    fn file_input(&mut self, is_line: bool) -> Res {
        let n = self.file_arg(b'I')?;
        self.expect(b',')?;
        loop {
            let r = self.var_ref()?;
            if self.file_eof(n) { return Err(62); }
            let mut s = Vec::new();
            let mut c = self.file_get(n);
            // Un séparateur non consommé reste à lire
            let mut unget = false;
            if is_line {
                while !matches!(c, 13 | 10 | 26) {
                    if s.len() < MAX_STR { s.push(c); }
                    c = self.file_get(n);
                }
            } else {
                while matches!(c, b' ' | 13 | 10) { c = self.file_get(n); }
                if c == 26 { return Err(62); }
                if c == b'"' && r.t == b'$' {
                    c = self.file_get(n);
                    while !matches!(c, b'"' | 26) {
                        if s.len() < MAX_STR { s.push(c); }
                        c = self.file_get(n);
                    }
                    c = self.file_get(n);
                    while c == b' ' { c = self.file_get(n); }
                } else {
                    while !matches!(c, b',' | 13 | 10 | 26) && (r.t == b'$' || c != b' ') {
                        if s.len() < MAX_STR { s.push(c); }
                        c = self.file_get(n);
                    }
                    if r.t == b'$' {
                        s = rtrim(&s).to_vec();
                    } else {
                        while c == b' ' { c = self.file_get(n); }
                    }
                }
                unget = !matches!(c, b',' | 13 | 10 | 26);
            }
            if c == 13 && self.file_peek(n) == 10 { self.file_get(n); }
            if unget {
                if let Some(OpenFile { h: Handle::Input { pos, .. }, cnt, .. }) = self.files.get_mut(&n) {
                    *pos = pos.saturating_sub(1);
                    *cnt = cnt.saturating_sub(1);
                }
            }
            let v = if r.t == b'$' {
                Val::S(s)
            } else {
                let mut p = 0;
                let (x, t) = self.scan_num(&s, &mut p, true)?.unwrap_or((0.0, b'!'));
                Val::N(x, t)
            };
            self.store(r, v)?;
            if is_line || !self.accept(b',') { return Ok(()); }
        }
    }

    /// Affecte aux variables la réponse à un INPUT ; faux s'il faut recommencer
    fn input_values(&mut self, ln: &[u8], var_pos: usize, assign: bool) -> Res<bool> {
        self.pos = var_pos;
        let mut p = 0;
        let at = |p: usize| ln.get(p).copied();
        loop {
            let r = self.var_ref()?;
            while at(p) == Some(b' ') { p += 1; }
            let v = if r.t == b'$' {
                if at(p) == Some(b'"') {
                    p += 1;
                    let start = p;
                    while p < ln.len() && ln[p] != b'"' { p += 1; }
                    let s = ln[start..p].to_vec();
                    p += 1;
                    while at(p) == Some(b' ') { p += 1; }
                    Val::S(s)
                } else {
                    let start = p.min(ln.len());
                    while p < ln.len() && ln[p] != b',' { p += 1; }
                    Val::S(rtrim(&ln[start..p.min(ln.len())]).to_vec())
                }
            } else {
                let (mut x, mut t) = (0.0, b'!');
                if p < ln.len() && ln[p] != b',' {
                    match self.scan_num(ln, &mut p, true) {
                        Ok(Some(n)) => (x, t) = n,
                        _ => return Ok(false),
                    }
                }
                while at(p) == Some(b' ') { p += 1; }
                if r.t == b'%' && !(-32768.0..=32767.0).contains(&x) { return Ok(false); }
                Val::N(x, t)
            };
            if assign { self.store(r, v)?; }
            if self.accept(b',') {
                if at(p) != Some(b',') { return Ok(false); }
                p += 1;
            } else {
                return Ok(p >= ln.len());
            }
        }
    }

    /// INPUT et LINE INPUT au clavier
    fn do_input(&mut self, is_line: bool) -> Res {
        if self.accept(b'#') { return self.file_input(is_line); }
        let no_cr = self.accept(b';');
        let mut prompt = Vec::new();
        if self.next_ch() == b'"' {
            prompt = self.quoted();
            if self.accept(b';') {
                if !is_line { prompt.extend_from_slice(b"? "); }
            } else if !self.accept(b',') {
                return syn();
            }
        } else if !is_line {
            prompt = b"? ".to_vec();
        }
        let var_pos = self.pos;
        loop {
            self.out_f = 0;
            self.emit(&prompt)?;
            let Some(ln) = self.edit_line(b"") else {
                let _ = self.out_ln();
                self.do_break(self.stmt_pos);
                return Ok(());
            };
            if !no_cr && self.scr.full() { self.out_ln()?; }
            if is_line {
                let r = self.var_ref()?;
                return self.store(r, Val::S(ln));
            }
            // Première passe de validation, seconde d'affectation
            if self.input_values(&ln, var_pos, false)? && self.input_values(&ln, var_pos, true)? {
                return Ok(());
            }
            self.say("?Recommencez depuis le début");
            self.out_ln()?;
        }
    }

    /// Prochain élément DATA
    fn next_data(&mut self) -> Option<Vec<u8>> {
        while self.data_ptr <= self.lines.len() {
            let line = &self.lines[self.data_ptr - 1];
            let text = line.text.clone();
            let num = line.num;
            let mut p = self.data_pos;
            let at = |p: usize| text.get(p).copied();
            if !self.data_in {
                while p < text.len() {
                    let c = text[p];
                    if c == b'"' {
                        p += 1;
                        while p < text.len() && text[p] != b'"' { p += 1; }
                        p += 1;
                    } else if c == b'\'' || c == 0x80 + k::REM as u8 {
                        p = text.len();
                    } else if c == 0x80 + k::DATA as u8 {
                        self.data_in = true;
                        p += 1;
                        break;
                    } else {
                        p += if c == 0xFF { 2 } else { 1 };
                    }
                }
                if !self.data_in {
                    self.data_ptr += 1;
                    self.data_pos = 0;
                    continue;
                }
            }
            while at(p) == Some(b' ') { p += 1; }
            let end = |p: usize| matches!(at(p), None | Some(b',' | b':'));
            let s;
            if at(p) == Some(b'"') {
                p += 1;
                let q = p;
                while p < text.len() && text[p] != b'"' { p += 1; }
                s = text[q.min(p)..p].to_vec();
                while !end(p) { p += 1; }
            } else {
                let q = p.min(text.len());
                while !end(p) { p += 1; }
                s = rtrim(&text[q..p.min(text.len())]).to_vec();
            }
            if at(p) == Some(b',') { p += 1; } else { self.data_in = false; }
            self.data_pos = p;
            self.data_line = num;
            return Some(s);
        }
        None
    }

    fn do_read(&mut self) -> Res {
        loop {
            let r = self.var_ref()?;
            let s = self.next_data().ok_or(4u8)?;
            let v = if r.t == b'$' {
                Val::S(s)
            } else {
                let mut p = 0;
                let (mut x, mut t) = (0.0, b'!');
                if !s.is_empty() {
                    match self.scan_num(&s, &mut p, true)? {
                        Some(n) if p >= s.len() => (x, t) = n,
                        _ => {
                            self.force_line = Some(self.data_line);
                            return syn();
                        }
                    }
                }
                Val::N(x, t)
            };
            self.store(r, v)?;
            if !self.accept(b',') { return Ok(()); }
        }
    }

    fn do_restore(&mut self) -> Res {
        self.data_ptr = 1;
        self.data_pos = 0;
        self.data_in = false;
        if self.is_digit() {
            let n = self.parse_line_num()?;
            self.data_ptr = self.find_line(n).map_err(|_| 8u8)?;
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Fichiers, mémoire et affectations
// ---------------------------------------------------------------------------

impl Basic {
    fn do_open(&mut self) -> Res {
        let first = self.eval_s()?;
        let name;
        let mode;
        let n;
        let mut rl = 128;
        if self.accept_tok(k::FOR) {
            name = first;
            if self.accept_tok(k::INPUT) {
                mode = b'I';
            } else {
                mode = match &self.read_word()[..] {
                    b"OUTPUT" => b'O',
                    b"APPEND" => b'A',
                    b"RANDOM" => b'R',
                    _ => return syn(),
                };
            }
            self.expect_word("AS")?;
            self.accept(b'#');
            n = self.eval_i()?;
            if self.accept_tok(k::LEN) {
                self.expect(b'=')?;
                rl = self.eval_i()?;
            }
        } else {
            mode = first.first().map_or(b' ', u8::to_ascii_uppercase);
            self.expect(b',')?;
            self.accept(b'#');
            n = self.eval_i()?;
            self.expect(b',')?;
            name = self.eval_s()?;
            if self.accept(b',') { rl = self.eval_i()?; }
        }
        if !(1..=MAX_FILE).contains(&n) { return Err(52); }
        if self.files.contains_key(&n) { return Err(55); }
        if !(1..=32767).contains(&rl) { return Err(5); }
        if !matches!(mode, b'I' | b'O' | b'A' | b'R') { return Err(54); }
        if name.is_empty() { return Err(64); }
        let name = lossy(&name);
        let h = match mode {
            b'I' => fs::read(&name).map(|data| Handle::Input { data, pos: 0 }),
            b'O' => File::create(&name).map(Handle::Output),
            b'A' => OpenOptions::new().create(true).append(true).open(&name).map(Handle::Output),
            _ => OpenOptions::new().create(true).read(true).write(true).open(&name)
                .map(|file| Handle::Random { file, buf: vec![0; rl as usize], rec: 0, eof: false }),
        };
        let h = h.map_err(|e| path_err(&e, &name))?;
        self.files.insert(n, OpenFile { h, mode, col: 0, cnt: 0 });
        Ok(())
    }

    fn do_close(&mut self) -> Res {
        if self.end_of_stmt() {
            self.close_all();
            return Ok(());
        }
        loop {
            self.accept(b'#');
            let n = self.eval_i()?;
            if !(1..=MAX_FILE).contains(&n) { return Err(52); }
            self.close_file(n);
            if !self.accept(b',') { return Ok(()); }
        }
    }

    /// Recopie le tampon d'un fichier direct dans les variables FIELD
    fn sync_fields(&mut self, n: i32) {
        let Some(OpenFile { h: Handle::Random { buf, .. }, .. }) = self.files.get(&n) else { return };
        let updates: Vec<(Ref, Vec<u8>)> = self.fields.iter().filter(|f| f.f == n)
            .map(|f| (f.r, copy(buf, f.ofs + 1, f.len))).collect();
        for (r, s) in updates { self.put(r, Val::S(s)); }
    }

    fn do_field(&mut self) -> Res {
        self.accept(b'#');
        let n = self.file_arg(b'R')?;
        let len = match self.files.get(&n).map(|f| &f.h) {
            Some(Handle::Random { buf, .. }) => buf.len(),
            _ => return Err(54),
        };
        let mut o = 0;
        while self.accept(b',') {
            let w = self.eval_b()? as usize;
            self.expect_word("AS")?;
            let r = self.var_ref()?;
            if r.t != b'$' { return Err(13); }
            if o + w > len { return Err(50); }
            self.drop_fields(None, Some(r));
            self.fields.push(Field { f: n, ofs: o, len: w, r });
            o += w;
        }
        self.sync_fields(n);
        Ok(())
    }

    fn do_file_get_put(&mut self, is_put: bool) -> Res {
        self.accept(b'#');
        let n = self.file_arg(b'R')?;
        let mut rec = match self.files.get(&n).map(|f| &f.h) {
            Some(Handle::Random { rec, .. }) => *rec as f64 + 1.0,
            _ => return Err(54),
        };
        if self.accept(b',') { rec = self.eval_n()?.trunc(); }
        if !(1.0..=16777215.0).contains(&rec) { return Err(63); }
        if let Some(OpenFile { h: Handle::Random { file, buf, rec: last, eof }, .. }) = self.files.get_mut(&n) {
            let at = (rec as u64 - 1) * buf.len() as u64;
            file.seek(SeekFrom::Start(at)).map_err(|e| io_err(&e))?;
            if is_put {
                file.write_all(buf).map_err(|e| io_err(&e))?;
            } else {
                buf.iter_mut().for_each(|b| *b = 0);
                let mut got = 0;
                while got < buf.len() {
                    match file.read(&mut buf[got..]) {
                        Ok(0) => break,
                        Ok(c) => got += c,
                        Err(e) => return Err(io_err(&e)),
                    }
                }
                *eof = got < buf.len();
            }
            *last = rec as u64;
        }
        if !is_put { self.sync_fields(n); }
        Ok(())
    }

    /// LSET et RSET
    fn do_lr_set(&mut self, is_r: bool) -> Res {
        let r = self.var_ref()?;
        if r.t != b'$' { return Err(13); }
        self.expect(b'=')?;
        let mut v = self.eval_s()?;
        let field = self.fields.iter().find(|f| f.r == r).map(|f| (f.f, f.ofs, f.len));
        let len = field.map_or_else(|| self.load_s(r).len(), |f| f.2);
        v.truncate(len);
        let pad = vec![b' '; len - v.len()];
        let s = if is_r { [pad, v].concat() } else { [v, pad].concat() };
        if let Some((n, ofs, len)) = field {
            if let Some(OpenFile { h: Handle::Random { buf, .. }, .. }) = self.files.get_mut(&n) {
                if ofs + len <= buf.len() { buf[ofs..ofs + len].copy_from_slice(&s); }
            }
        }
        self.put(r, Val::S(s));
        Ok(())
    }

    /// Référence à un tableau (nom seul ou élément de départ) : (slot, octet)
    fn arr_ref(&mut self) -> Res<(usize, usize)> {
        self.skip_sp();
        let start = self.pos;
        let name = self.need_name()?;
        let mut o = 0;
        if matches!(self.cur(), b'(' | b'[') {
            self.pos = start;
            let r = self.var_ref()?;
            o = r.idx * elem_size(r.t);
        }
        let slot = *self.arr_map.get(&name).ok_or(5u8)?;
        Ok((slot, o))
    }

    /// BSAVE "fichier",déplacement,longueur et BLOAD "fichier"[,déplacement]
    fn do_bsave_load(&mut self, is_load: bool) -> Res {
        let name = self.eval_string()?;
        let mut o = 0u16;
        let mut len = 0u16;
        let has_o = self.accept(b',');
        if has_o { o = word(self.eval_n()?); }
        if !is_load {
            self.expect(b',')?;
            len = word(self.eval_n()?);
        }
        if is_load {
            let data = fs::read(&name).map_err(|e| path_err(&e, &name))?;
            if data.len() < 7 || data[0] != 0xFD { return Err(54); }
            if !has_o { o = u16::from_le_bytes([data[3], data[4]]); }
            let len = u16::from_le_bytes([data[5], data[6]]) as usize;
            for (i, &b) in data[7..].iter().take(len).enumerate() {
                self.mem[o.wrapping_add(i as u16) as usize] = b;
            }
        } else {
            let mut data = vec![0xFD, 0, 0];
            data.extend_from_slice(&o.to_le_bytes());
            data.extend_from_slice(&len.to_le_bytes());
            data.extend((0..len).map(|i| self.mem[o.wrapping_add(i) as usize]));
            fs::write(&name, data).map_err(|e| path_err(&e, &name))?;
        }
        Ok(())
    }

    /// CALL et CALLS : aucune routine en langage machine ne peut être exécutée
    fn do_call(&mut self) -> Res {
        self.need_name()?;
        if self.accept(b'(') {
            loop {
                self.var_ref()?;
                if !self.accept(b',') { break; }
            }
            self.expect(b')')?;
        }
        Err(5)
    }

    fn do_wait(&mut self) -> Res {
        self.eval_n()?;
        self.expect(b',')?;
        self.eval_b()?;
        if self.accept(b',') { self.eval_b()?; }
        Ok(())
    }

    fn do_let(&mut self) -> Res {
        let r = self.var_ref()?;
        self.expect(b'=')?;
        let v = self.eval()?;
        self.store(r, v)
    }

    fn do_mid_stmt(&mut self) -> Res {
        self.expect(b'(')?;
        let r = self.var_ref()?;
        if r.t != b'$' { return Err(13); }
        self.expect(b',')?;
        let n = self.eval_b()? as usize;
        let mut m = 255;
        if self.accept(b',') { m = self.eval_b()? as usize; }
        self.expect(b')')?;
        self.expect(b'=')?;
        let s = self.eval_s()?;
        let mut v = self.load_s(r);
        if n == 0 || n > v.len() { return Err(5); }
        let m = m.min(s.len()).min(v.len() - n + 1);
        v[n - 1..n - 1 + m].copy_from_slice(&s[..m]);
        self.put(r, Val::S(v));
        Ok(())
    }

    fn do_dim(&mut self) -> Res {
        loop {
            let name = self.need_name()?;
            if !(self.accept(b'(') || self.accept(b'[')) { return syn(); }
            let mut d = Vec::new();
            loop {
                if d.len() >= MAX_DIM { return Err(9); }
                d.push(self.eval_i()?);
                if !self.accept(b',') { break; }
            }
            if !(self.accept(b')') || self.accept(b']')) { return syn(); }
            if self.arr_map.contains_key(&name) { return Err(10); }
            self.make_arr(&name, &d)?;
            if !self.accept(b',') { return Ok(()); }
        }
    }

    fn do_erase(&mut self) -> Res {
        loop {
            let name = self.need_name()?;
            if self.accept(b'(') { self.expect(b')')?; }
            let slot = self.arr_map.remove(&name).ok_or(5u8)?;
            self.arrays[slot] = None;
            if !self.accept(b',') { return Ok(()); }
        }
    }

    fn do_option(&mut self) -> Res {
        self.expect_word("BASE")?;
        let n = self.parse_line_num()?;
        if n > 1 { return syn(); }
        if !self.arr_map.is_empty() { return Err(10); }
        self.opt_base = n as i32;
        Ok(())
    }

    fn do_def(&mut self) -> Res {
        if self.accept_tok(k::FN) {
            if self.lp == 0 { return Err(12); }
            let name = self.need_name()?;
            self.fns.insert(name, (self.lp, self.pos));
            self.skip_stmt();
        } else if self.accept_tok(k::USR) {
            if self.cur().is_ascii_digit() { self.pos += 1; }
            self.expect(b'=')?;
            self.eval_n()?;
        } else {
            self.expect_word("SEG")?;
            if self.accept(b'=') { self.eval_n()?; }
        }
        Ok(())
    }

    fn do_def_type(&mut self, t: u16) -> Res {
        let c = match t { 44 => b'$', 45 => b'%', 46 => b'!', _ => b'#' };
        loop {
            let d = self.next_ch();
            if !d.is_ascii_uppercase() { return syn(); }
            self.pos += 1;
            let mut e = d;
            if self.accept(b'-') {
                e = self.next_ch();
                if !e.is_ascii_uppercase() { return syn(); }
                self.pos += 1;
            }
            for f in d..=e { self.def_t[(f - b'A') as usize] = c; }
            if !self.accept(b',') { return Ok(()); }
        }
    }

    fn do_swap(&mut self) -> Res {
        let a = self.var_ref()?;
        self.expect(b',')?;
        let b = self.var_ref()?;
        if a.t != b.t { return Err(13); }
        let (va, vb) = (self.load(a), self.load(b));
        self.put(a, vb);
        self.put(b, va);
        Ok(())
    }

    // ----- Contrôle du déroulement ------------------------------------------

    fn goto_idx(&mut self, i: usize) {
        self.load_line(i);
        self.pos = 0;
        self.jumped = true;
        if self.tron {
            if let Some(n) = self.line_num(i) { self.say(&format!("[{}]", n)); }
        }
    }

    fn jump_to(&mut self, n: u16) -> Res {
        let i = self.find_line(n).map_err(|_| 8u8)?;
        self.goto_idx(i);
        Ok(())
    }

    fn do_break(&mut self, p: usize) {
        match self.line_num(self.lp) {
            Some(n) => {
                self.screen_msg(&format!("Interrompu à la ligne {}", n));
                self.cont_ok = true;
                self.cont_ptr = self.lp;
                self.cont_pos = p;
                self.cont_jump = true;
            }
            None => self.screen_msg("Interrompu"),
        }
        self.stop_exec = true;
    }

    /// Recherche du NEXT (ou WEND) correspondant, en sautant les blocs imbriqués
    fn scan_to(&mut self, open: u16, close: u16) -> bool {
        let mut depth = 0;
        loop {
            if self.pos >= self.cur_line.len() {
                if self.lp == 0 || self.lp >= self.lines.len() { return false; }
                self.load_line(self.lp + 1);
                self.pos = 0;
                continue;
            }
            let c = self.cur_line[self.pos];
            if c == b'"' {
                self.skip_string();
                continue;
            }
            if c == b'\'' {
                self.skip_to_eol();
                continue;
            }
            let t = self.tok_at(self.pos);
            if t > 0 { self.skip_tok(); } else { self.pos += 1; }
            if t == k::REM {
                self.skip_to_eol();
            } else if t == k::DATA {
                self.skip_data();
            } else if t == open {
                depth += 1;
            } else if t == close {
                if close != k::NEXT {
                    if depth == 0 { return true; }
                    depth -= 1;
                    continue;
                }
                loop {
                    if self.next_ch().is_ascii_uppercase() { self.read_name(); }
                    if depth == 0 { return true; }
                    depth -= 1;
                    if !self.accept(b',') { break; }
                }
            }
        }
    }

    fn do_next(&mut self) -> Res {
        loop {
            if self.for_stk.is_empty() { return Err(1); }
            let mut i = self.for_stk.len() - 1;
            if !self.end_of_stmt() {
                let r = self.var_ref()?;
                i = self.for_stk.iter().rposition(|f| f.r == r).ok_or(1u8)?;
            }
            self.for_stk.truncate(i + 1);
            let f = &self.for_stk[i];
            let (r, lim, step, lp, pos) = (f.r, f.lim, f.step, f.lp, f.pos);
            let x = self.load_n(r) + step;
            self.store_num(r, x)?;
            let x = self.load_n(r);
            if (step >= 0.0 && x <= lim) || (step < 0.0 && x >= lim) {
                self.load_line(lp);
                self.pos = pos;
                return Ok(());
            }
            self.for_stk.pop();
            if !self.accept(b',') { return Ok(()); }
        }
    }

    fn do_for(&mut self) -> Res {
        let r = self.var_ref()?;
        if r.t == b'$' { return Err(13); }
        self.expect(b'=')?;
        let x = self.eval_n()?;
        self.expect_tok(k::TO)?;
        let mut lim = self.eval_n()?;
        let mut step = 1.0;
        if self.accept_tok(k::STEP) { step = self.eval_n()?; }
        if !self.end_of_stmt() { return syn(); }
        match r.t {
            b'%' => {
                lim = cint(lim)? as f64;
                step = cint(step)? as f64;
            }
            b'!' => {
                lim = lim as f32 as f64;
                step = step as f32 as f64;
            }
            _ => {}
        }
        self.store_num(r, x)?;
        if let Some(i) = self.for_stk.iter().rposition(|f| f.r == r) { self.for_stk.truncate(i); }
        if self.for_stk.len() >= MAX_FOR { return Err(7); }
        self.for_stk.push(ForRec { r, lim, step, lp: self.lp, pos: self.pos });
        let v = self.load_n(r);
        if (step >= 0.0 && v > lim) || (step < 0.0 && v < lim) {
            self.for_stk.pop();
            if !self.scan_to(k::FOR, k::NEXT) { return Err(26); }
            if self.accept(b',') { self.do_next()?; }
        }
        Ok(())
    }

    fn do_while(&mut self) -> Res {
        let p = self.stmt_pos;
        let x = self.eval_n()?;
        let top = self.while_stk.last() == Some(&(self.lp, p));
        if x != 0.0 {
            if !top {
                if self.while_stk.len() >= MAX_WHILE { return Err(7); }
                self.while_stk.push((self.lp, p));
            }
        } else {
            if top { self.while_stk.pop(); }
            if !self.scan_to(k::WHILE, k::WEND) { return Err(29); }
        }
        Ok(())
    }

    fn do_wend(&mut self) -> Res {
        let &(lp, pos) = self.while_stk.last().ok_or(30u8)?;
        self.load_line(lp);
        self.pos = pos;
        self.jumped = true;
        Ok(())
    }

    fn push_gosub(&mut self, n: u16) -> Res {
        if self.gosub_stk.len() >= MAX_GOSUB { return Err(7); }
        let rec = GosubRec {
            lp: self.lp, pos: self.pos, fsp: self.for_stk.len(),
            wsp: self.while_stk.len(), jmp: false, ev: 0,
        };
        self.jump_to(n)?;
        self.gosub_stk.push(rec);
        Ok(())
    }

    fn do_return(&mut self) -> Res {
        let g = self.gosub_stk.pop().ok_or(3u8)?;
        self.for_stk.truncate(g.fsp);
        self.while_stk.truncate(g.wsp);
        if g.ev > 0 && self.ev_st[g.ev] == 2 { self.ev_st[g.ev] = 1; }
        if self.is_digit() {
            let n = self.parse_line_num()?;
            self.jump_to(n)?;
        } else {
            self.load_line(g.lp);
            self.pos = g.pos;
            self.jumped = g.jmp;
        }
        Ok(())
    }

    fn do_on(&mut self) -> Res {
        let t = self.peek_tok();
        if matches!(t, k::KEY | k::TIMER | k::COM | k::PEN | k::PLAY | k::STRIG) {
            self.skip_tok();
            let n = self.ev_parse(t, true)?;
            self.expect_tok(k::GOSUB)?;
            let l = self.parse_line_num()?;
            if l != 0 && self.find_line(l).is_err() { return Err(8); }
            self.ev_line[n] = l;
            return Ok(());
        }
        if self.accept_tok(k::ERROR) {
            self.expect_tok(k::GOTO)?;
            let l = self.parse_line_num()?;
            if l == 0 {
                self.on_err_line = 0;
                if self.in_handler {
                    self.force_line = Some(self.err_lin);
                    return Err(self.err_num);
                }
            } else {
                self.find_line(l).map_err(|_| 8u8)?;
                self.on_err_line = l;
            }
            return Ok(());
        }
        let n = self.eval_i()?;
        if !(0..=255).contains(&n) { return Err(5); }
        let is_sub = self.accept_tok(k::GOSUB);
        if !is_sub && !self.accept_tok(k::GOTO) { return syn(); }
        let mut count = 0;
        let mut target = None;
        loop {
            count += 1;
            let l = self.parse_line_num()?;
            if count == n { target = Some(l); }
            if !self.accept(b',') { break; }
        }
        match target {
            Some(l) if is_sub => self.push_gosub(l),
            Some(l) => self.jump_to(l),
            None => Ok(()),
        }
    }

    fn do_if(&mut self) -> Res {
        let cond = self.eval_n()? != 0.0;
        self.accept(b',');
        let mut is_goto = self.accept_tok(k::GOTO);
        if !is_goto && !self.accept_tok(k::THEN) { return syn(); }
        if !cond {
            // Recherche du ELSE correspondant en tenant compte des IF imbriqués
            is_goto = false;
            let mut depth = 0;
            loop {
                if self.pos >= self.cur_line.len() { return Ok(()); }
                let c = self.cur_line[self.pos];
                if c == b'"' {
                    self.skip_string();
                } else if c == b'\'' {
                    self.skip_to_eol();
                } else {
                    let t = self.tok_at(self.pos);
                    if t > 0 { self.skip_tok(); } else { self.pos += 1; }
                    if t == k::REM {
                        self.skip_to_eol();
                    } else if t == k::DATA {
                        self.skip_data();
                    } else if t == k::IF {
                        depth += 1;
                    } else if t == k::ELSE {
                        if depth == 0 { break; }
                        depth -= 1;
                    }
                }
            }
        }
        if self.is_digit() {
            let n = self.parse_line_num()?;
            self.jump_to(n)
        } else if is_goto {
            syn()
        } else {
            self.jumped = true;
            Ok(())
        }
    }
}

/// Erreur d'ouverture : « Chemin introuvable » si le répertoire n'existe pas
fn path_err(e: &io::Error, name: &str) -> u8 {
    let parent = std::path::Path::new(name).parent();
    if e.kind() == io::ErrorKind::NotFound
        && parent.map_or(false, |p| !p.as_os_str().is_empty() && !p.is_dir())
    {
        76
    } else {
        io_err(e)
    }
}

// ---------------------------------------------------------------------------
// Programme : chargement, sauvegarde, liste et fichiers
// ---------------------------------------------------------------------------

/// Ajoute l'extension .BAS à un nom qui n'en a pas
fn add_ext(name: &str) -> String {
    let base = name.rsplit(['\\', '/', ':']).next().unwrap_or(name);
    if base.contains('.') { name.to_string() } else { format!("{}.BAS", name) }
}

/// Lecteur d'un programme enregistré en jetons par GW-BASIC
struct Binary<'a> { data: &'a [u8], pos: usize, pending: Option<u8> }

impl Binary<'_> {
    fn eof(&self) -> bool { self.pending.is_none() && self.pos > self.data.len() }
    fn byte(&mut self) -> u8 {
        if let Some(b) = self.pending.take() { return b; }
        let b = self.data.get(self.pos).copied().unwrap_or(0);
        self.pos += 1;
        b
    }
    fn word(&mut self) -> u16 {
        let lo = self.byte() as u16;
        lo + self.byte() as u16 * 256
    }
    /// Constante en format MBF convertie en texte
    fn num(&mut self, t: u8, n: usize) -> Vec<u8> {
        let b: Vec<u8> = (0..n).map(|_| self.byte()).collect();
        let x = mbf_to_num(&b, n - 1);
        let mut s = num_to_str(x, t).trim_start().to_string();
        if t == b'#' && !s.contains('D') && s.len() <= 8 {
            s.push('#');
        } else if t == b'!' && !s.contains('.') && !s.contains('E') && x.abs() <= 32767.0 {
            s.push('!');
        }
        s.into_bytes()
    }
}

impl Basic {
    fn load_binary(&mut self, data: &[u8]) -> Res {
        let mut f = Binary { data, pos: 1, pending: None };
        loop {
            if f.word() == 0 { break; }
            let num = f.word();
            let mut s = Vec::new();
            let (mut lit, mut in_q, mut in_data) = (false, false, false);
            loop {
                let b = f.byte();
                if b == 0 || f.eof() { break; }
                if lit || (in_q && b != b'"') {
                    s.push(b);
                } else if b == b'"' {
                    in_q = !in_q;
                    s.push(b);
                } else if in_data {
                    s.push(b);
                    if b == b':' { in_data = false; }
                } else {
                    match b {
                        0x0B => s.extend(format!("&O{}", num_base(f.word() as i64, 8)).bytes()),
                        0x0C => s.extend(format!("&H{}", num_base(f.word() as i64, 16)).bytes()),
                        0x0D | 0x0E => s.extend(f.word().to_string().bytes()),
                        0x0F => s.extend(f.byte().to_string().bytes()),
                        0x11..=0x1B => s.extend((b - 0x11).to_string().bytes()),
                        0x1C => s.extend((f.word() as i16).to_string().bytes()),
                        0x1D => s.extend(f.num(b'!', 4)),
                        0x1F => s.extend(f.num(b'#', 8)),
                        0x3A => {
                            let b2 = f.byte();
                            if b2 == 0xA1 {
                                tok_str(k::ELSE, &mut s);
                            } else {
                                if b2 != 0x8F { s.push(b':'); }
                                f.pending = Some(b2);
                            }
                        }
                        0x8F => {
                            let b2 = f.byte();
                            if b2 == 0xD9 {
                                s.push(b'\'');
                            } else {
                                tok_str(k::REM, &mut s);
                                f.pending = Some(b2);
                            }
                            lit = true;
                        }
                        0x84 => {
                            tok_str(k::DATA, &mut s);
                            in_data = true;
                        }
                        0xE6..=0xED => s.push(b">=<+-*/^"[(b - 0xE6) as usize]),
                        0xF4 => s.push(b'\\'),
                        0xD9 => s.push(b'\''),
                        0xFD..=0xFF => {
                            let base = match b { 0xFD => 205, 0xFE => 165, _ => 128 };
                            let t = (f.byte() as i32 - 0x81 + base) as usize;
                            if (128..=NK).contains(&t) { tok_str(t as u16, &mut s); }
                        }
                        _ => s.push(b),
                    }
                }
            }
            self.store_line(num, s)?;
            if f.eof() { break; }
        }
        Ok(())
    }

    fn load_program(&mut self, name: &str, merge: bool) -> Res {
        let mut name = add_ext(name);
        // Sur un système sensible à la casse, essayer aussi l'extension minuscule
        if !std::path::Path::new(&name).exists() && name.ends_with(".BAS") {
            let lower = format!("{}.bas", &name[..name.len() - 4]);
            if std::path::Path::new(&lower).exists() { name = lower; }
        }
        let data = fs::read(&name).map_err(|e| path_err(&e, &name))?;
        if !merge { self.lines.clear(); }
        match data.first() {
            Some(0xFF) => {
                if merge { return Err(54); }
                self.load_binary(&data)?;
            }
            Some(0xFE) => return Err(54),
            _ => {
                let data = data.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&data);
                let text = data.split(|&c| c == 26).next().unwrap_or(&[]);
                for line in text.split(|&c| c == b'\n' || c == b'\r') {
                    let s = ltrim(&line[..line.len().min(MAX_STR)]);
                    if s.is_empty() { continue; }
                    if !s[0].is_ascii_digit() { return Err(66); }
                    let p = s.iter().position(|c| !c.is_ascii_digit()).unwrap_or(s.len());
                    let n: u64 = lossy(&s[..p]).parse().unwrap_or(u64::MAX);
                    if n > 65529 { return syn(); }
                    let text = crunch(ltrim(&s[p..]));
                    self.store_line(n as u16, text)?;
                }
            }
        }
        self.file_name = name;
        Ok(())
    }

    fn do_save(&mut self) -> Res {
        let mut name = self.file_name.clone();
        if self.has_arg() { name = self.eval_string()?; }
        if self.accept(b',') { self.read_word(); }
        if name.is_empty() { return Err(64); }
        let name = add_ext(&name);
        let mut out = Vec::new();
        for l in &self.lines {
            out.extend_from_slice(format!("{} ", l.num).as_bytes());
            out.extend_from_slice(&detok(&l.text));
            out.extend_from_slice(EOL);
        }
        fs::write(&name, out).map_err(|e| path_err(&e, &name))?;
        self.file_name = name;
        Ok(())
    }

    fn parse_range(&mut self) -> Res<(u16, u16)> {
        let (mut a, mut b) = (0, 65535);
        if self.is_digit() {
            a = self.parse_line_num()?;
            b = a;
            if self.accept(b'-') {
                b = 65535;
                if self.is_digit() { b = self.parse_line_num()?; }
            }
        } else if self.accept(b'-') {
            b = self.parse_line_num()?;
        }
        Ok((a, b))
    }

    fn do_list(&mut self, dev: i32) -> Res {
        let (a, b) = self.parse_range()?;
        self.out_f = dev;
        for i in 0..self.lines.len() {
            let l = &self.lines[i];
            if l.num < a || l.num > b { continue; }
            let mut s = format!("{} ", l.num).into_bytes();
            s.extend(detok(&l.text));
            self.emit(&s)?;
            self.out_ln()?;
            if dev == 0 {
                self.tick();
                if self.break_flag {
                    self.break_flag = false;
                    break;
                }
            }
        }
        self.out_f = 0;
        self.stop_exec = true;
        Ok(())
    }

    fn do_delete(&mut self) -> Res {
        let (a, b) = self.parse_range()?;
        let before = self.lines.len();
        self.lines.retain(|l| l.num < a || l.num > b);
        if self.lines.len() == before { return Err(5); }
        self.clear_all();
        self.stop_exec = true;
        Ok(())
    }

    fn do_renum(&mut self) -> Res {
        let (mut new_start, mut old_start, mut step) = (10u16, 0u16, 10u16);
        if self.is_digit() { new_start = self.parse_line_num()?; }
        if self.accept(b',') {
            if self.is_digit() { old_start = self.parse_line_num()?; }
            if self.accept(b',') { step = self.parse_line_num()?; }
        }
        let i0 = match self.find_line(old_start) { Ok(i) | Err(i) => i };
        let count = self.lines.len();
        if step == 0
            || (i0 > 1 && i0 <= count && self.lines[i0 - 2].num >= new_start)
            || new_start as i64 + (count as i64 - i0 as i64) * step as i64 > 65529
        {
            return Err(5);
        }
        let renumbered = |j: usize| new_start as u64 + (j - i0) as u64 * step as u64;
        for i in 0..count {
            let mut s = self.lines[i].text.to_vec();
            let original = s.clone();
            let mut p = 0;
            while p < s.len() {
                let c = s[p];
                if c == b'"' {
                    p += 1;
                    while p < s.len() && s[p] != b'"' { p += 1; }
                    p += 1;
                    continue;
                }
                if c == b'\'' || c == 0x80 + k::REM as u8 || c == 0x80 + k::DATA as u8 { break; }
                let t = if c == 0xFF {
                    p += 2;
                    s.get(p - 1).copied().unwrap_or(0) as i32
                } else {
                    p += 1;
                    c as i32 - 0x80
                };
                if t <= 0 { continue; }
                if !matches!(t as u16, k::GOTO | k::GOSUB | k::THEN | k::ELSE | k::RESTORE
                             | k::RESUME | k::RUN) {
                    continue;
                }
                loop {
                    while s.get(p) == Some(&b' ') { p += 1; }
                    if !s.get(p).map_or(false, u8::is_ascii_digit) { break; }
                    let q = p;
                    let mut n: u32 = 0;
                    while p < s.len() && s[p].is_ascii_digit() {
                        if n < 100000 { n = n * 10 + (s[p] - b'0') as u32; }
                        p += 1;
                    }
                    // 0 (ON ERROR GOTO 0, RESUME 0) n'est pas un numéro de ligne
                    if n > 0 && n <= 65529 {
                        match self.find_line(n as u16) {
                            Ok(j) if j >= i0 => {
                                let u = renumbered(j).to_string();
                                s.splice(q..p, u.bytes());
                                p = q + u.len();
                            }
                            Ok(_) => {}
                            Err(_) => {
                                let at = self.lines[i].num;
                                self.screen_msg(&format!("Ligne {} indéfinie à la ligne {}", n, at));
                            }
                        }
                    }
                    while s.get(p) == Some(&b' ') { p += 1; }
                    if s.get(p) != Some(&b',') { break; }
                    p += 1;
                }
            }
            if s != original { self.lines[i].text = Rc::new(s); }
        }
        for j in i0..=count { self.lines[j - 1].num = renumbered(j) as u16; }
        self.clear_all();
        self.stop_exec = true;
        Ok(())
    }

    fn do_files(&mut self) -> Res {
        let mut pat = "*.*".to_string();
        if !self.end_of_stmt() { pat = self.eval_string()?; }
        let (dir, names) = find_files(&pat, true);
        if names.is_empty() { return Err(53); }
        let shown = fs::canonicalize(&dir).map_or_else(|_| dir.display().to_string(),
                                                        |p| p.display().to_string());
        self.out_f = 0;
        self.say(&shown);
        self.out_ln()?;
        for (name, is_dir) in names {
            let len = name.chars().count();
            let mut n = match name.find('.') {
                Some(i) if i >= 1 && i <= 8 && name.len() - i <= 4 =>
                    format!("{:<8}{}", &name[..i], &name[i..]),
                _ => name.clone(),
            };
            if len < 12 { n = format!("{:<12}", n); }
            if is_dir { n.push_str("<DIR>"); }
            let pad = 18usize.saturating_sub(n.chars().count()) + 1;
            n.push_str(&" ".repeat(pad));
            if self.out_col() + n.chars().count() as i64 > self.scr.w as i64 { self.out_ln()?; }
            self.say(&n);
        }
        if self.out_col() > 0 { self.out_ln()?; }
        self.say(&format!("{} octets libres", sys::disk_free()));
        self.out_ln()
    }

    fn do_kill(&mut self) -> Res {
        let pat = self.eval_string()?;
        // Un nom sans joker désigne exactement ce fichier
        if !pat.contains(['*', '?']) {
            return fs::remove_file(&pat).map_err(|e| path_err(&e, &pat));
        }
        let (dir, names) = find_files(&pat, false);
        if names.is_empty() { return Err(53); }
        for (name, _) in names {
            fs::remove_file(dir.join(name)).map_err(|e| io_err(&e))?;
        }
        Ok(())
    }

    fn do_name(&mut self) -> Res {
        let old = self.eval_string()?;
        self.expect_word("AS")?;
        let new = self.eval_string()?;
        if !std::path::Path::new(&old).exists() { return Err(53); }
        if std::path::Path::new(&new).exists() { return Err(58); }
        fs::rename(&old, &new).map_err(|e| path_err(&e, &new))
    }

    fn do_dir(&mut self, t: u16) -> Res {
        let d = self.eval_string()?;
        let r = match t {
            k::CHDIR => std::env::set_current_dir(&d),
            k::MKDIR => fs::create_dir(&d),
            _ => fs::remove_dir(&d),
        };
        r.map_err(|e| match e.kind() {
            io::ErrorKind::NotFound => 76,
            _ => 75,
        })
    }

    fn do_shell(&mut self) -> Res {
        let mut c = String::new();
        if !self.end_of_stmt() { c = self.eval_string()?; }
        self.scr.flush();
        self.scr.console.set_raw(false);
        let mut cmd;
        if cfg!(windows) {
            cmd = std::process::Command::new(std::env::var("COMSPEC").unwrap_or_else(|_| "cmd".into()));
            if !c.is_empty() { cmd.args(["/C", &c]); }
        } else {
            cmd = std::process::Command::new("/bin/sh");
            if !c.is_empty() { cmd.args(["-c", &c]); }
        }
        // Une entrée redirigée appartient au programme BASIC, pas à la commande
        if !self.scr.tty_in { cmd.stdin(std::process::Stdio::null()); }
        cmd.status().map_err(|_| 5u8)?;
        Ok(())
    }

    /// DATE$ = et TIME$ = : l'horloge de l'interpréteur est décalée,
    /// celle du système n'est pas modifiée.
    fn do_set_date_time(&mut self, t: u16) -> Res {
        self.expect(b'=')?;
        let s = self.eval_s()?;
        let mut n = [0i64; 3];
        let mut p = 0;
        for v in n.iter_mut() {
            while p < s.len() && s[p].is_ascii_digit() {
                *v = (*v * 10 + (s[p] - b'0') as i64).min(99999);
                p += 1;
            }
            if p < s.len() && matches!(s[p], b'-' | b'/' | b':') { p += 1; }
        }
        let now = self.now().0;
        let (day, sec) = (now.div_euclid(86400), now.rem_euclid(86400));
        let new = if t == k::DATE {
            if n[2] < 100 { n[2] += 1900; }
            if n[2] < 1980 { n[2] += 100; }
            if !(1..=12).contains(&n[0]) || !(1..=31).contains(&n[1]) { return Err(5); }
            days_from_civil(n[2], n[0], n[1]) * 86400 + sec
        } else {
            if n[0] > 23 || n[1] > 59 || n[2] > 59 { return Err(5); }
            day * 86400 + n[0] * 3600 + n[1] * 60 + n[2]
        };
        self.clock_shift += new - now;
        Ok(())
    }

    fn do_randomize(&mut self) -> Res {
        let x = if self.end_of_stmt() {
            loop {
                self.out_f = 0;
                self.say("Germe du générateur aléatoire (-32768 à 32767)? ");
                let Some(s) = self.edit_line(b"") else {
                    let _ = self.out_ln();
                    self.do_break(self.stmt_pos);
                    return Ok(());
                };
                if self.scr.full() { self.out_ln()?; }
                let mut p = 0;
                if let Some((x, _)) = self.scan_num(&s, &mut p, true)? {
                    if ltrim(&s[p..]).is_empty() && (-32768.0..=32767.0).contains(&x) { break x; }
                }
            }
        } else {
            self.eval_n()?
        };
        self.rnd_x = (self.rnd_x & 0xFF) | (((x.round() as i64 as u32) & 0xFFFF) << 8);
        self.do_rnd(1.0);
        Ok(())
    }

    // ----- COMMON et CHAIN ---------------------------------------------------

    fn do_common(&mut self) -> Res {
        loop {
            let mut name = self.need_name()?;
            if self.accept(b'(') {
                self.expect(b')')?;
                name.extend_from_slice(b"()");
            }
            self.common.push(name);
            if !self.accept(b',') { return Ok(()); }
        }
    }

    /// Ne conserve que les variables déclarées par COMMON
    fn keep_common(&mut self) {
        self.fields.clear();
        let common = std::mem::take(&mut self.common);
        for v in self.vars.iter_mut() {
            if v.as_ref().map_or(false, |v| !common.contains(&v.name)) {
                if let Some(v) = v.take() { self.var_map.remove(&v.name); }
            }
        }
        for a in self.arrays.iter_mut() {
            let keep = a.as_ref().map_or(true, |a| common.contains(&[&a.name[..], b"()"].concat()));
            if !keep {
                if let Some(a) = a.take() { self.arr_map.remove(&a.name); }
            }
        }
    }

    fn do_chain(&mut self) -> Res {
        let merge = self.accept_tok(k::MERGE);
        let name = self.eval_string()?;
        let mut line = None;
        let mut all = false;
        let mut delete = None;
        if self.accept(b',') {
            if self.is_digit() { line = Some(self.parse_line_num()?); }
            if self.accept(b',') {
                if self.peek_tok() != k::DELETE && self.next_ch() != b',' {
                    all = self.read_word() == b"ALL";
                }
                if self.accept(b',') || self.peek_tok() == k::DELETE {
                    self.expect_tok(k::DELETE)?;
                    delete = Some(self.parse_range()?);
                }
            }
        }
        if let Some((a, b)) = delete {
            self.lines.retain(|l| l.num < a || l.num > b);
            if line == Some(0) { line = None; }
        }
        if !(all || merge) { self.keep_common(); }
        self.common.clear();
        self.load_program(&name, merge)?;
        self.fns.clear();
        self.reset_run();
        if self.lines.is_empty() {
            self.stop_exec = true;
        } else if let Some(l) = line {
            self.jump_to(l)?;
        } else {
            self.goto_idx(1);
        }
        Ok(())
    }

    fn help_command(&mut self) -> Res {
        for kw in KW.iter().filter(|k| !k.is_empty()) {
            if self.out_col() + 10 > self.scr.w as i64 { self.out_ln()?; }
            self.say(&format!("{:<10}", kw));
        }
        self.out_ln()
    }

    // ----- Écran et clavier --------------------------------------------------

    fn show_function_key(&mut self) {
        if self.scr.graph || !self.scr.full() { return; }
        let mut s = String::from("\x1b7\x1b[25;1H\x1b[0m\x1b[2K");
        if self.scr.key_line {
            let n = self.scr.w / 8;
            for i in 0..n.min(10) {
                let t: Vec<u8> = self.key_list[i].iter().copied().filter(|&c| c != b'\r').take(6).collect();
                let t = to_utf8(&t);
                s.push_str(&format!("{}\x1b[7m{}\x1b[0m", (i + 1) % 10, t));
                if i + 1 < n { s.push_str(&" ".repeat(7usize.saturating_sub(t.chars().count()))); }
            }
        }
        s.push_str("\x1b8");
        self.scr.put(&s);
    }

    fn do_cls(&mut self) -> Res {
        if !self.end_of_stmt() { self.eval_i()?; }
        if self.scr.graph {
            if self.scr.view.is_some() {
                let (x1, y1, x2, y2) = self.scr.view_rect();
                self.scr.bar(0, 0, x2 - x1, y2 - y1, 0);
                self.scr.text.iter_mut().for_each(|t| *t = None);
                self.scr.gcol = 0;
                self.scr.grow = 0;
            } else {
                self.scr.clear_graph();
            }
        } else {
            self.scr.clear_text();
        }
        self.show_function_key();
        Ok(())
    }

    fn do_color(&mut self) -> Res {
        let (mut f, mut b) = (-1, -1);
        if self.has_arg() { f = self.eval_i()?; }
        if self.accept(b',') {
            if self.has_arg() { b = self.eval_i()?; }
            if self.accept(b',') { self.eval_i()?; }
        }
        if f > 31 || b > 15 { return Err(5); }
        // Ordre des couleurs du DOS vers l'ordre ANSI
        const ANSI: [i32; 8] = [0, 4, 2, 6, 1, 5, 3, 7];
        if self.scr.graph {
            if self.scr.mode == 1 {
                if f >= 0 { self.scr.back = (f & 15) as u8; }
            } else {
                if f >= 0 { self.scr.fore = self.g_color(f); }
                if b >= 0 { self.scr.back = b as u8; }
            }
            self.scr.dirty = true;
        } else {
            if f >= 0 {
                let c = f & 15;
                let base = if c > 7 { 90 } else { 30 };
                self.scr.ansi(&format!("{};{}m", if f > 15 { 5 } else { 25 }, base + ANSI[(c & 7) as usize]));
            }
            if b >= 0 { self.scr.ansi(&format!("{}m", 40 + ANSI[(b & 7) as usize])); }
        }
        Ok(())
    }

    fn do_locate(&mut self) -> Res {
        let graph = self.scr.graph;
        let mut r = if graph { self.scr.grow + 1 } else { self.scr.row } as i32;
        let mut c = if graph { self.scr.gcol } else { self.scr.col } as i32 + 1;
        if self.has_arg() { r = self.eval_i()?; }
        if self.accept(b',') {
            if self.has_arg() { c = self.eval_i()?; }
            while self.accept(b',') {
                if self.has_arg() { self.eval_i()?; }
            }
        }
        let w = self.scr.w as i32;
        if graph {
            if !(1..=24).contains(&r) || c < 1 || c > w { return Err(5); }
            self.scr.grow = r as usize - 1;
            self.scr.gcol = c as usize - 1;
        } else {
            let (top, bot) = (self.scr.vtop as i32, self.scr.vbot as i32);
            if r < top || r > bot || c < 1 || c > w { return Err(5); }
            self.scr.goto(r as usize, c as usize - 1);
        }
        Ok(())
    }

    fn do_key(&mut self) -> Res {
        if self.next_ch() == b'(' {
            let n = self.ev_parse(k::KEY, false)?;
            return self.ev_set(n);
        }
        if self.accept_tok(k::ON) {
            self.scr.key_line = true;
            self.show_function_key();
        } else if self.accept_tok(k::OFF) {
            self.scr.key_line = false;
            self.show_function_key();
        } else if self.accept_tok(k::LIST) {
            for n in 0..10 {
                let mut s = format!("F{} ", n + 1).into_bytes();
                s.extend(self.key_list[n].iter().filter(|&&c| c != b'\r'));
                self.emit(&s)?;
                self.out_ln()?;
            }
        } else {
            let n = self.eval_i()?;
            self.expect(b',')?;
            let s = self.eval_s()?;
            if !(1..=10).contains(&n) { return Err(5); }
            self.key_list[n as usize - 1] = copy(&s, 1, 15);
            self.show_function_key();
        }
        Ok(())
    }

    fn reset_text_window(&mut self) {
        self.scr.vtop = 1;
        self.scr.vbot = 24;
        self.scr.set_region();
        self.scr.clear_text();
        self.show_function_key();
    }

    fn do_width(&mut self) -> Res {
        let c = self.next_ch();
        if c == b'"' || c == b'#' {
            self.skip_stmt();
            return Ok(());
        }
        let n = self.eval_i()?;
        if self.accept(b',') { self.eval_i()?; }
        if n != 40 && n != 80 { return Err(5); }
        self.scr.w = n as usize;
        self.reset_text_window();
        Ok(())
    }

    // ----- Son ----------------------------------------------------------------

    /// Seul Windows produit la fréquence ; ailleurs, la durée est respectée
    fn tone(&mut self, f: u32, d: u64) {
        self.scr.flush();
        if d == 0 { return; }
        if f < 37 || !sys::beep(f, d as u32) { self.delay(d); }
    }

    fn do_sound(&mut self) -> Res {
        let f = self.eval_n()?;
        self.expect(b',')?;
        let d = self.eval_n()?;
        if (f < 37.0 && f != 0.0) || f > 32767.0 || !(0.0..=65535.0).contains(&d) { return Err(5); }
        self.tone(f as u32, (d * 1000.0 / 18.2) as u64);
        Ok(())
    }

    /// Nombre d'une chaîne PLAY ou DRAW, valeur directe ou « =variable; »
    fn macro_num(&mut self, s: &[u8], i: &mut usize, def: i32, signed: bool) -> Res<i32> {
        while s.get(*i) == Some(&b' ') { *i += 1; }
        let mut neg = false;
        if signed && matches!(s.get(*i), Some(b'+' | b'-')) {
            neg = s[*i] == b'-';
            *i += 1;
        }
        let v = if s.get(*i) == Some(&b'=') {
            *i += 1;
            match self.sub_ref(s, i) {
                Some(r) if r.t != b'$' => cint(self.load_n(r))?,
                _ => 0,
            }
        } else if s.get(*i).map_or(false, u8::is_ascii_digit) {
            let mut v = 0;
            while s.get(*i).map_or(false, u8::is_ascii_digit) {
                if v < 10000 { v = v * 10 + (s[*i] - b'0') as i32; }
                *i += 1;
            }
            v
        } else {
            def
        };
        Ok(if neg { -v } else { v })
    }

    /// Variable désignée dans une chaîne DRAW/PLAY par VARPTR$ ou par son nom
    fn sub_ref(&mut self, s: &[u8], i: &mut usize) -> Option<Ref> {
        let mut found = None;
        if *i + 2 < s.len() && matches!(s[*i], 2 | 3 | 4 | 8) {
            let t = match s[*i] { 2 => b'%', 3 => b'$', 4 => b'!', _ => b'#' };
            let key = u16::from_le_bytes([s[*i + 1], s[*i + 2]]);
            found = self.var_ptrs.iter().rev().find(|p| p.0 == key && p.1.t == t).map(|p| p.1);
            *i += 3;
        } else {
            let mut name = Vec::new();
            while s.get(*i).map_or(false, |&c| c.is_ascii_alphanumeric() || b".%!#$".contains(&c)) {
                name.push(s[*i].to_ascii_uppercase());
                *i += 1;
            }
            if name.first().map_or(false, u8::is_ascii_uppercase) {
                if !matches!(name.last(), Some(b'%' | b'!' | b'#' | b'$')) {
                    let t = self.def_type(name[0]);
                    name.push(t);
                }
                let t = name[name.len() - 1];
                found = self.var_map.get(&name).map(|&slot| Ref { arr: false, slot, idx: 0, t });
            }
        }
        if s.get(*i) == Some(&b';') { *i += 1; }
        found
    }

    fn play_str(&mut self, s: &[u8], depth: u32) -> Res {
        if depth > 8 { return Err(7); }
        const NOTE: [i32; 7] = [9, 11, 0, 2, 4, 5, 7];
        let mut i = 0;
        while i < s.len() && !self.break_flag {
            let c = s[i].to_ascii_uppercase();
            i += 1;
            let mut note = None;
            let mut len = self.plen;
            match c {
                b'A'..=b'G' => {
                    let mut n = self.oct * 12 + NOTE[(c - b'A') as usize];
                    if matches!(s.get(i), Some(b'#' | b'+' | b'-')) {
                        n += if s[i] == b'-' { -1 } else { 1 };
                        i += 1;
                    }
                    len = self.macro_num(s, &mut i, self.plen, false)?;
                    note = Some(n);
                }
                b'N' => note = Some(self.macro_num(s, &mut i, 0, false)? - 1),
                b'P' | b'R' => {
                    len = self.macro_num(s, &mut i, self.plen, false)?;
                    note = Some(-1);
                }
                b'O' => self.oct = self.macro_num(s, &mut i, 4, false)?.rem_euclid(7),
                b'>' => self.oct = (self.oct + 1).min(6),
                b'<' => self.oct = (self.oct - 1).max(0),
                b'L' => self.plen = self.macro_num(s, &mut i, 4, false)?,
                b'T' => self.tempo = self.macro_num(s, &mut i, 120, false)?,
                b'X' => {
                    if let Some(r) = self.sub_ref(s, &mut i).filter(|r| r.t == b'$') {
                        let sub = self.load_s(r);
                        self.play_str(&sub, depth + 1)?;
                    }
                }
                b'M' => {
                    if i < s.len() {
                        match s[i].to_ascii_uppercase() {
                            b'N' => self.style = 7,
                            b'L' => self.style = 8,
                            b'S' => self.style = 6,
                            _ => {}
                        }
                        i += 1;
                    }
                }
                _ => {}
            }
            if !(1..=64).contains(&self.plen) || !(32..=255).contains(&self.tempo) { return Err(5); }
            if let Some(n) = note {
                if !(1..=64).contains(&len) { len = self.plen; }
                let mut d = 240000.0 / (self.tempo * len) as f64;
                while s.get(i) == Some(&b'.') {
                    d *= 1.5;
                    i += 1;
                }
                if n < 0 {
                    self.delay(d as u64);
                } else {
                    let f = 440.0 * ((n - 57) as f64 * 2f64.ln() / 12.0).exp();
                    self.tone((f + 0.5) as u32, (d * self.style as f64 / 8.0) as u64);
                    self.delay((d * (8 - self.style) as f64 / 8.0) as u64);
                }
            }
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Graphiques
// ---------------------------------------------------------------------------

fn clip(x: f64) -> i32 { x.clamp(-32000.0, 32000.0).round() as i32 }

impl Basic {
    /// Couleur physique d'une couleur logique selon le mode d'écran
    fn g_color(&self, c: i32) -> u8 {
        match self.scr.mode {
            1 => [0, 3, 5, 15][(c & 3) as usize],
            2 => if c != 0 { 15 } else { 0 },
            _ => (c & 15) as u8,
        }
    }

    /// Couleur logique correspondant à une couleur physique
    fn log_color(&self, p: u8) -> u8 {
        (0..15).find(|&i| self.g_color(i) == p).unwrap_or(15) as u8
    }

    fn v_wid(&self) -> i32 { self.scr.view.map_or(self.scr.gw, |v| v.2 - v.0 + 1) }
    fn v_hgt(&self) -> i32 { self.scr.view.map_or(self.scr.gh, |v| v.3 - v.1 + 1) }

    // WINDOW : conversion entre coordonnées du monde et coordonnées logiques
    fn map_x(&self, x: f64) -> i32 {
        clip(match self.win {
            Some((x1, _, x2, _)) => (x - x1) * (self.v_wid() - 1) as f64 / (x2 - x1) + self.vox as f64,
            None => x,
        })
    }

    fn map_y(&self, y: f64) -> i32 {
        clip(match self.win {
            Some((_, y1, _, y2)) => {
                let d = if self.win_scr { y - y1 } else { y2 - y };
                d * (self.v_hgt() - 1) as f64 / (y2 - y1) + self.voy as f64
            }
            None => y,
        })
    }

    fn un_x(&self, l: i32) -> f64 {
        match self.win {
            Some((x1, _, x2, _)) => (l - self.vox) as f64 * (x2 - x1) / (self.v_wid() - 1) as f64 + x1,
            None => l as f64,
        }
    }

    fn un_y(&self, l: i32) -> f64 {
        match self.win {
            Some((_, y1, _, y2)) => {
                let d = (l - self.voy) as f64 * (y2 - y1) / (self.v_hgt() - 1) as f64;
                if self.win_scr { d + y1 } else { y2 - d }
            }
            None => l as f64,
        }
    }

    // Conversion des coordonnées logiques en coordonnées de la fenêtre VIEW
    fn sx(&self, x: i32) -> i32 { x - self.vox }
    fn sy(&self, y: i32) -> i32 { y - self.voy }

    fn need_graph(&self) -> Res {
        if self.scr.graph { Ok(()) } else { Err(5) }
    }

    fn pair(&mut self) -> Res<(f64, f64)> {
        self.expect(b'(')?;
        let a = self.eval_n()?;
        self.expect(b',')?;
        let b = self.eval_n()?;
        self.expect(b')')?;
        Ok((a, b))
    }

    fn parse_xy(&mut self) -> Res<(i32, i32)> {
        let rel = self.accept_tok(k::STEP);
        let (mut a, mut b) = self.pair()?;
        if rel {
            a += self.un_x(self.glx);
            b += self.un_y(self.gly);
        }
        Ok((self.map_x(a), self.map_y(b)))
    }

    fn opt_color(&mut self) -> Res<u8> {
        if !self.has_arg() { return Ok(self.scr.fore); }
        let c = self.eval_i()?;
        Ok(self.g_color(c))
    }

    fn do_screen(&mut self) -> Res {
        let mut m = 0;
        if self.next_ch() != b',' { m = self.eval_i()?; }
        while self.accept(b',') {
            if self.has_arg() { self.eval_i()?; }
        }
        match m {
            0 => {
                if self.scr.graph {
                    self.scr.graph = false;
                    self.scr.mode = 0;
                    self.scr.view = None;
                    self.scr.w = 80;
                    self.scr.ansi("0m");
                    self.reset_text_window();
                }
            }
            1 | 2 | 7 | 8 | 9 => {
                if !self.scr.graph {
                    self.scr.graph = true;
                    self.scr.ansi("0m");
                    self.scr.ansi("2J");
                }
                self.scr.view = None;
                self.win = None;
                self.vox = 0;
                self.voy = 0;
                self.scr.mode = m;
                self.scr.gw = if m == 1 || m == 7 { 320 } else { 640 };
                self.scr.gh = if m == 9 { 350 } else { 200 };
                self.scr.pix = vec![0; (self.scr.gw * self.scr.gh) as usize];
                self.scr.text = vec![None; 80 * 25];
                self.scr.palette = Screen::default_palette();
                self.scr.back = 0;
                self.scr.fore = if m == 1 { self.g_color(3) } else { 15 };
                self.scr.w = (self.scr.gw / 8) as usize;
                self.glx = self.scr.gw / 2;
                self.gly = self.scr.gh / 2;
                self.scr.clear_graph();
            }
            _ => return Err(5),
        }
        Ok(())
    }

    fn do_pset(&mut self, is_set: bool) -> Res {
        self.need_graph()?;
        let (x, y) = self.parse_xy()?;
        let mut c = if is_set { self.scr.fore } else { 0 };
        if self.accept(b',') {
            let n = self.eval_i()?;
            c = self.g_color(n);
        }
        self.scr.set_pixel(self.sx(x), self.sy(y), c);
        self.glx = x;
        self.gly = y;
        Ok(())
    }

    fn do_line(&mut self) -> Res {
        self.need_graph()?;
        let (mut x1, mut y1) = (self.glx, self.gly);
        // Le jeton « - » de départ est facultatif
        if self.next_ch() != b'-' { (x1, y1) = self.parse_xy()?; }
        self.expect(b'-')?;
        self.glx = x1;
        self.gly = y1;
        let (mut x2, mut y2) = self.parse_xy()?;
        let mut c = self.scr.fore;
        let mut b = Vec::new();
        if self.accept(b',') {
            c = self.opt_color()?;
            if self.accept(b',') { b = self.read_word(); }
        }
        let (px1, py1, px2, py2) = (self.sx(x1), self.sy(y1), self.sx(x2), self.sy(y2));
        match &b[..] {
            b"B" => self.scr.rectangle(px1, py1, px2, py2, c),
            b"BF" => {
                if x1 > x2 { std::mem::swap(&mut x1, &mut x2); }
                if y1 > y2 { std::mem::swap(&mut y1, &mut y2); }
                self.scr.bar(self.sx(x1), self.sy(y1), self.sx(x2), self.sy(y2), c);
            }
            _ => self.scr.line(px1, py1, px2, py2, c),
        }
        self.glx = x2;
        self.gly = y2;
        Ok(())
    }

    fn do_circle(&mut self) -> Res {
        self.need_graph()?;
        let (x, y) = self.parse_xy()?;
        self.expect(b',')?;
        let mut r = self.eval_n()?;
        let mut c = self.scr.fore;
        let (mut a1, mut a2) = (0.0, 2.0 * std::f64::consts::PI);
        let mut asp = 4.0 / 3.0 * self.scr.gh as f64 / self.scr.gw as f64;
        if self.accept(b',') {
            c = self.opt_color()?;
            if self.accept(b',') {
                if self.next_ch() != b',' { a1 = self.eval_n()?.abs(); }
                if self.accept(b',') {
                    if self.next_ch() != b',' { a2 = self.eval_n()?.abs(); }
                    if self.accept(b',') { asp = self.eval_n()?; }
                }
            }
        }
        if let Some((x1, _, x2, _)) = self.win { r = r * (self.v_wid() - 1) as f64 / (x2 - x1).abs(); }
        if asp <= 0.0 { asp = 1.0; }
        let r = r.clamp(-32000.0, 32000.0);
        let (rx, ry) = if asp > 1.0 { (r / asp, r) } else { (r, r * asp) };
        let deg = |a: f64| (a.min(1000.0).to_degrees() + 0.5) as i32;
        self.scr.ellipse(self.sx(x), self.sy(y), deg(a1), deg(a2), rx, ry, c);
        self.glx = x;
        self.gly = y;
        Ok(())
    }

    fn do_paint(&mut self) -> Res {
        self.need_graph()?;
        let (x, y) = self.parse_xy()?;
        let mut c = self.scr.fore;
        let mut border = None;
        if self.accept(b',') {
            c = self.opt_color()?;
            if self.accept(b',') {
                let n = self.eval_i()?;
                border = Some(self.g_color(n));
            }
        }
        let b = border.unwrap_or(c);
        let (x, y) = (self.sx(x), self.sy(y));
        let (x1, y1, x2, y2) = self.scr.view_rect();
        let (maxx, maxy) = (x2 - x1, y2 - y1);
        if x < 0 || y < 0 || x > maxx || y > maxy { return Ok(()); }
        let free = |s: &Screen, x: i32, y: i32| {
            let p = s.get_pixel(x, y);
            p != b && p != c
        };
        let mut seeds = vec![(x, y)];
        while let Some((x, y)) = seeds.pop() {
            if !free(&self.scr, x, y) { continue; }
            let (mut xl, mut xr) = (x, x);
            while xl > 0 && free(&self.scr, xl - 1, y) { xl -= 1; }
            while xr < maxx && free(&self.scr, xr + 1, y) { xr += 1; }
            for i in xl..=xr { self.scr.set_pixel(i, y, c); }
            for ny in [y - 1, y + 1] {
                if ny < 0 || ny > maxy { continue; }
                let mut run = false;
                for i in xl..=xr {
                    let f = free(&self.scr, i, ny);
                    if f && !run { seeds.push((i, ny)); }
                    run = f;
                }
            }
        }
        Ok(())
    }

    fn draw_str(&mut self, s: &[u8], depth: u32) -> Res {
        if depth > 8 { return Err(7); }
        let mut i = 0;
        let (mut no_draw, mut no_move) = (false, false);
        while i < s.len() {
            let c = s[i].to_ascii_uppercase();
            i += 1;
            let dir = match c {
                b'U' => Some((0, -1)),
                b'D' => Some((0, 1)),
                b'L' => Some((-1, 0)),
                b'R' => Some((1, 0)),
                b'E' => Some((1, -1)),
                b'F' => Some((1, 1)),
                b'G' => Some((-1, 1)),
                b'H' => Some((-1, -1)),
                _ => None,
            };
            match c {
                b'B' => no_draw = true,
                b'N' => no_move = true,
                b'C' => {
                    let n = self.macro_num(s, &mut i, 15, true)?;
                    self.scr.fore = self.g_color(n);
                }
                b'S' => self.draw_scale = self.macro_num(s, &mut i, 4, true)?.clamp(0, 255),
                b'A' => {
                    self.macro_num(s, &mut i, 0, true)?;
                }
                b'X' => {
                    if let Some(r) = self.sub_ref(s, &mut i).filter(|r| r.t == b'$') {
                        let sub = self.load_s(r);
                        self.draw_str(&sub, depth + 1)?;
                    }
                }
                _ => {}
            }
            if dir.is_none() && c != b'M' { continue; }
            let scale = self.draw_scale;
            let far = |v: i64| v.clamp(-32000, 32000) as i32;
            let (x, y) = if let Some((dx, dy)) = dir {
                let n = self.macro_num(s, &mut i, 1, true)? as i64 * scale as i64 / 4;
                (far(self.glx as i64 + dx * n), far(self.gly as i64 + dy * n))
            } else {
                while s.get(i) == Some(&b' ') { i += 1; }
                if matches!(s.get(i), Some(b'+' | b'-')) {
                    let a = self.macro_num(s, &mut i, 0, true)? as i64 * scale as i64 / 4;
                    if s.get(i) == Some(&b',') { i += 1; }
                    let b = self.macro_num(s, &mut i, 0, true)? as i64 * scale as i64 / 4;
                    (far(self.glx as i64 + a), far(self.gly as i64 + b))
                } else {
                    let a = self.macro_num(s, &mut i, self.glx, true)?;
                    if s.get(i) == Some(&b',') { i += 1; }
                    let b = self.macro_num(s, &mut i, self.gly, true)?;
                    (far(a as i64), far(b as i64))
                }
            };
            if !no_draw {
                let (a, b, fore) = (self.sx(self.glx), self.sy(self.gly), self.scr.fore);
                self.scr.line(a, b, self.sx(x), self.sy(y), fore);
            }
            if !no_move {
                self.glx = x;
                self.gly = y;
            }
            no_draw = false;
            no_move = false;
        }
        Ok(())
    }

    /// GET (x1,y1)-(x2,y2),tableau et PUT (x,y),tableau[,action] graphiques,
    /// au format du GW-BASIC : largeur en bits, hauteur, puis les pixels.
    fn do_graph_get_put(&mut self, is_put: bool) -> Res {
        self.need_graph()?;
        let (mut x1, mut y1) = self.parse_xy()?;
        let (mut x2, mut y2) = (0, 0);
        if !is_put {
            self.expect(b'-')?;
            (x2, y2) = self.parse_xy()?;
        }
        self.expect(b',')?;
        let (slot, o) = self.arr_ref()?;
        let mut act = k::XOR;
        if is_put && self.accept(b',') {
            act = self.peek_tok();
            if !matches!(act, k::PSET | k::PRESET | k::AND | k::OR | k::XOR) { return syn(); }
            self.skip_tok();
        }
        let bpp: i32 = match self.scr.mode { 1 => 2, 2 => 1, _ => 4 };
        // Le tableau est retiré temporairement pour accéder à l'écran
        let Some(mut a) = self.arrays.get_mut(slot).and_then(Option::take) else { return Err(5) };
        let result = (|| -> Res {
            let ArrData::Num(data) = &mut a.data else { return Err(13) };
            let size = data.len() as i64;
            let (w, h) = if is_put {
                let w = get_num(data, o, b'%') as i32 / bpp;
                let h = get_num(data, o + 2, b'%') as i32;
                x2 = x1.saturating_add(w - 1);
                y2 = y1.saturating_add(h - 1);
                (w, h)
            } else {
                if x1 > x2 { std::mem::swap(&mut x1, &mut x2); }
                if y1 > y2 { std::mem::swap(&mut y1, &mut y2); }
                (x2 - x1 + 1, y2 - y1 + 1)
            };
            let rb = (w as i64 * bpp as i64 + 7) / 8;
            if w < 1 || h < 1 || 4 + rb * h as i64 > size - o as i64 || x1 < 0 || y1 < 0
                || x2 >= self.scr.gw || y2 >= self.scr.gh
            {
                return Err(5);
            }
            let rb = rb as usize;
            if !is_put {
                put_num(data, o, b'%', (w * bpp) as f64);
                put_num(data, o + 2, b'%', h as f64);
                data[o + 4..o + 4 + rb * h as usize].iter_mut().for_each(|b| *b = 0);
            }
            let mask = (1i32 << bpp) - 1;
            for y in 0..h {
                for x in 0..w {
                    let q = o + 4 + y as usize * rb + (x * bpp / 8) as usize;
                    let e = 8 - bpp - (x * bpp) % 8;
                    let (px, py) = (self.sx(x1 + x), self.sy(y1 + y));
                    let mut c = self.log_color(self.scr.get_pixel(px, py)) as i32;
                    if is_put {
                        let v = (data[q] as i32 >> e) & mask;
                        c = match act {
                            k::PSET => v,
                            k::PRESET => !v & mask,
                            k::AND => c & v,
                            k::OR => c | v,
                            _ => c ^ v,
                        };
                        let c = self.g_color(c);
                        self.scr.set_pixel(px, py, c);
                    } else {
                        data[q] |= ((c & mask) << e) as u8;
                    }
                }
            }
            Ok(())
        })();
        self.arrays[slot] = Some(a);
        result
    }

    /// VIEW [[SCREEN](x1,y1)-(x2,y2)[,[couleur][,bordure]]] et VIEW PRINT
    fn do_view(&mut self) -> Res {
        if self.accept_tok(k::PRINT) {
            let (mut t, mut b) = (1, 24);
            if !self.end_of_stmt() {
                t = self.eval_i()?;
                self.expect_tok(k::TO)?;
                b = self.eval_i()?;
            }
            if t < 1 || b > 24 || t > b { return Err(5); }
            self.scr.vtop = t as usize;
            self.scr.vbot = b as usize;
            if !self.scr.graph { self.scr.set_region(); }
            return Ok(());
        }
        self.need_graph()?;
        self.scr.view = None;
        self.vox = 0;
        self.voy = 0;
        if self.end_of_stmt() { return Ok(()); }
        let screen = self.accept_tok(k::SCREEN);
        self.expect(b'(')?;
        let mut x1 = self.eval_i()?;
        self.expect(b',')?;
        let mut y1 = self.eval_i()?;
        self.expect(b')')?;
        self.expect(b'-')?;
        self.expect(b'(')?;
        let mut x2 = self.eval_i()?;
        self.expect(b',')?;
        let mut y2 = self.eval_i()?;
        self.expect(b')')?;
        let (mut f, mut b) = (-1, -1);
        if self.accept(b',') {
            if self.has_arg() { f = self.eval_i()?; }
            if self.accept(b',') { b = self.eval_i()?; }
        }
        if x1 > x2 { std::mem::swap(&mut x1, &mut x2); }
        if y1 > y2 { std::mem::swap(&mut y1, &mut y2); }
        if x1 < 0 || y1 < 0 || x2 >= self.scr.gw || y2 >= self.scr.gh { return Err(5); }
        if b >= 0 {
            let c = self.g_color(b);
            self.scr.rectangle(x1 - 1, y1 - 1, x2 + 1, y2 + 1, c);
        }
        self.scr.view = Some((x1, y1, x2, y2));
        if f >= 0 {
            let c = self.g_color(f);
            self.scr.bar(0, 0, x2 - x1, y2 - y1, c);
        }
        if screen {
            self.vox = x1;
            self.voy = y1;
        }
        self.glx = self.vox + (x2 - x1) / 2;
        self.gly = self.voy + (y2 - y1) / 2;
        Ok(())
    }

    /// WINDOW [[SCREEN](x1,y1)-(x2,y2)]
    fn do_window(&mut self) -> Res {
        self.need_graph()?;
        self.win = None;
        if self.end_of_stmt() { return Ok(()); }
        self.win_scr = self.accept_tok(k::SCREEN);
        let (mut x1, mut y1) = self.pair()?;
        self.expect(b'-')?;
        let (mut x2, mut y2) = self.pair()?;
        if x1 == x2 || y1 == y2 { return Err(5); }
        if x1 > x2 { std::mem::swap(&mut x1, &mut x2); }
        if y1 > y2 { std::mem::swap(&mut y1, &mut y2); }
        self.win = Some((x1, y1, x2, y2));
        Ok(())
    }

    fn set_pal(&mut self, a: i32, c: i32) {
        if self.scr.graph {
            let a = self.g_color(a);
            self.scr.palette[a as usize] = c as u8;
            self.scr.dirty = true;
        }
    }

    fn do_palette(&mut self) -> Res {
        if self.end_of_stmt() {
            self.scr.palette = Screen::default_palette();
            self.scr.dirty = true;
            return Ok(());
        }
        if self.accept_tok(k::USING) {
            let (slot, o) = self.arr_ref()?;
            let colors: Vec<i32> = match self.arrays.get(slot).and_then(Option::as_ref) {
                Some(Array { name, data: ArrData::Num(d), .. }) if name.ends_with(b"%") => {
                    if o + 32 > d.len() { return Err(5); }
                    (0..16).map(|i| get_num(d, o + i * 2, b'%') as i32).collect()
                }
                _ => return Err(13),
            };
            for (i, c) in colors.into_iter().enumerate() {
                if (0..=63).contains(&c) { self.set_pal(i as i32, c); }
            }
            return Ok(());
        }
        let a = self.eval_i()?;
        self.expect(b',')?;
        let c = self.eval_i()?;
        if !(0..=15).contains(&a) || !(-1..=63).contains(&c) { return Err(5); }
        if c >= 0 { self.set_pal(a, c); }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Exécution
// ---------------------------------------------------------------------------

impl Basic {
    fn exec_statement(&mut self) -> Res {
        let c = self.next_ch();
        if c == 0 || c == b':' { return Ok(()); }
        if c == b'\'' {
            self.skip_to_eol();
            return Ok(());
        }
        if c.is_ascii_uppercase() { return self.do_let(); }
        let t = self.tok_at(self.pos);
        if t == 0 { return syn(); }
        self.skip_tok();
        match t {
            k::END => {
                self.close_all();
                self.in_handler = false;
                if self.lp > 0 {
                    self.cont_ok = true;
                    self.cont_ptr = self.lp;
                    self.cont_pos = self.pos;
                    self.cont_jump = false;
                }
                self.stop_exec = true;
            }
            k::FOR => self.do_for()?,
            k::NEXT => self.do_next()?,
            k::DATA => self.skip_data(),
            k::INPUT => self.do_input(false)?,
            k::DIM => self.do_dim()?,
            k::READ => self.do_read()?,
            k::LET => self.do_let()?,
            k::GOTO => {
                let n = self.parse_line_num()?;
                self.jump_to(n)?;
            }
            k::RUN => {
                let mut line = None;
                if self.next_ch() == b'"' {
                    let name = self.eval_string()?;
                    if self.accept(b',') { self.read_word(); }
                    self.load_program(&name, false)?;
                } else if self.is_digit() {
                    line = Some(self.parse_line_num()?);
                }
                self.clear_all();
                if self.lines.is_empty() {
                    self.stop_exec = true;
                } else if let Some(n) = line {
                    self.jump_to(n)?;
                } else {
                    self.goto_idx(1);
                }
            }
            k::IF => self.do_if()?,
            k::RESTORE => self.do_restore()?,
            k::GOSUB => {
                let n = self.parse_line_num()?;
                self.push_gosub(n)?;
            }
            k::RETURN => self.do_return()?,
            k::REM | k::ELSE => self.skip_to_eol(),
            k::STOP => {
                self.do_break(self.pos);
                self.cont_jump = false;
            }
            k::PRINT => self.do_print(0)?,
            k::LIST => self.do_list(0)?,
            k::NEW => {
                self.lines.clear();
                self.clear_all();
                self.stop_exec = true;
            }
            k::ON => self.do_on()?,
            k::MOTOR | k::LOCK | k::UNLOCK | k::LCOPY | k::PCOPY => self.skip_stmt(),
            k::DEF => self.do_def()?,
            k::POKE | k::OUT => {
                let x = self.eval_n()?;
                self.expect(b',')?;
                let v = self.eval_b()?;
                if t == k::POKE { self.mem[word(x) as usize] = v as u8; }
            }
            k::CONT => {
                if !self.cont_ok { return Err(17); }
                self.load_line(self.cont_ptr);
                self.pos = self.cont_pos;
                self.jumped = self.cont_jump;
                self.cont_ok = false;
            }
            k::LPRINT => self.do_print(-1)?,
            k::LLIST => self.do_list(-1)?,
            k::WIDTH => self.do_width()?,
            k::TRON => self.tron = true,
            k::TROFF => self.tron = false,
            k::SWAP => self.do_swap()?,
            k::ERASE => self.do_erase()?,
            k::EDIT => {
                let n = self.parse_line_num()?;
                let i = self.find_line(n).map_err(|_| 8u8)?;
                self.prepare_edit(i);
                self.stop_exec = true;
            }
            k::ERROR => {
                let i = self.eval_i()?;
                return Err(if (1..=255).contains(&i) { i as u8 } else { 5 });
            }
            k::RESUME => {
                if !self.in_handler { return Err(20); }
                self.in_handler = false;
                if self.accept_tok(k::NEXT) {
                    self.load_line(self.res_ptr);
                    self.pos = self.res_pos;
                    self.skip_stmt();
                } else {
                    let mut n = 0;
                    if self.is_digit() { n = self.parse_line_num()?; }
                    if n != 0 {
                        self.jump_to(n)?;
                    } else {
                        self.load_line(self.res_ptr);
                        self.pos = self.res_pos;
                        self.jumped = true;
                    }
                }
            }
            k::DELETE => self.do_delete()?,
            k::AUTO => {
                self.auto_line = 10;
                self.auto_step = 10;
                if self.is_digit() { self.auto_line = self.parse_line_num()? as u32; }
                if self.accept(b',') && self.is_digit() {
                    self.auto_step = self.parse_line_num()? as u32;
                }
                self.is_auto = true;
                self.stop_exec = true;
            }
            k::RENUM => self.do_renum()?,
            k::DEFSTR..=k::DEFDBL => self.do_def_type(t)?,
            k::LINE => {
                if self.accept_tok(k::INPUT) { self.do_input(true)?; } else { self.do_line()?; }
            }
            k::WHILE => self.do_while()?,
            k::WEND => self.do_wend()?,
            k::WRITE => self.do_write()?,
            k::OPTION => self.do_option()?,
            k::RANDOMIZE => self.do_randomize()?,
            k::OPEN => self.do_open()?,
            k::CLOSE => self.do_close()?,
            k::LOAD => {
                let name = self.eval_string()?;
                let run = self.accept(b',') && self.read_word() == b"R";
                if !run { self.close_all(); }
                self.load_program(&name, false)?;
                self.clear_vars();
                self.reset_run();
                self.on_err_line = 0;
                self.cont_ok = false;
                if run && !self.lines.is_empty() { self.goto_idx(1); } else { self.stop_exec = true; }
            }
            k::MERGE => {
                let name = self.eval_string()?;
                self.load_program(&name, true)?;
                self.stop_exec = true;
            }
            k::SAVE => self.do_save()?,
            k::COLOR => self.do_color()?,
            k::CLS => self.do_cls()?,
            k::SOUND => self.do_sound()?,
            k::BEEP => {
                self.scr.put("\x07");
                self.tone(800, 250);
            }
            k::PSET | k::PRESET => self.do_pset(t == k::PSET)?,
            k::SCREEN => self.do_screen()?,
            k::KEY => self.do_key()?,
            k::LOCATE => self.do_locate()?,
            k::HELP => self.help_command()?,
            k::SLEEP => {
                let x = if self.end_of_stmt() { 1.0 } else { self.eval_n()? };
                if x > 0.0 { self.delay((x.min(1e7) * 1000.0) as u64); }
            }
            k::MID => self.do_mid_stmt()?,
            k::FILES | k::CAT => self.do_files()?,
            k::SYSTEM => {
                self.terminated = true;
                self.stop_exec = true;
            }
            k::NAME => self.do_name()?,
            k::KILL => self.do_kill()?,
            k::RESET => self.close_all(),
            k::CHAIN => self.do_chain()?,
            k::COMMON => self.do_common()?,
            k::CLEAR | k::CLR => {
                self.skip_stmt();
                self.clear_all();
            }
            k::FIELD => self.do_field()?,
            k::GET | k::PUT => {
                if self.next_ch() == b'(' || self.peek_tok() == k::STEP {
                    self.do_graph_get_put(t == k::PUT)?;
                } else {
                    self.do_file_get_put(t == k::PUT)?;
                }
            }
            k::LSET | k::RSET => self.do_lr_set(t == k::RSET)?,
            k::BLOAD | k::BSAVE => self.do_bsave_load(t == k::BLOAD)?,
            k::CALL | k::CALLS => self.do_call()?,
            k::PALETTE => self.do_palette()?,
            k::WAIT => self.do_wait()?,
            k::VIEW => self.do_view()?,
            k::WINDOW => self.do_window()?,
            k::TIMER | k::COM | k::PEN | k::STRIG => {
                if t == k::STRIG && self.next_ch() != b'(' {
                    if !(self.accept_tok(k::ON) || self.accept_tok(k::OFF)) { return syn(); }
                } else {
                    let n = self.ev_parse(t, false)?;
                    self.ev_set(n)?;
                }
            }
            k::ENVIRON => {
                let s = self.eval_s()?;
                let i = s.iter().position(|&c| c == b'=').ok_or(5u8)?;
                if i == 0 || self.env.len() >= 64 { return Err(5); }
                let name = upper(&s[..i]);
                let value = s[i + 1..].to_vec();
                match self.env.iter_mut().find(|e| e.0 == name) {
                    Some(e) => e.1 = value,
                    None => self.env.push((name, value)),
                }
            }
            k::IOCTL => {
                self.accept(b'#');
                self.file_arg(b' ')?;
                self.expect(b',')?;
                self.eval_s()?;
                return Err(5);
            }
            k::DATE | k::TIME => self.do_set_date_time(t)?,
            k::PAINT => self.do_paint()?,
            k::CIRCLE => self.do_circle()?,
            k::DRAW => {
                self.need_graph()?;
                let s = self.eval_s()?;
                self.draw_str(&s, 0)?;
            }
            k::PLAY => {
                if matches!(self.peek_tok(), k::ON | k::OFF | k::STOP) {
                    self.ev_set(25)?;
                } else {
                    let s = self.eval_s()?;
                    self.play_str(&s, 0)?;
                }
            }
            k::CHDIR | k::MKDIR | k::RMDIR => self.do_dir(t)?,
            k::SHELL => self.do_shell()?,
            k::TO | k::THEN | k::TAB | k::STEP | k::USR | k::FN | k::SPC | k::NOT | k::ERL
            | k::ERR | k::STRING | k::USING | k::INSTR | k::VARPTR | k::CSRLIN | k::POINT
            | k::OFF | k::INKEY | k::AND..=k::MOD | 128 | 129 | 131..=158 | 160 | 162..=164
            | k::ERDEV | k::PMAP | k::LTRIM..=k::TRIM | 205..=215 => return syn(),
            _ => return Err(73),
        }
        Ok(())
    }

    /// Place une ligne du programme dans l'éditeur
    fn prepare_edit(&mut self, i: usize) {
        if let Some(l) = i.checked_sub(1).and_then(|i| self.lines.get(i)) {
            let mut s = format!("{} ", l.num).into_bytes();
            s.extend(detok(&l.text));
            self.edit_buf = s;
            self.is_edit = true;
        }
    }

    /// Traitement d'une erreur : interception par ON ERROR ou affichage.
    /// Retourne vrai si l'exécution doit continuer.
    fn handle_error(&mut self, mut e: u8) -> bool {
        let l = self.force_line.take().or_else(|| self.line_num(self.stmt_ptr)).unwrap_or(65535);
        self.err_num = e;
        self.err_lin = l;
        self.ev_depth = 0;
        if self.on_err_line != 0 && !self.in_handler {
            self.in_handler = true;
            self.res_ptr = self.stmt_ptr;
            self.res_pos = self.stmt_pos;
            match self.jump_to(self.on_err_line) {
                Ok(()) => return true,
                Err(n) => e = n,
            }
        }
        self.in_handler = false;
        if l != 65535 {
            self.screen_msg(&format!("{} à la ligne {}", err_text(e), l));
        } else {
            self.screen_msg(err_text(e));
        }
        if e == 2 && l != 65535 {
            if let Ok(i) = self.find_line(l) { self.prepare_edit(i); }
        }
        self.cont_ok = false;
        false
    }

    /// Boucle d'exécution
    fn execute(&mut self) {
        self.stop_exec = false;
        loop {
            self.ticks = self.ticks.wrapping_add(1);
            if self.ticks & 15 == 0 {
                self.tick();
                if self.lp > 0 { self.fire_event(); }
            }
            if self.break_flag {
                self.break_flag = false;
                if !self.terminated { self.do_break(self.pos); }
                return;
            }
            self.stmt_ptr = self.lp;
            self.stmt_pos = self.pos;
            self.ev_depth = 0;
            self.out_f = 0;
            self.jumped = false;
            if let Err(e) = self.exec_statement() {
                if self.handle_error(e) { continue; }
                return;
            }
            if self.stop_exec || self.terminated { return; }
            if !self.jumped {
                let c = self.next_ch();
                if c == b':' {
                    self.pos += 1;
                } else if c == b'\'' || self.tok_at(self.pos) == k::ELSE {
                    self.skip_to_eol();
                } else if c != 0 {
                    if self.handle_error(2) { continue; }
                    return;
                }
            }
            if self.next_ch() == 0 {
                if self.lp == 0 { return; }
                if self.lp >= self.lines.len() {
                    if self.in_handler { self.handle_error(19); }
                    self.close_all();
                    return;
                }
                self.goto_idx(self.lp + 1);
            }
        }
    }

    /// Traitement d'une ligne tapée au clavier
    fn process_line(&mut self, line: &[u8]) {
        let s = ltrim(line);
        if s.is_empty() {
            self.show_ok = false;
            return;
        }
        if !s[0].is_ascii_digit() {
            self.direct = Rc::new(crunch(s));
            self.load_line(0);
            self.pos = 0;
            self.execute();
            self.out_f = 0;
            if self.scr.graph_text() && self.scr.gcol > 0 { self.scr.gr_new_line(); }
            return;
        }
        self.show_ok = false;
        let p = s.iter().position(|c| !c.is_ascii_digit()).unwrap_or(s.len());
        let n: u64 = lossy(&s[..p]).parse().unwrap_or(u64::MAX);
        if n > 65529 {
            self.screen_msg(err_text(2));
            self.show_ok = true;
            return;
        }
        let mut rest = &s[p..];
        if self.is_auto {
            rest = rest.strip_prefix(b"*").unwrap_or(rest);
            self.auto_line = n as u32 + self.auto_step;
        }
        let rest = ltrim(rest);
        if rest.is_empty() {
            if self.is_auto { return; }
            if self.find_line(n as u16).is_err() {
                self.screen_msg(err_text(8));
                self.show_ok = true;
                return;
            }
        }
        if let Err(e) = self.store_line(n as u16, crunch(rest)) {
            self.screen_msg(err_text(e));
        }
        self.clear_all();
    }

    fn run(&mut self, file: &str) {
        // Comme sous DOS : 24 lignes de travail et les touches de fonction sur la 25e
        if self.scr.full() {
            if self.scr.console.size().map_or(false, |(rows, _)| rows < 25) {
                self.scr.key_line = false;
            }
            self.scr.ansi("2J");
            self.scr.set_region();
            self.show_function_key();
        }
        self.scr.write(format!("GW-BASIC Clone {}", VERSION).as_bytes());
        self.scr.new_line();
        self.scr.write("Licence libre et open source MIT 2021, 2022, 2024, 2026".as_bytes());
        self.scr.new_line();
        if !file.is_empty() {
            self.file_name = file.to_string();
            self.process_line(format!("RUN \"{}\"", file).as_bytes());
        }
        while !self.terminated {
            if self.show_ok {
                self.scr.render();
                self.out_f = 0;
                if self.out_col() > 0 { let _ = self.out_ln(); }
                self.say("Ok");
                let _ = self.out_ln();
            }
            self.show_ok = true;
            let mut prefill = Vec::new();
            if self.is_edit {
                prefill = std::mem::take(&mut self.edit_buf);
                self.is_edit = false;
                if !self.scr.full() {
                    // Sans éditeur de ligne : la ligne est affichée, puis retapée
                    let _ = self.emit(&prefill);
                    let _ = self.out_ln();
                    prefill.clear();
                }
            } else if self.is_auto {
                let n = self.auto_line;
                let mark = if n <= 65529 && self.find_line(n as u16).is_ok() { '*' } else { ' ' };
                prefill = format!("{}{}", n, mark).into_bytes();
                if !self.scr.full() { let _ = self.emit(&prefill); }
            }
            match self.edit_line(&prefill) {
                None => {
                    if self.terminated { break; }
                    let _ = self.out_ln();
                    self.is_auto = false;
                    self.show_ok = false;
                }
                Some(line) => {
                    if self.scr.full() { let _ = self.out_ln(); }
                    // Sans terminal, une ligne vide termine la numérotation automatique
                    if self.is_auto && !self.scr.full() && line == prefill {
                        self.is_auto = false;
                        continue;
                    }
                    self.break_flag = false;
                    self.process_line(&line);
                }
            }
        }
        self.close_all();
        self.scr.render();
        if self.scr.full() {
            self.scr.ansi("0m");
            self.scr.ansi("r");
            self.scr.ansi("25;1H");
            self.scr.ansi("2K");
            if self.scr.graph { self.scr.put("\n"); }
        }
        self.scr.flush();
    }
}

/// Le terminal est rétabli même en cas d'arrêt anormal
impl Drop for Screen {
    fn drop(&mut self) { self.console.set_raw(false); }
}

fn main() {
    let args: Vec<String> = std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()).collect();
    match args.first().map(String::as_str) {
        Some("/?" | "--help" | "-h") => {
            println!("GWBASIC : Cette commande permet de lancer l'interpréteur de GWBASIC.");
            println!();
            println!("Syntaxe : GWBASIC [fichier]");
            println!();
            println!(" fichier   Ce paramètre permet d'indiquer le nom du fichier BASIC.");
        }
        Some("--version") => {
            println!("GWBASIC {} - Clone Rust de corail, MS-DOS-0, GWBASIC-0", VERSION);
            println!("Licence MIT");
            println!();
            println!("Écrit par Sylvain Maltais");
        }
        _ => Basic::new().run(args.last().map_or("", String::as_str)),
    }
}
