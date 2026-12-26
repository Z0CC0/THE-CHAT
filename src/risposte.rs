//! CIO' CHE I VERBI RISPONDONO, una volta letti gli argomenti: il motore chiama queste funzioni, il terminale
//! stampa. (Dalla referenza in Rust di THE COMMAND, divisa fra motore e terminale come in python-engine.)
use crate::comandi::{self as C, fmt, jv, listing, CommandError, Context, Outcome};
use crate::json::{self, Object, Value};

pub const PROGRAM: &str = "thechat";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const USAGE: &str =
    "thechat commands | describe <command> | [exec] <command> name=value … | run <file|-> | inspect <path> | status | events";
pub const LIMIT: usize = 20;

/// Wrong use of the terminal: what is wrong, then the usage line.
pub fn e8(what: &str, line: Option<usize>) -> CommandError {
    let prefix = line.map_or(String::new(), |n| format!("line {n}: "));
    CommandError { message: format!("{prefix}{PROGRAM}: {what}; usage: {USAGE}"), param: None, line }
}

/// `--fields a,b`: divisi alle virgole, senza spazi, vuoti e doppioni.
fn asked(text: &str) -> Vec<String> {
    let mut asked: Vec<String> = Vec::new();
    for x in text.split(',').map(|x| x.trim_matches(' ')) {
        if !x.is_empty() && !asked.iter().any(|a| a == x) { asked.push(x.to_string()) }
    }
    asked
}

/// The fields asked for with --fields, or E4 on the first one that is not among the valid ones.
pub fn asked_among<T: AsRef<str>>(text: &str, place: &str, valid: &[T]) -> Result<Vec<String>, CommandError> {
    let asked = asked(text);
    for x in &asked {
        if !valid.iter().any(|v| v.as_ref() == x) {
            let message = format!("{place}: --fields: given {}, accepted: {}", jv(&Value::from(x)), listing(valid));
            return Err(CommandError::on("--fields", message));
        }
    }
    Ok(asked)
}

/// --fields: the key that identifies the item plus the fields asked for, in the order of `valid`.
fn only_fields<T: AsRef<str>>(text: &str, place: &str, valid: &[T], key: &str, rows: &[Value]) -> Result<(Vec<String>, Vec<Value>), CommandError> {
    let asked = asked_among(text, place, valid)?;
    let mut fields = vec![key.to_string()];
    fields.extend(valid.iter().map(|v| v.as_ref().to_string()).filter(|v| v != key && asked.contains(v)));
    let rows = rows.iter().map(|row| project(row, &fields, false)).collect();
    Ok((fields, rows))
}

/// The object with only those keys, in that order; a missing one is left out, or `null`.
pub fn project(row: &Value, fields: &[String], missing_as_null: bool) -> Value {
    let mut o = Object::new();
    for k in fields {
        match row.as_object().and_then(|row| row.get(k)) {
            Some(v) => o.set(k, v.clone()),
            None if missing_as_null => o.set(k, Value::Null),
            None => {}
        }
    }
    o.into()
}

/// The first (or the last) `--limit` items; the line about the cut, or `None`.
pub fn cut(limit: usize, mut values: Vec<Value>, last: bool) -> (Vec<Value>, Option<String>) {
    let total = values.len();
    if limit == 0 || total <= limit {
        return (values, None);
    }
    if last {
        values.drain(..total - limit);
    } else {
        values.truncate(limit);
    }
    (values, Some(format!("({total} items, {limit} shown; --limit to change)")))
}

pub fn answer(id: &str, result: &Outcome) -> Value {
    Object::new()
        .with("id", id)
        .with("ok", true)
        .with("ids", result.ids.clone())
        .with("data", result.data.clone())
        .with("text", &result.text)
        .into()
}

/// Un comando, come lo esegue `exec`. Non scrive: `commit` lo chiama il motore.
pub fn uno(ctx: &mut Context, id: &str, params: &Object, typed: &[String], fields: Option<&str>, limit: usize) -> Result<(Outcome, Option<String>), CommandError> {
    let declared = C::find(id).filter(|c| c.read).and_then(|c| c.fields);
    if let (Some(c), Some(_), None) = (C::find(id), fields, declared) { return Err(e8(&format!("--fields does not apply to {}", c.id), None)) }
    let mut result = C::execute(ctx, id, params, typed)?;
    let Some(declared) = declared else { return Ok((result, None)) };
    let mut names: Vec<String> = declared.iter().map(|f| f.to_string()).collect();
    let mut rows = result.data.as_list().unwrap_or(&[]).to_vec();
    if let Some(f) = fields { (names, rows) = only_fields(f, id, declared, declared[0], &rows)? }
    let (rows, note) = cut(limit, rows, false);
    result.text = C::text_list(&names, &rows);
    result.data = Value::List(rows);
    Ok((result, note))
}

/// Le righe di uno script, dall'alto: i risultati, e se un passo non era una lettura.
pub fn script(ctx: &mut Context, text: &str) -> Result<(Vec<(String, Outcome)>, bool), CommandError> {
    let (mut results, mut writes) = (Vec::new(), false);
    for (n, line) in text.split('\n').enumerate() {
        let n = n + 1;
        let s = line.trim_matches([' ', '\t', '\r']);
        if s.is_empty() || s.starts_with('#') || s.starts_with("//") {
            continue;
        }
        let step = match json::parse(s) {
            Ok(Value::Object(step)) => step,
            Ok(_) => return Err(e8("not a JSON object", Some(n))),
            Err(_) => return Err(e8("not JSON", Some(n))),
        };
        if let Some(k) = step.keys().find(|k| *k != "id" && *k != "params") {
            return Err(e8(&format!("unknown key \"{k}\" (accepted: id, params)"), Some(n)));
        }
        let Some(id) = step.get("id").and_then(Value::as_str) else {
            return Err(e8("missing \"id\", the name of the command", Some(n)));
        };
        let nothing = Object::new();
        let params = match step.get("params") {
            None => &nothing,
            Some(Value::Object(params)) => params,
            Some(_) => return Err(e8("\"params\" is not an object", Some(n))),
        };
        let mut result = C::execute(ctx, id, params, &[])
            .map_err(|e| CommandError { message: format!("line {n}: {}", e.message), param: e.param, line: Some(n) })?;
        if let Some(f) = C::find(id).filter(|c| c.read).and_then(|c| c.fields) { result.text = C::text_list(f, result.data.as_list().unwrap_or(&[])) }
        writes = writes || C::find(id).is_some_and(|c| !c.read);
        results.push((id.to_string(), result));
    }
    Ok((results, writes))
}

// ---- inspect ------------------------------------------------------------------------------

fn e9(path: &str, piece: &str, value: &Value) -> CommandError {
    let there = match value {
        Value::Object(o) if !o.is_empty() => listing(&o.keys().collect::<Vec<_>>()),
        Value::List(items) if !items.is_empty() => format!("positions 0 to {}", items.len() - 1),
        _ => "nothing".to_string(),
    };
    CommandError::new(format!("inspect: {path}: no \"{piece}\" here; there is: {there}"))
}

/// The id and the title of every item, if the list is one of items with ids.
fn items_with_ids(items: &[Value]) -> Option<Vec<(&str, Option<&str>)>> {
    fn pair(x: &Value) -> Option<(&str, Option<&str>)> {
        let o = x.as_object()?;
        Some((o.get("id")?.as_str()?, o.get("nome").and_then(Value::as_str)))
    }
    items.iter().map(pair).collect()
}

/// One step of a path: the value found, or `None`. An ambiguous reference is an error.
fn step<'a>(path: &str, value: &'a Value, piece: &str) -> Result<Option<&'a Value>, CommandError> {
    let items = match value {
        Value::Object(o) => return Ok(o.get(piece)),
        Value::List(items) => items,
        _ => return Ok(None),
    };
    if C::all_digits(piece) {
        return Ok(piece.parse::<usize>().ok().and_then(|i| items.get(i)));
    }
    match items_with_ids(items) {
        Some(pairs) if !pairs.is_empty() => {
            if piece == "$last" {
                return Ok(None);
            }
            let found = C::find_by_reference(&pairs, piece);
            if found.len() > 1 {
                let those: Vec<String> = found.iter().map(|&i| C::tag(pairs[i].0, pairs[i].1.unwrap_or(""))).collect();
                let message = format!(
                    "inspect: {path}: given {}, matches {}: {}; use the id",
                    jv(&Value::from(piece)),
                    found.len(),
                    listing(&those)
                );
                return Err(CommandError::new(message));
            }
            Ok(found.first().map(|&i| &items[i]))
        }
        _ => Ok(items.iter().find(|x| x.as_str().is_some_and(|s| s.to_lowercase() == piece.to_lowercase()))),
    }
}

/// A dotted path; a piece that finds nothing is tried joined to the following pieces.
fn resolve<'a>(root: &'a Value, path: &str) -> Result<&'a Value, CommandError> {
    if path.is_empty() {
        return Ok(root);
    }
    let pieces: Vec<&str> = path.split('.').collect();
    let mut value = root;
    let mut i = 0;
    'pieces: while i < pieces.len() {
        for j in i + 1..=pieces.len() {
            if let Some(found) = step(path, value, &pieces[i..j].join("."))? {
                value = found;
                i = j;
                continue 'pieces;
            }
        }
        return Err(e9(path, pieces[i], value));
    }
    Ok(value)
}

/// Tutto lo stato come lo mostra `inspect`: le chat che chi chiede puo' vedere, e le impostazioni.
fn radice(ctx: &Context) -> Value {
    let chat: Vec<Object> = ctx.chat().into_iter().map(|c| C::forma_chat(ctx, c)).collect();
    Object::new().with("chat", chat).with("settings", ctx.impostazioni.oggetto()).into()
}

pub fn inspect(ctx: &Context, path: &str, fields: Option<&str>, limit: usize) -> Result<(Value, Option<String>), CommandError> {
    let root = radice(ctx);
    let mut value = resolve(&root, path)?.clone();
    if let Some(f) = fields {
        let rows = match &value {
            Value::List(rows) if rows.iter().all(|x| x.as_object().is_some()) => rows,
            _ => return Err(e8("--fields does not apply to inspect", None)),
        };
        if !rows.is_empty() {
            // the valid fields are the keys of the objects of the list, each where it is first met
            let mut valid: Vec<&str> = Vec::new();
            for k in rows.iter().filter_map(Value::as_object).flat_map(Object::keys) {
                if !valid.contains(&k) {
                    valid.push(k);
                }
            }
            let key = if valid.contains(&"id") { "id" } else { valid.first().copied().unwrap_or("") };
            value = Value::List(only_fields(f, "inspect", &valid, key, rows)?.1);
        }
    }
    if let Value::List(items) = value {
        let (items, note) = cut(limit, items, false);
        return Ok((Value::List(items), note));
    }
    Ok((value, None))
}

pub fn stato(ctx: &Context, saltati: &[String], motore: &str, ultimo: i64) -> Object {
    Object::new().with("program", PROGRAM).with("version", VERSION).with("areas", Object::new().with("chat", ctx.chat().len()))
        .with("settings", ctx.impostazioni.oggetto()).with("skipped", saltati.to_vec()).with("engine", motore).with("last_event", ultimo)
}

/// Le righe di `status`, da quell'oggetto.
pub fn stato_a_righe(s: &Object) -> Vec<String> {
    let v = |k: &str| s.get(k).map(fmt).unwrap_or_default();
    let coppie = |k: &str, fra: &str| s.get(k).and_then(Value::as_object).map(|o| o.iter().map(|(k, v)| format!("{k}{fra}{}", fmt(v))).collect::<Vec<_>>()).unwrap_or_default();
    let mut r = vec![format!("{} {}", v("program"), v("version"))];
    r.extend(coppie("areas", ": "));
    r.push(format!("settings: {}", coppie("settings", "=").join(" ")));
    let saltati: Vec<&str> = s.get("skipped").and_then(Value::as_list).unwrap_or(&[]).iter().filter_map(Value::as_str).collect();
    if !saltati.is_empty() { r.push(format!("skipped, written by a newer version: {}", listing(&saltati))) }
    r.push(format!("engine: {}", v("engine")));
    r.push(format!("last event: {}", v("last_event")));
    r
}
