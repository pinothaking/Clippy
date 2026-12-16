use arboard::Clipboard;
use enigo::{Direction, Enigo, Key, Keyboard, Settings};
use std::{thread::sleep, time::Duration};

/// Simula Cmd+C nell'app che ha la selezione.
fn simulate_copy() -> Option<()> {
    let mut enigo = Enigo::new(&Settings::default()).ok()?;
    enigo.key(Key::Meta, Direction::Press).ok()?;
    enigo.key(Key::Unicode('c'), Direction::Click).ok()?;
    enigo.key(Key::Meta, Direction::Release).ok()?;
    Some(())
}

/// Restituisce il testo selezionato nell'app in primo piano,
/// oppure None se non c'era selezione.
pub fn grab_selection() -> Option<String> {
    let mut clipboard = Clipboard::new().ok()?;

    // 1. Ricorda cosa c'era (solo testo; immagini e altro vanno persi)
    let backup = clipboard.get_text().ok();

    // 2. Svuota, così capiamo se la copia riesce
    clipboard.clear().ok()?;

    // 3. Pausa: lascia il tempo di rilasciare Alt e Cmd della hotkey
    sleep(Duration::from_millis(150));

    // 4. Chiedi all'app di copiare la selezione
    simulate_copy()?;

    // 5. Pausa: lascia il tempo all'app di riempire la clipboard
    sleep(Duration::from_millis(100));

    // 6. Leggi; se è vuota, non c'era selezione
    let selected = clipboard.get_text().ok().filter(|t| !t.is_empty());

    // 7. Rimetti com'era la clipboard
    match backup {
        Some(old) => {
            let _ = clipboard.set_text(old);
        }
        None => {
            let _ = clipboard.clear();
        }
    }

    selected
}


