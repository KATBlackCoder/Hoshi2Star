pub mod pool;
pub mod project_context;

/// `ids` as one value, for `IN (SELECT value FROM json_each(?))`. SQLite
/// accepts 32,766 values in a statement: a list as long as a game must not
/// take one for each of its lines.
pub(crate) fn json_list(ids: &[String]) -> Result<String, sqlx::Error> {
    serde_json::to_string(ids).map_err(|error| sqlx::Error::Encode(Box::new(error)))
}
