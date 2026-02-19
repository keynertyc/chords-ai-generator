use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Chord {
    pub name: String,
    pub tablature: [String; 6],
    pub degree: String,
}

#[derive(Debug, Deserialize)]
pub struct ChordProgression {
    pub title: String,
    pub description: String,
    pub chords: Vec<Chord>,
    pub progression: String,
    pub strumming_pattern: String,
    pub capo: String,
    pub tip: String,
}
