//! CIO' CHE SI DICONO THE CHAT (`src/discord_win.rs`) e l'incasso. Gli stessi numeri da tutte e due le parti.

/// Il messaggio di finestra, registrato con questo nome: in `wparam` una delle voci qui sotto, in `lparam` il suo valore.
pub const MESSAGGIO: &str = "THE CHAT Discord";
/// `dwData` del `WM_COPYDATA` che dice dove stare: `Posto`.
pub const POSTO: usize = 0x5443_4450;
/// Chi ha aperto Discord: «processo finestra». Solo il Discord che la trova e' nostro.
pub const CASA: &str = "THECHAT_CASA";

/// L'evento che dice a Discord di finire, seguito dal processo di THE CHAT: vale anche quando la sua finestra non c'e' ancora.
pub const VIA: &str = "Local\\THE CHAT Discord via";
/// A THE CHAT: l'incasso e' dentro, Discord deve ancora cominciare; la finestra c'e' (lparam: quale); si trascina la barra; le tre della finestra; una foto si apre o si chiude; Discord va a schermo
/// intero o torna; quanto gli serve almeno (due u16); quanti non letti; qualcuno l'ha chiamato e va mostrato.
pub const DENTRO: usize = 10;
pub const ECCOMI: usize = 11;
pub const PRESA: usize = 12;
pub const RIEMPI: usize = 13;
pub const RIDUCI: usize = 14;
pub const CHIUDI: usize = 15;
pub const VISORE: usize = 16;
pub const PIENO: usize = 17;
pub const MINIMO: usize = 18;
pub const BOLLINO: usize = 19;
pub const GUARDALO: usize = 20;

/// Dove sta la finestra di Discord, in pixel dello schermo, e quali pezzi se ne vedono, contati dal suo angolo.
#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Posto { pub x: i32, pub y: i32, pub largo: i32, pub alto: i32, pub si_vede: i32, pub raggio: i32, pub pezzi: [Pezzo; 2] }
/// Il primo e' il riquadro, con gli angoli tondi; il secondo la barra laterale, squadrata, o vuoto.
#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Pezzo { pub x: i32, pub y: i32, pub largo: i32, pub alto: i32 }
