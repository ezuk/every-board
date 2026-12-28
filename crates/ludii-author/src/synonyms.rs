//! Says what to write instead of definitions that do not exist.

/// What to write instead of a definition that does not exist.
pub(crate) fn definition(name: &str) -> Option<String> {
    let is_player = name.strip_prefix(['P', 'p']).is_some_and(|rest| rest.parse::<u8>().is_ok());
    is_player.then(|| format!("Players are written without quotes: {name}"))
}
