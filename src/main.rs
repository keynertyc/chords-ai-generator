mod config;
mod models;
mod repository;
mod services;

use colored::Colorize;
use dialoguer::{Confirm, Input, Select};

use crate::config::Config;
use crate::models::prompt::UserPreferences;
use crate::repository::chord_repository;
use crate::services::display_service;
use crate::services::openai_service::OpenAIService;
use crate::services::prompt_service;

fn ask_preferences() -> Result<UserPreferences, String> {
    println!();
    println!("{}", "🎸 Chords Generator".bold().cyan());
    println!(
        "{}",
        "Generate beautiful chord progressions with AI".dimmed()
    );
    println!();

    let genre: String = Input::new()
        .with_prompt("🎵 Genre/Rhythm (e.g. rock, blues, bachata, bossa nova jazz)")
        .interact_text()
        .map_err(|e| format!("Input error: {e}"))?;

    let keys = vec![
        "C Major", "C Minor", "D Major", "D Minor", "E Major", "E Minor", "F Major", "F Minor",
        "G Major", "G Minor", "A Major", "A Minor", "B Major", "B Minor",
    ];
    let key_idx = Select::new()
        .with_prompt("🎹 Key")
        .items(&keys)
        .default(0)
        .interact()
        .map_err(|e| format!("Selection error: {e}"))?;

    let moods = vec![
        "Alegre (Happy)",
        "Triste (Sad)",
        "Épico (Epic)",
        "Romántico (Romantic)",
        "Melancólico (Melancholic)",
        "Energético (Energetic)",
        "Relajado (Chill)",
        "Misterioso (Mysterious)",
    ];
    let mood_idx = Select::new()
        .with_prompt("💫 Mood")
        .items(&moods)
        .default(0)
        .interact()
        .map_err(|e| format!("Selection error: {e}"))?;

    let counts = vec!["4", "6", "8"];
    let count_idx = Select::new()
        .with_prompt("🔢 Number of chords")
        .items(&counts)
        .default(0)
        .interact()
        .map_err(|e| format!("Selection error: {e}"))?;

    let chord_count: usize = counts[count_idx].parse().unwrap();

    Ok(UserPreferences {
        genre,
        key: keys[key_idx].to_string(),
        mood: moods[mood_idx].to_string(),
        chord_count,
    })
}

async fn generate(openai: &OpenAIService, preferences: &UserPreferences) -> Result<(), String> {
    println!();
    println!("{}", "⏳ Generating chord progression...".yellow());

    let system_prompt = prompt_service::build_system_prompt();
    let user_prompt = prompt_service::build_user_prompt(preferences);

    let raw_response = openai.chat(&system_prompt, &user_prompt).await?;
    let progression = chord_repository::parse_response(&raw_response)?;

    display_service::render(&progression);

    // Ask to save
    let save = Confirm::new()
        .with_prompt("💾 Save to file?")
        .default(false)
        .interact()
        .map_err(|e| format!("Input error: {e}"))?;

    if save {
        match display_service::save_to_file(&progression) {
            Ok(path) => println!("{} {}", "✅ Saved to".green().bold(), path),
            Err(e) => eprintln!("{} {e}", "Error saving:".red().bold()),
        }
    }

    Ok(())
}

#[tokio::main]
async fn main() {
    let config = match Config::load() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{} {e}", "Error:".red().bold());
            std::process::exit(1);
        }
    };

    let preferences = match ask_preferences() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{} {e}", "Error:".red().bold());
            std::process::exit(1);
        }
    };

    let openai = OpenAIService::new(&config);

    loop {
        if let Err(e) = generate(&openai, &preferences).await {
            eprintln!("{} {e}", "Error:".red().bold());
            std::process::exit(1);
        }

        let regenerate = Confirm::new()
            .with_prompt("🔄 Generate another progression with the same preferences?")
            .default(false)
            .interact()
            .unwrap_or(false);

        if !regenerate {
            println!("{}", "🎶 Happy playing! 🎸".bold().cyan());
            break;
        }
    }
}
