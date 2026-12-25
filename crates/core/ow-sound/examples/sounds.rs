//! Writes every sound of the world as a WAV file into a folder, to be
//! listened to: `cargo run --release -p ow-sound --example sounds -- FOLDER`.

use ow_sound::Recipe;
use std::error::Error;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn Error>> {
    let folder = std::env::args_os()
        .nth(1)
        .map_or_else(|| PathBuf::from("sounds"), PathBuf::from);
    std::fs::create_dir_all(&folder)?;
    for recipe in Recipe::all() {
        // `Struck(Glass)` is a poor name for a file.
        let name = format!("{recipe:?}").replace('(', "-").replace(')', "");
        std::fs::write(folder.join(format!("{name}.wav")), recipe.wav())?;
    }
    Ok(())
}
