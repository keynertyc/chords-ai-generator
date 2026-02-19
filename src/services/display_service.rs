use std::fmt::Write as FmtWrite;
use std::fs;
use std::path::Path;

use colored::Colorize;

use crate::models::chord::ChordProgression;

const STRING_NAMES: [&str; 6] = ["e", "B", "G", "D", "A", "E"];
const CHORD_WIDTH: usize = 12;

pub fn render(progression: &ChordProgression) {
    let plain = build_plain_text(progression);
    print_colored(progression, &plain);
}

pub fn save_to_file(progression: &ChordProgression) -> Result<String, String> {
    let plain = build_plain_text(progression);
    let filename = slugify(&progression.title);
    let path = format!("{filename}.txt");

    if Path::new(&path).exists() {
        let mut counter = 1;
        loop {
            let candidate = format!("{filename}_{counter}.txt");
            if !Path::new(&candidate).exists() {
                fs::write(&candidate, &plain).map_err(|e| format!("Failed to save: {e}"))?;
                return Ok(candidate);
            }
            counter += 1;
        }
    }

    fs::write(&path, &plain).map_err(|e| format!("Failed to save: {e}"))?;
    Ok(path)
}

fn slugify(title: &str) -> String {
    title
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .collect::<String>()
        .trim_matches('_')
        .to_string()
}

fn build_plain_text(progression: &ChordProgression) -> String {
    let mut out = String::new();

    writeln!(out, "🎸 {}", progression.title).unwrap();
    writeln!(out, "{}", progression.description).unwrap();
    writeln!(out).unwrap();

    // Chord names row
    let header: Vec<String> = progression
        .chords
        .iter()
        .map(|c| format!("{:<width$}", format!("{} ({})", c.name, c.degree), width = CHORD_WIDTH))
        .collect();
    writeln!(out, "   {}", header.join("")).unwrap();

    // Tablature rows
    for string_idx in 0..6 {
        let label = format!("{:<2}|", STRING_NAMES[string_idx]);
        let frets: Vec<String> = progression
            .chords
            .iter()
            .map(|c| {
                let fret = c.tablature.get(string_idx).map(|s| s.as_str()).unwrap_or("x");
                format!("{:<width$}", format!("---{}---", fret), width = CHORD_WIDTH)
            })
            .collect();
        writeln!(out, "{}{}", label, frets.join("")).unwrap();
    }

    writeln!(out).unwrap();
    writeln!(out, "Progresión:  {}", progression.progression).unwrap();
    writeln!(out, "Rasgueo:     {}", progression.strumming_pattern).unwrap();
    writeln!(out, "Capo:        {}", progression.capo).unwrap();
    writeln!(out).unwrap();
    writeln!(out, "💡 {}", progression.tip).unwrap();

    out
}

fn print_colored(progression: &ChordProgression, _plain: &str) {
    println!();
    println!("{}", format!("🎸 {}", progression.title).bold().cyan());
    println!("{}", progression.description.dimmed());
    println!();

    // Chord names row
    let header: Vec<String> = progression
        .chords
        .iter()
        .map(|c| format!("{:<width$}", format!("{} ({})", c.name, c.degree), width = CHORD_WIDTH))
        .collect();
    println!("   {}", header.join("").bold().yellow());

    // Tablature rows
    for string_idx in 0..6 {
        let label = format!("{:<2}|", STRING_NAMES[string_idx]);
        let frets: Vec<String> = progression
            .chords
            .iter()
            .map(|c| {
                let fret = c.tablature.get(string_idx).map(|s| s.as_str()).unwrap_or("x");
                format!("{:<width$}", format!("---{}---", fret), width = CHORD_WIDTH)
            })
            .collect();
        println!("{}{}", label.bold(), frets.join(""));
    }

    println!();
    println!(
        "{}  {}",
        "Progresión:".bold().green(),
        progression.progression
    );
    println!(
        "{}     {}",
        "Rasgueo:".bold().green(),
        progression.strumming_pattern
    );
    println!(
        "{}        {}",
        "Capo:".bold().green(),
        progression.capo
    );
    println!();
    println!("💡 {}", progression.tip.italic());
    println!();
}
