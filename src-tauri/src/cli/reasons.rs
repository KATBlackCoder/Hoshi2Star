//! The errors of the control in plain words, for the menu. The commands keep
//! their codes and labels, which programs and guides know.

use crate::cli::output::Lang;
use crate::cli::segments::one_line;
use crate::core::qa::QaError;

/// Why a line is refused, and what to do about it.
pub fn reason(lang: Lang, error: &QaError) -> String {
    let text = match error {
        QaError::EmptyTranslation => {
            lang.tr("La traduction est vide.", "The translation is empty.")
        }
        QaError::UnchangedSource => lang.tr(
            "La traduction est une copie du texte du jeu.",
            "The translation is a copy of the text of the game.",
        ),
        QaError::SourceScriptRemaining { .. } => lang.tr(
            "Il reste des mots dans la langue du jeu.",
            "Some words are still in the language of the game.",
        ),
        QaError::SuspiciousExpansion { .. } => lang.tr(
            "La traduction est beaucoup trop longue pour ce texte : le modèle a sans doute ajouté \
             des phrases.",
            "The translation is much too long for this text: the model has probably added \
             sentences.",
        ),
        QaError::ContextLeak { neighbor_text } => lang.tr(
            format!("Le texte d'une ligne voisine est recopié ici : « {neighbor_text} »"),
            format!("The text of a line nearby is copied here: \"{neighbor_text}\""),
        ),
        QaError::InconsistentRepeatedSource { variants } => lang.tr(
            format!(
                "Ce texte revient dans le jeu avec {variants} traductions différentes : donne la \
                 même partout."
            ),
            format!(
                "This text comes back in the game with {variants} different translations: give \
                 the same one everywhere."
            ),
        ),
        QaError::MissingPlaceholder { placeholder } => lang.tr(
            format!("Il manque le code du jeu {placeholder} : recopie-le tel quel."),
            format!("The game code {placeholder} is missing: copy it as it is."),
        ),
        QaError::UnknownPlaceholder { placeholder } => lang.tr(
            format!("Une marque technique est restée : enlève {placeholder}"),
            format!("A technical mark is left: remove {placeholder}"),
        ),
        QaError::MisplacedFacePrefix { expected, found } if expected.is_empty() => lang.tr(
            format!("Le code {found} (image du personnage) n'est pas dans le texte du jeu : enlève-le."),
            format!("The code {found} (picture of the character) is not in the text of the game: remove it."),
        ),
        QaError::MisplacedFacePrefix { expected, .. } => lang.tr(
            format!("Le texte doit commencer par le code {expected} (image du personnage)."),
            format!("The text must start with the code {expected} (picture of the character)."),
        ),
        QaError::MissingFormatSpecifier { placeholder } => lang.tr(
            format!("Il manque {placeholder}, que le jeu remplace par une valeur."),
            format!("{placeholder} is missing: the game puts a value there."),
        ),
        QaError::LineTooLong { line, .. } => lang.tr(
            format!("La ligne {line} risque de dépasser de la fenêtre."),
            format!("Line {line} may not fit in the window."),
        ),
        QaError::BomDetected => lang.tr(
            "Un caractère invisible est resté au début : réécris le premier mot.",
            "An invisible character is left at the start: write the first word again.",
        ),
        QaError::TerminologyMismatch {
            source_term,
            expected_targets,
            ..
        } => {
            let expected = expected_targets.join(lang.tr(" » ou « ", "\" or \"").as_str());
            lang.tr(
                format!("« {source_term} » devrait être traduit par « {expected} »."),
                format!("\"{source_term}\" should be translated as \"{expected}\"."),
            )
        }
        // Each rule already says what it forbids.
        QaError::ConstraintViolation { .. } => error.label(lang.code()),
    };
    one_line(&text)
}

/// The name of a kind of error (`QaError::type_key`).
pub fn kind(lang: Lang, key: &str) -> String {
    match key {
        "empty_translation" => lang.tr("traduction vide", "empty translation"),
        "unchanged_source" => lang.tr("texte pas traduit", "text not translated"),
        "source_script_remaining" => lang.tr(
            "mots restés dans la langue du jeu",
            "words left in the language of the game",
        ),
        "suspicious_expansion" => lang.tr("traduction trop longue", "translation too long"),
        "context_leak" => lang.tr("texte d'une ligne voisine", "text of a line nearby"),
        "inconsistent_repeated_source" => lang.tr(
            "même texte traduit différemment",
            "same text translated differently",
        ),
        "missing_placeholder" => lang.tr("code du jeu manquant", "missing game code"),
        "unknown_placeholder" => lang.tr("marque technique restée", "technical mark left"),
        "misplaced_face_prefix" => lang.tr(
            "code de l'image du personnage",
            "code of the picture of the character",
        ),
        "missing_format_specifier" => lang.tr("valeur manquante", "missing value"),
        "line_too_long" => lang.tr("ligne trop large", "line too wide"),
        "bom_detected" => lang.tr("caractère invisible", "invisible character"),
        "terminology_mismatch" => lang.tr(
            "nom traduit autrement que prévu",
            "name not translated as expected",
        ),
        "constraint_violation" => lang.tr("règle du jeu non respectée", "rule of the game broken"),
        other => other.to_string(),
    }
}
