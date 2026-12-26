// THE CHAT, il motore: vedi src/motore.rs.
fn main() {
    let argomenti: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(the_chat::motore::main(&argomenti));
}
