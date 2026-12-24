//! Language codes, as projects and settings store them.

/// Normalize a compact BCP-47 language code, from a command or the settings.
pub(crate) fn normalize_language(value: Option<String>, fallback: &str) -> Result<String, String> {
    let code = value.unwrap_or_else(|| fallback.to_string());
    let code = code.trim().to_ascii_lowercase();
    let valid = (2..=15).contains(&code.len())
        && code
            .split('-')
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric()));

    if valid {
        Ok(code)
    } else {
        Err(format!("invalid language code: {code}"))
    }
}
