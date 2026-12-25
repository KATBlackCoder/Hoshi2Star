//! The entries of the menu of a game. The messages take the names from here
//! too: they cannot name an entry that is not there, or not where it is.

use crate::cli::output::Lang;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry {
    Everything,
    /// To the page, on this game.
    Review,
    Export,
    More,
    Leave,
    Quit,
    /// In the list of projects only: to the page, without a game.
    Web,
    /// What the page does, for a computer without a browser.
    Here,
    Check,
    Correct,
    PointedOut,
    Names,
    Options,
    Scan,
    TranslateNames,
    TranslateSome,
    TranslateAll,
    Remove,
}

/// The first level.
pub const MAIN: [Entry; 6] = [
    Entry::Everything,
    Entry::Review,
    Entry::Export,
    Entry::More,
    Entry::Leave,
    Entry::Quit,
];

/// Under [`Entry::Here`].
pub const HERE: [Entry; 4] = [
    Entry::Check,
    Entry::Correct,
    Entry::PointedOut,
    Entry::Names,
];

/// Under [`Entry::More`].
pub const MORE: [Entry; 7] = [
    Entry::Here,
    Entry::Options,
    Entry::Scan,
    Entry::TranslateNames,
    Entry::TranslateSome,
    Entry::TranslateAll,
    Entry::Remove,
];

impl Entry {
    pub fn label(self, lang: Lang) -> String {
        match self {
            Self::Everything => lang.tr(
                "Tout faire : noms, traduction, contrôle, zip",
                "Do everything: names, translation, check, zip",
            ),
            Self::Web => lang.tr("Ouvrir dans le navigateur", "Open in the browser"),
            Self::Review => lang.tr(
                "Relire et corriger dans le navigateur",
                "Read and correct in the browser",
            ),
            Self::Here => lang.tr("Corriger sans navigateur…", "Correct without a browser…"),
            Self::Export => lang.tr("Exporter le jeu", "Export the game"),
            Self::More => lang.tr("Plus d'options…", "More options…"),
            Self::Leave => lang.tr("Changer de projet", "Change project"),
            Self::Quit => lang.tr("Quitter", "Quit"),
            Self::Check => lang.tr("Contrôler", "Check"),
            Self::Correct => lang.tr(
                "Corriger les lignes bloquées",
                "Correct the lines that block",
            ),
            Self::PointedOut => lang.tr("Voir les lignes signalées", "Show the lines pointed out"),
            Self::Names => lang.tr("Relire les noms", "Read the names"),
            Self::Options => lang.tr("Voir les options du jeu", "Show the options of the game"),
            Self::Scan => lang.tr("Chercher les noms", "Look for the names"),
            Self::TranslateNames => lang.tr("Traduire les noms", "Translate the names"),
            Self::TranslateSome => lang.tr(
                "Traduire un nombre de lignes…",
                "Translate a number of lines…",
            ),
            Self::TranslateAll => {
                lang.tr("Traduire tout ce qui reste", "Translate all that is left")
            }
            Self::Remove => lang.tr(
                "Retirer ce projet de la liste",
                "Remove this project from the list",
            ),
        }
    }

    /// The entry that leads to this one; none at the first level.
    fn group(self) -> Option<Self> {
        if HERE.contains(&self) {
            Some(Self::Here)
        } else if MORE.contains(&self) {
            Some(Self::More)
        } else {
            None
        }
    }

    /// The entry in a message, from the first level.
    pub fn named(self, lang: Lang) -> String {
        let quoted = |entry: Self| {
            let label = entry.label(lang);
            // The rest of the label only explains it.
            let name = label.split([':']).next().unwrap_or_default().trim();
            lang.tr(format!("« {name} »"), format!("\"{name}\""))
        };
        match self.group() {
            Some(group) => format!(
                "{}{}{}",
                group.named(lang),
                lang.tr(", puis ", ", then "),
                quoted(self)
            ),
            None => quoted(self),
        }
    }
}

/// Where the names are read and corrected, in a message.
pub fn names_in_page(lang: Lang) -> String {
    let entry = Entry::Review.named(lang);
    lang.tr(
        format!("{entry}, écran Noms"),
        format!("{entry}, screen Names"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entry_is_named_where_it_is() {
        let named = |entry: Entry| entry.named(Lang::Fr);
        assert_eq!(named(Entry::Everything), "« Tout faire »");
        assert_eq!(
            named(Entry::Correct),
            "« Plus d'options… », puis « Corriger sans navigateur… », puis « Corriger les lignes \
             bloquées »"
        );
        assert_eq!(
            Entry::Scan.named(Lang::En),
            "\"More options…\", then \"Look for the names\""
        );
    }
}
