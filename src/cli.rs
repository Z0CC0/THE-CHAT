//! THE CHAT dal terminale: un cliente sottile del motore. Sette verbi, le regole di THE COMMAND (versione 8).
//! Controlla da solo cio' che non chiede lo stato (verbi, opzioni, file) e manda il resto al motore.
use std::io::Read;

use crate::canale::{self, Muto};
use crate::comandi::{self as C, fmt, jv, listing, Command, CommandError};
use crate::dati;
use crate::json::{self, Object, Value};
use crate::lingua::{self, tr};
use crate::risposte::{asked_among, cut, e8, project, stato_a_righe, LIMIT};

const VERBS: [&str; 7] = ["commands", "describe", "exec", "run", "inspect", "status", "events"];
const WITHOUT_VALUE: [&str; 3] = ["--json", "--dry-run", "--full"];
const WITH_VALUE: [&str; 6] = ["--data", "--fields", "--limit", "--after", "--params", "--params-file"];
const EVENT_FIELDS: [&str; 5] = ["n", "when", "command", "ids", "text"];
const EVENT_LINE: [&str; 4] = ["n", "when", "command", "text"];

/// What one launch prints. `main.rs` writes it as bytes when the launch is over: UTF-8
/// whatever the console, lines ending with a line feed, no BOM (rule 86).
#[derive(Default)]
pub struct Io {
    pub out: Vec<u8>,
    pub err: Vec<u8>,
    /// The script of `run -`, when it does not come from the real stdin (the tests).
    pub stdin: Option<Vec<u8>>,
}

impl Io {
    fn out(&mut self, text: &str) {
        self.out.extend_from_slice(text.as_bytes());
        self.out.push(b'\n');
    }

    fn err(&mut self, text: &str) {
        self.err.extend_from_slice(text.as_bytes());
        self.err.push(b'\n');
    }
}

fn unknown_command(name: &str) -> CommandError {
    CommandError::new(format!("{name}: unknown command; see \"commands\""))
}

fn all_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit())
}

struct Request {
    /// (option, value), in the order the options were first written; no value is "".
    options: Vec<(String, String)>,
    verb: String,
    command: Option<&'static Command>,
    arguments: Vec<String>,
}

impl Request {
    fn option(&self, name: &str) -> Option<&str> {
        self.options.iter().find(|(o, _)| o == name).map(|(_, v)| v.as_str())
    }

    fn has(&self, name: &str) -> bool {
        self.option(name).is_some()
    }

    /// The command of `exec` and `describe`.
    fn cmd(&self) -> &'static Command {
        self.command.expect("exec and describe have a command")
    }

    /// The verb, or the command of an `exec`: what the messages name.
    fn place(&self) -> &str {
        if self.verb == "exec" {
            self.cmd().id
        } else {
            &self.verb
        }
    }

    fn json(&self) -> bool {
        self.has("--json")
    }

    /// How many items of a list are shown; 0 is all of them.
    fn limit(&self) -> usize {
        if self.verb == "inspect" && self.has("--full") {
            return 0;
        }
        self.option("--limit").map_or(LIMIT, |v| v.parse().unwrap_or(usize::MAX))   // already checked
    }
}

fn read_arguments(argv: &[String]) -> Result<Request, CommandError> {
    let mut r = Request { options: Vec::new(), verb: String::new(), command: None, arguments: Vec::new() };
    let mut positional: Vec<String> = Vec::new();
    // (1) the options
    let mut i = 0;
    while i < argv.len() {
        let a = argv[i].as_str();
        if !a.starts_with("--") {
            positional.push(a.to_string());
            i += 1;
            continue;
        }
        let name = a.split('=').next().unwrap_or(a);
        if a.contains('=') && (WITHOUT_VALUE.contains(&name) || WITH_VALUE.contains(&name)) {
            return Err(e8(&format!("{a}: write {name} and the value separated by a space"), None));
        }
        let value = if WITHOUT_VALUE.contains(&a) {
            String::new()
        } else if WITH_VALUE.contains(&a) {
            i += 1;
            match argv.get(i) {
                Some(v) if !v.starts_with("--") => v.clone(),
                _ => return Err(e8(&format!("{a} has no value"), None)),
            }
        } else {
            return Err(e8(&format!("unknown option {a}"), None));
        };
        match r.options.iter_mut().find(|(o, _)| o == a) {
            Some(repeated) => repeated.1 = value,   // the last wins
            None => r.options.push((a.to_string(), value)),
        }
        i += 1;
    }
    // (2) verb or command, and how many arguments
    let Some(first) = positional.first() else {
        return Err(e8("missing verb or command", None));
    };
    let mut rest = positional[1..].to_vec();
    if first.contains('.') {
        r.verb = "exec".to_string();
        rest.insert(0, first.clone());
    } else if !VERBS.contains(&first.as_str()) {
        return Err(e8(&format!("unknown verb \"{first}\""), None));
    } else {
        r.verb = first.clone();
    }
    match r.verb.as_str() {
        "exec" => {
            let Some(name) = rest.first() else {
                return Err(e8("exec needs a command", None));
            };
            r.command = Some(C::find(name).ok_or_else(|| unknown_command(name))?);
            r.arguments = rest[1..].to_vec();
            for a in &r.arguments {
                let name = a.split('=').next().unwrap_or("");
                if !a.contains('=') || name.split('.').any(str::is_empty) {
                    return Err(e8(&format!("\"{a}\" is not name=value"), None));
                }
            }
        }
        "describe" => {
            if rest.len() != 1 {
                return Err(e8("describe takes one command", None));
            }
            r.command = Some(C::find(&rest[0]).ok_or_else(|| unknown_command(&rest[0]))?);
        }
        "run" => {
            if rest.len() != 1 {
                return Err(e8("run takes one file (or - for stdin)", None));
            }
            r.arguments = rest;
        }
        "inspect" => {
            if rest.len() > 1 {
                return Err(e8("inspect takes one path at most", None));
            }
            r.arguments = rest;
        }
        verb => {
            if !rest.is_empty() {
                return Err(e8(&format!("{verb} takes no arguments"), None));
            }
        }
    }
    // (3) options in the wrong place
    let verb = r.verb.as_str();
    let read = verb == "exec" && r.cmd().read;
    let read_list = read && r.cmd().fields.is_some();
    for (o, _) in &r.options {
        let valid = match o.as_str() {
            "--fields" => read_list || verb == "inspect" || verb == "events",
            "--limit" => read || verb == "inspect" || verb == "events",
            "--after" => verb == "events",
            "--full" => verb == "inspect",
            "--dry-run" => verb == "exec" || verb == "run",
            "--params" | "--params-file" => verb == "exec",
            _ => true,   // --json and --data apply to all
        };
        if !valid {
            return Err(e8(&format!("{o} does not apply to {}", r.place()), None));
        }
    }
    // il motore ha la sua cartella: una copia di prova e' un secondo motore, su un'altra porta
    if r.has("--data") && ["exec", "run", "inspect", "status"].contains(&verb) {
        return Err(e8(&format!("--data does not apply to {}", r.place()), None));
    }
    // the numbers of --limit and --after: only digits, and they fit 64 bits
    for o in ["--limit", "--after"] {
        if let Some(v) = r.option(o).filter(|v| !all_digits(v) || v.parse::<i64>().is_err()) {
            let message = format!("{}: {o}: given {}, accepted: an integer from 0 up", r.place(), jv(&Value::from(v)));
            return Err(CommandError::on(o, message));
        }
    }
    Ok(r)
}

/// --params-file, then --params, then the name=value: the last wins. Returns the parameters in
/// the order they were first written, and the names typed as `name=value`: those are text, to
/// convert.
fn terminal_params(r: &Request) -> Result<(Object, Vec<String>), CommandError> {
    let mut params = Object::new();
    if let Some(f) = r.option("--params-file") {
        let text = dati::leggi_testo(std::path::Path::new(f)).ok_or_else(|| e8(&format!("--params-file: cannot read the file {f}"), None))?;
        params = json_object(&text, "--params-file")?;
    }
    if let Some(text) = r.option("--params") {
        for (k, v) in json_object(text, "--params")?.iter() {
            params.set(k, v.clone());
        }
    }
    let mut typed: Vec<String> = Vec::new();
    for a in &r.arguments {
        let (name, value) = a.split_once('=').unwrap_or((a, ""));
        let pieces: Vec<&str> = name.split('.').collect();
        typed.retain(|t| t != pieces[0]);
        if pieces.len() == 1 {
            params.set(name, value);
            typed.push(name.to_string());
            continue;
        }
        // a.b=x makes `a` an object, replacing a value of `a` that is not one
        let mut node = &mut params;
        for p in &pieces[..pieces.len() - 1] {
            if !matches!(node.get(p), Some(Value::Object(_))) {
                node.set(*p, Object::new());
            }
            node = match node.get_mut(p) {
                Some(Value::Object(inner)) => inner,
                _ => unreachable!("just set"),
            };
        }
        node.set(pieces[pieces.len() - 1], value);
    }
    Ok((params, typed))
}

fn json_object(text: &str, option: &str) -> Result<Object, CommandError> {
    match json::parse(text) {
        Ok(Value::Object(o)) => Ok(o),
        Ok(_) => Err(e8(&format!("{option}: not a JSON object"), None)),
        Err(_) => Err(e8(&format!("{option}: not JSON"), None)),
    }
}

// ---- the verbs ----

/// The example of `describe`: an exec ready to copy.
fn example(cmd: &Command) -> String {
    let mut parts = vec![crate::risposte::PROGRAM.to_string(), "exec".to_string(), cmd.id.to_string()];
    let mut in_json = Object::new();
    for (k, v) in cmd.example().iter() {
        match v {
            Value::Object(_) | Value::List(_) => in_json.set(k, v.clone()),
            Value::Str(s) if s.contains(' ') || s.is_empty() => parts.push(format!("{k}=\"{s}\"")),
            Value::Str(s) => parts.push(format!("{k}={s}")),
            other => parts.push(format!("{k}={}", jv(other))),
        }
    }
    if !in_json.is_empty() {
        parts.push(format!("--params '{}'", jv(&in_json.into())));
    }
    parts.join(" ")
}

fn verb_commands(r: &Request, io: &mut Io) {
    if r.json() {
        let all: Vec<Value> = C::REGISTRY.iter().map(|c| c.describe().into()).collect();
        io.out(&jv(&Value::List(all)));
        return;
    }
    for c in &C::REGISTRY {
        io.out(&format!("{}{}  {}", if c.irreversible { "!" } else { "" }, c.id, tr(c.summary)));
    }
    let names: Vec<&str> = C::NOT_COMMANDS.iter().map(|(name, _)| tr(name)).collect();
    io.out(&format!("Not commands (a person is needed): {}", names.join(", ")));
}

fn verb_describe(r: &Request, io: &mut Io) {
    let c = r.cmd();
    if r.json() {
        io.out(&jv(&c.describe().into()));
        return;
    }
    let mut lines = vec![format!("{}: {}", c.id, tr(c.summary))];
    if c.irreversible {
        lines.push("cannot be undone".to_string());
    }
    for p in c.params {
        let kind = p.values.map_or(p.kind.to_string(), |values| values.join(", "));
        let help = p.help.map_or(String::new(), |help| format!("  {}", tr(help)));
        lines.push(format!("  {}{}  {kind}{help}", p.name, if p.required { "*" } else { "" }));
    }
    if let Some(notes) = c.notes {
        lines.extend(tr(notes).split('\n').map(str::to_string));
    }
    lines.push(format!("example: {}", example(c)));
    for line in lines {
        io.out(line.trim_end());
    }
}

/// Without --json the text (the cut as the last line); with --json the value (the cut on stderr).
fn print(r: &Request, io: &mut Io, text: &str, value: &Value, cut: Option<String>) {
    if r.json() {
        io.out(&jv(value));
        if let Some(cut) = cut {
            io.err(&cut);
        }
    } else {
        if !text.is_empty() {
            io.out(text);
        }
        if let Some(cut) = cut {
            io.out(&cut);
        }
    }
}

/// Una domanda al motore: spento e' E8; i file saltati si dicono prima di tutto; un rifiuto torna com'e'.
fn motore(io: &mut Io, metodo: &str, via: &str, corpo: Option<Object>) -> Result<Object, CommandError> {
    let a = match canale::chiedi(metodo, via, corpo) {
        Ok(a) => a,
        Err(Muto::Porta(v)) => return Err(CommandError::new(format!("THECHAT_PORT: given {}, accepted: a port from 1 to 65535", jv(&v.into())))),
        Err(Muto::Spento) => return Err(e8("the engine is off: start it with thechat-engine", None)),
        Err(Muto::Altro) => return Err(e8("on the port of the engine there is another program: choose another one with THECHAT_PORT", None)),
        Err(Muto::Estraneo(sua)) => {
            // lo dice uno sconosciuto: solo una riga, senza sequenze che il terminale eseguirebbe
            let (sua, mia): (String, _) = (sua.chars().filter(|c| !c.is_control()).collect(), dati::cartella(None).display().to_string());
            return Err(if sua.is_empty() || sua == mia { e8("the engine that is on does not recognize this terminal: it is of another user or of another version; turn it off, or choose another port with THECHAT_PORT", None) }
                else { e8(&format!("the engine works on {sua}, not on {mia}: set THECHAT_DATA, or choose another port with THECHAT_PORT"), None) })
        }
    };
    let saltati: Vec<&str> = a.get("skipped").and_then(Value::as_list).unwrap_or(&[]).iter().filter_map(Value::as_str).collect();
    if !saltati.is_empty() { io.err(&format!("skipped, written by a newer version: {}", listing(&saltati))) }
    if let Some(g) = a.get("fault").and_then(Value::as_str) { io.err(g) }
    if matches!(a.get("ok"), Some(Value::Bool(false))) {
        return Err(CommandError {
            message: a.get("error").and_then(Value::as_str).unwrap_or("").into(),
            line: a.get("line").and_then(Value::as_integer).map(|n| n as usize),
            param: a.get("param").and_then(Value::as_str).map(str::to_string),
        });
    }
    Ok(a)
}

fn qui() -> String { std::env::current_dir().unwrap_or_default().display().to_string() }
fn taglio(a: &Object) -> Option<String> { a.get("cut").and_then(Value::as_str).map(str::to_string) }
fn risultati(a: &Object) -> Vec<Value> { a.get("results").and_then(Value::as_list).unwrap_or(&[]).to_vec() }
fn testo_di<'a>(v: &'a Value, k: &str) -> &'a str { v.as_object().and_then(|o| o.get(k)).and_then(Value::as_str).unwrap_or("") }

fn verb_exec(r: &Request, io: &mut Io) -> Result<(), CommandError> {
    let (params, typed) = terminal_params(r)?;
    let corpo = Object::new().with("id", r.cmd().id).with("params", params).with("typed", typed).with("dry_run", r.has("--dry-run"))
        .with("fields", r.option("--fields")).with("limit", r.limit().min(i64::MAX as usize)).with("cwd", qui());
    let a = motore(io, "POST", "/commands", Some(corpo))?;
    let uno = risultati(&a).into_iter().next().unwrap_or(Value::Null);
    print(r, io, testo_di(&uno, "text"), &uno, taglio(&a));
    Ok(())
}

fn verb_run(r: &Request, io: &mut Io) -> Result<(), CommandError> {
    let f = r.arguments[0].as_str();
    let raw = match (f, io.stdin.take()) {
        ("-", Some(given)) => Ok(given),
        ("-", None) => { let mut raw = Vec::new(); std::io::stdin().lock().read_to_end(&mut raw).map(|_| raw) }
        _ => std::fs::read(std::path::Path::new(f).components().collect::<std::path::PathBuf>()),
    };
    let raw = raw.map_err(|_| e8(&format!("cannot open the file {f}"), None))?;
    let text = dati::in_testo(raw).ok_or_else(|| e8(&format!("the file {f} is not UTF-8"), None))?;
    let a = motore(io, "POST", "/commands", Some(Object::new().with("script", text).with("dry_run", r.has("--dry-run")).with("cwd", qui())))?;
    let tutti = risultati(&a);
    if r.json() {
        io.out(&jv(&Value::List(tutti)));
    } else {
        for x in &tutti { io.out(&format!("ok {}: {}", testo_di(x, "id"), testo_di(x, "text").split('\n').next().unwrap_or(""))) }
    }
    Ok(())
}

fn verb_inspect(r: &Request, io: &mut Io) -> Result<(), CommandError> {
    let corpo = Object::new().with("path", r.arguments.first().map_or("", String::as_str)).with("fields", r.option("--fields")).with("limit", r.limit().min(i64::MAX as usize));
    let a = motore(io, "POST", "/inspect", Some(corpo))?;
    let v = a.get("value").cloned().unwrap_or(Value::Null);
    print(r, io, &json::indented(&v), &v, taglio(&a));
    Ok(())
}

fn verb_status(r: &Request, io: &mut Io) -> Result<(), CommandError> {
    let a = motore(io, "GET", "/status", None)?;
    if r.json() { io.out(&jv(&a.into())) } else { for x in stato_a_righe(&a) { io.out(&x) } }
    Ok(())
}

fn verb_events(r: &Request, io: &mut Io) -> Result<(), CommandError> {
    // the log only: the state is not loaded, so there is no warning about skipped files
    let events = dati::eventi(&dati::cartella(r.option("--data")));
    let (mut events, cut_note) = match r.option("--after") {
        Some(after) => {
            let after: i64 = after.parse().unwrap_or(i64::MAX);   // already checked
            let news = events.into_iter().filter(|e| dati::numero(e) > after);
            cut(r.limit(), news.map(Value::Object).collect(), false)
        }
        None => cut(r.limit(), events.into_iter().map(Value::Object).collect(), true),
    };
    let mut fields: Vec<String> = EVENT_LINE.iter().map(|f| f.to_string()).collect();
    if r.has("--fields") {
        // n, then the fields asked for, in the order asked
        fields = vec!["n".to_string()];
        fields.extend(asked_among(r.option("--fields").unwrap_or(""), "events", &EVENT_FIELDS)?.into_iter().filter(|x| x != "n"));
        events = events.iter().map(|e| project(e, &fields, true)).collect();
    }
    let line = |e: &Value| {
        let cell = |k: &String| fmt(e.as_object().and_then(|o| o.get(k)).unwrap_or(&Value::Null));
        fields.iter().map(cell).collect::<Vec<_>>().join("  ")
    };
    let text = events.iter().map(line).collect::<Vec<_>>().join("\n");
    print(r, io, &text, &Value::List(events), cut_note);
    Ok(())
}

// ---- main ---------------------------------------------------------------------------------

fn run(argv: &[String], io: &mut Io) -> Result<(), CommandError> {
    let r = read_arguments(argv)?;
    match r.verb.as_str() {
        "commands" => verb_commands(&r, io),
        "describe" => verb_describe(&r, io),
        "exec" => verb_exec(&r, io)?,
        "run" => verb_run(&r, io)?,
        "inspect" => verb_inspect(&r, io)?,
        "status" => verb_status(&r, io)?,
        _ => verb_events(&r, io)?,
    }
    Ok(())
}

/// One launch: the arguments after the name of the program. Returns the exit code.
pub fn main(argv: &[String], io: &mut Io) -> i32 {
    lingua::scegli(dati::leggi_impostazioni(&dati::cartella(None)).0.lingua);
    let wants_json = argv.iter().any(|a| a == "--json");
    let Err(e) = run(argv, io) else {
        return 0;
    };
    if wants_json {
        let error = Object::new().with("ok", false).with("error", &e.message).with("line", e.line).with("param", e.param);
        io.err(&jv(&error.into()));
    } else {
        io.err(&e.message);
    }
    1
}
