use std::fs::{self, File};
use std::io;

fn main() -> io::Result<()> {
    fs::create_dir_all("notes")?;
    File::create("notes/note.txt")?;

    let entries = fs::read_dir("notes")?;
    for entry in entries {
        let entry = entry?;
        println!("{}", entry.path().display());
    }
    Ok(())
}