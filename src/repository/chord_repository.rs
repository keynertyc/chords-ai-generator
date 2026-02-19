use crate::models::chord::ChordProgression;

pub fn parse_response(raw: &str) -> Result<ChordProgression, String> {
    // Strip markdown code fences if present
    let json_str = raw
        .trim()
        .strip_prefix("```json")
        .or_else(|| raw.trim().strip_prefix("```"))
        .unwrap_or(raw.trim());
    let json_str = json_str.strip_suffix("```").unwrap_or(json_str).trim();

    serde_json::from_str::<ChordProgression>(json_str)
        .map_err(|e| format!("Failed to parse chord progression: {e}\n\nRaw response:\n{raw}"))
}
