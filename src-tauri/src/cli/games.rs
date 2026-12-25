//! The folder of the games to translate, for the menu. Only read, except to
//! create it when the user accepts: a game is never moved, copied or deleted.

use std::path::{Path, PathBuf};

use crate::engines::detector::{detect_engine, Engine};
use crate::engines::wolf::sources::packed_error;

/// A game found in the folder.
#[derive(Debug, PartialEq, Eq)]
pub struct Game {
    /// Its folder, as `archive/game` when it is one level deeper.
    pub name: String,
    pub path: PathBuf,
    pub engine: Engine,
    /// Wolf RPG game to decrypt first.
    pub packed: bool,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Found {
    pub games: Vec<Game>,
    /// Folders without a supported game, links, and archives to extract.
    pub ignored: Vec<String>,
}

/// The folder of the settings, or the usual one: the same in every language.
pub fn folder(setting: &str, home: Option<&Path>) -> Option<PathBuf> {
    if setting.trim().is_empty() {
        return home.map(|home| home.join("Hoshi2Star").join("Jeux"));
    }
    Some(PathBuf::from(setting))
}

/// The games of `dir`, by name. Links are not followed: they could lead
/// anywhere.
pub fn scan(dir: &Path) -> std::io::Result<Found> {
    let mut found = Found::default();
    for entry in entries(dir)? {
        if !entry.is_dir {
            found.ignored.push(entry.name);
            continue;
        }
        if let Some(game) = game(&entry) {
            found.games.push(game);
            continue;
        }
        // An extracted archive often holds a single folder. One that cannot
        // be read has no game to offer.
        let inside = entries(&entry.path).unwrap_or_default();
        let before = found.games.len();
        found.games.extend(
            inside
                .iter()
                .filter(|inner| inner.is_dir)
                .filter_map(game)
                .map(|inner| Game {
                    name: format!("{}/{}", entry.name, inner.name),
                    ..inner
                }),
        );
        if found.games.len() == before {
            found.ignored.push(entry.name);
        }
    }
    Ok(found)
}

struct Entry {
    name: String,
    path: PathBuf,
    /// A real folder, whose path the commands can take.
    is_dir: bool,
}

/// Folders, links and archives of `dir`, by name. Hidden ones and other files
/// are not games the user has put there.
fn entries(dir: &Path) -> std::io::Result<Vec<Entry>> {
    let mut entries = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let (kind, path) = (entry.file_type()?, entry.path());
        let name = entry.file_name().to_string_lossy().into_owned();
        let is_archive = || {
            let extension = path.extension().unwrap_or_default();
            ["zip", "rar", "7z"]
                .iter()
                .any(|archive| extension.eq_ignore_ascii_case(archive))
        };
        if name.starts_with('.') || (kind.is_file() && !is_archive()) {
            continue;
        }
        entries.push(Entry {
            is_dir: kind.is_dir() && path.to_str().is_some(),
            name,
            path,
        });
    }
    entries.sort_by_key(|entry| (entry.name.to_lowercase(), entry.name.clone()));
    Ok(entries)
}

fn game(entry: &Entry) -> Option<Game> {
    let (engine, packed) = match detect_engine(&entry.path) {
        Ok(engine) => (engine, false),
        Err(_) if packed_error(&entry.path).is_some() => (Engine::Wolf, true),
        Err(_) => return None,
    };
    Some(Game {
        name: entry.name.clone(),
        path: entry.path.clone(),
        engine,
        packed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put_game(dir: &Path) {
        std::fs::create_dir_all(dir.join("data")).unwrap();
        std::fs::write(dir.join("data/System.json"), r#"{"gameTitle": "x"}"#).unwrap();
    }

    #[test]
    fn games_are_found_down_to_one_level_deeper() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("Jeux");
        put_game(&root.join("b"));
        put_game(&root.join("Archive/Un"));
        put_game(&root.join("Archive/Deux"));
        put_game(&root.join("loin/plus/loin"));
        std::fs::create_dir_all(root.join("vide")).unwrap();
        std::fs::create_dir_all(root.join(".cache")).unwrap();
        std::fs::write(root.join("jeu.ZIP"), "").unwrap();
        std::fs::write(root.join("notes.txt"), "").unwrap();
        put_game(&dir.path().join("ailleurs"));
        #[cfg(unix)]
        std::os::unix::fs::symlink(dir.path().join("ailleurs"), root.join("lien")).unwrap();

        let found = scan(&root).unwrap();
        let names: Vec<&str> = found.games.iter().map(|game| game.name.as_str()).collect();
        assert_eq!(names, ["Archive/Deux", "Archive/Un", "b"]);
        assert_eq!(found.games[1].path, root.join("Archive/Un"));
        assert!(found.games.iter().all(|game| game.engine == Engine::MvMz));
        let mut ignored = vec!["jeu.ZIP", "lien", "loin", "vide"];
        if cfg!(not(unix)) {
            ignored.remove(1);
        }
        assert_eq!(found.ignored, ignored);
    }

    #[test]
    fn the_usual_folder_is_in_the_home() {
        let home = Path::new("/home/moi");
        assert_eq!(
            folder("", Some(home)).unwrap(),
            home.join("Hoshi2Star/Jeux")
        );
        assert_eq!(folder("/jeux", Some(home)).unwrap(), Path::new("/jeux"));
        assert_eq!(folder("", None), None);
        assert!(scan(Path::new("/nulle/part")).is_err());
    }
}
