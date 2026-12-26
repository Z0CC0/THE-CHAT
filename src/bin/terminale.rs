// THE CHAT dal terminale: vedi src/cli.rs.
use std::io::Write;

fn main() {
    let argomenti: Vec<String> = std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()).collect();
    let mut io = the_chat::cli::Io::default();
    let codice = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| the_chat::cli::main(&argomenti, &mut io))).unwrap_or(1);
    let _ = std::io::stdout().write_all(&io.out).and_then(|()| std::io::stdout().flush());
    let _ = std::io::stderr().write_all(&io.err);
    std::process::exit(codice);
}
