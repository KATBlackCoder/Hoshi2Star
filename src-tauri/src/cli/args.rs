//! The command line: options, help in French or English, and usage errors.
//!
//! Help is written here in French; [`ENGLISH`] holds its translation, and a
//! test checks that nothing is missing from it.

use std::ffi::OsString;
use std::path::PathBuf;

use clap::builder::PossibleValuesParser;
use clap::error::{ContextKind, ContextValue, ErrorKind};
use clap::{ArgAction, Args, CommandFactory, FromArgMatches, Parser, Subcommand};

use crate::cli::output::{exit, CliError, Lang};

pub const PROGRAM: &str = "hoshi2star-cli";

/// Traduire un jeu RPG japonais depuis le terminal
#[derive(Debug, Parser)]
#[command(name = PROGRAM, version, disable_help_subcommand = true)]
pub struct Cli {
    #[command(flatten)]
    pub global: Global,
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Clone, Args)]
pub struct Global {
    /// Répondre par un seul objet JSON, pour un programme ou une IA
    #[arg(long, display_order = 900, global = true)]
    pub json: bool,
    /// Dossier de données à utiliser au lieu de celui de l'app
    #[arg(long, display_order = 900, global = true, value_name = "DOSSIER")]
    pub data_dir: Option<PathBuf>,
    /// Ne pas utiliser de couleurs
    #[arg(long, display_order = 900, global = true)]
    pub no_color: bool,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Lister les projets
    List,
    /// Ouvrir un jeu : le détecter, en extraire les textes, créer son projet
    Open(OpenArgs),
    /// Montrer l'avancement d'un projet
    Status(ProjectArg),
    /// Montrer ou changer les réglages, communs avec l'app
    Config {
        #[command(subcommand)]
        action: Option<ConfigAction>,
    },
    /// Lister les modèles du serveur : vérifie aussi qu'il répond
    Models(ServerArgs),
    /// Préparer les noms et les mots à traduire partout de la même façon
    Glossary {
        #[command(subcommand)]
        action: GlossaryAction,
    },
    /// Traduire ce qui reste d'un projet
    Translate(TranslateArgs),
    /// Montrer ou changer les options du jeu : textes en plus, ajustement aux fenêtres
    Options(OptionsArgs),
    /// Lister les lignes d'un projet
    Segments(SegmentsArgs),
    /// Corriger des traductions, lues sur l'entrée standard : [{"id": "…", "target": "…"}]
    Set(ProjectArg),
    /// Contrôler les traductions, sans rien changer
    Qa(ProjectArg),
    /// Créer le zip du jeu traduit ; refusé s'il manque une ligne ou si une erreur est critique
    Export(ProjectArg),
    /// Lire et corriger les lignes dans le navigateur, jusqu'à Ctrl+C
    Web(WebArgs),
}

impl Command {
    /// Name given in the JSON answer.
    pub fn name(&self) -> &'static str {
        match self {
            Self::List => "list",
            Self::Open(_) => "open",
            Self::Status(_) => "status",
            Self::Config { .. } => "config",
            Self::Models(_) => "models",
            Self::Glossary { action } => action.name(),
            Self::Translate(_) => "translate",
            Self::Options(_) => "options",
            Self::Segments(_) => "segments",
            Self::Set(_) => "set",
            Self::Qa(_) => "qa",
            Self::Export(_) => "export",
            Self::Web(_) => "web",
        }
    }
}

#[derive(Debug, Args)]
pub struct ProjectArg {
    /// Identifiant du projet, début de l'identifiant, ou nom
    #[arg(value_name = "PROJET")]
    pub project: String,
}

#[derive(Debug, Args)]
pub struct WebArgs {
    /// Projet à montrer ; sans lui, la page propose de choisir
    #[arg(value_name = "PROJET")]
    pub project: Option<String>,
    /// Afficher l'adresse de la page sans ouvrir le navigateur
    #[arg(long)]
    pub no_open: bool,
}

#[derive(Debug, Args)]
pub struct OpenArgs {
    /// Dossier du jeu
    #[arg(value_name = "DOSSIER")]
    pub folder: PathBuf,
    /// Langue du jeu (ja, en, zh…) ; sinon celle des réglages
    #[arg(long, value_name = "LANGUE")]
    pub from: Option<String>,
    /// Langue de la traduction (fr, en, es…) ; sinon celle des réglages
    #[arg(long, value_name = "LANGUE")]
    pub to: Option<String>,
    /// Déchiffrer d'abord un jeu Wolf RPG empaqueté (ses archives sont déplacées, pas supprimées)
    #[arg(long)]
    pub unpack: bool,
}

#[derive(Debug, Subcommand)]
pub enum ConfigAction {
    /// Montrer les réglages
    Show,
    /// Changer un ou plusieurs réglages
    Set {
        /// Un réglage puis sa valeur ; plusieurs paires sont possibles
        #[arg(required = true, num_args = 2.., value_names = ["CLÉ", "VALEUR"])]
        pairs: Vec<String>,
    },
}

#[derive(Debug, Clone, Default, Args)]
pub struct ServerArgs {
    /// Serveur : ollama, lmstudio, openai, huggingface ou custom
    #[arg(long, value_name = "SERVEUR",
          value_parser = PossibleValuesParser::new(["ollama", "lmstudio", "openai", "huggingface", "custom"]))]
    pub provider: Option<String>,
    /// Adresse du serveur ; demande aussi --provider
    #[arg(long, value_name = "ADRESSE")]
    pub url: Option<String>,
}

#[derive(Debug, Args)]
pub struct TranslateArgs {
    #[command(flatten)]
    pub project: ProjectArg,
    #[command(flatten)]
    pub model: ModelArgs,
    /// Ne traduire que N lignes, pour juger la qualité et la durée
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(u32).range(1..))]
    pub limit: Option<u32>,
    /// Retraduire les lignes déjà traduites qui n'ont pas la traduction de ce nom
    #[arg(long, value_name = "TERME", conflicts_with = "limit")]
    pub again: Option<String>,
    /// Minutes de travail avant une pause
    #[arg(long, value_name = "MIN", value_parser = clap::value_parser!(u64).range(1..=1440))]
    pub rest_every: Option<u64>,
    /// Minutes de pause ; 0 = aucune pause
    #[arg(long, value_name = "MIN", value_parser = clap::value_parser!(u64).range(0..=1440))]
    pub rest: Option<u64>,
}

#[derive(Debug, Clone, Default, Args)]
pub struct ModelArgs {
    #[command(flatten)]
    pub server: ServerArgs,
    /// Modèle à utiliser
    #[arg(long, value_name = "MODÈLE")]
    pub model: Option<String>,
    /// Lignes par requête, dans la limite du profil
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(u32).range(1..=100))]
    pub batch_size: Option<u32>,
    /// Profil : eco (8 lignes au plus), balanced (20) ou fast (100)
    #[arg(long, value_name = "PROFIL",
          value_parser = PossibleValuesParser::new(["eco", "balanced", "fast"]))]
    pub profile: Option<String>,
}

#[derive(Debug, Subcommand)]
pub enum GlossaryAction {
    /// Chercher les noms et les mots du jeu
    Scan(ProjectArg),
    /// Lister les termes du projet : les noms, sauf demande contraire
    List(GlossaryListArgs),
    /// Ajouter un terme et sa traduction, ou remettre un terme archivé
    Add {
        #[command(flatten)]
        project: ProjectArg,
        /// Terme, écrit comme dans le jeu
        #[arg(value_name = "TERME")]
        source: String,
        /// Traduction à utiliser
        #[arg(value_name = "TRADUCTION")]
        target: String,
        #[command(flatten)]
        options: TermArgs,
    },
    /// Changer un terme
    Edit {
        #[command(flatten)]
        project: ProjectArg,
        /// Terme, écrit comme dans le jeu
        #[arg(value_name = "TERME")]
        source: String,
        /// Traduction à utiliser
        #[arg(long, value_name = "TRADUCTION")]
        target: Option<String>,
        #[command(flatten)]
        options: TermArgs,
    },
    /// Ne plus utiliser un terme, dans aucun projet
    Archive {
        #[command(flatten)]
        project: ProjectArg,
        /// Un ou plusieurs termes, écrits comme dans le jeu
        #[arg(value_name = "TERME", required = true)]
        sources: Vec<String>,
    },
    /// Faire traduire par le modèle les noms qui n'ont pas de traduction
    Translate {
        #[command(flatten)]
        project: ProjectArg,
        #[command(flatten)]
        model: ModelArgs,
        /// Traduire tous les termes, et pas seulement la liste courte des noms
        #[arg(long)]
        all: bool,
    },
}

impl GlossaryAction {
    fn name(&self) -> &'static str {
        match self {
            Self::Scan(_) => "glossary scan",
            Self::List(_) => "glossary list",
            Self::Add { .. } => "glossary add",
            Self::Edit { .. } => "glossary edit",
            Self::Archive { .. } => "glossary archive",
            Self::Translate { .. } => "glossary translate",
        }
    }
}

#[derive(Debug, Args)]
pub struct TermArgs {
    /// Sorte de terme : character, place, item, skill, general…
    #[arg(long = "type", value_name = "TYPE")]
    pub semantic_type: Option<String>,
    /// Force : required (exigé), preferred (préféré) ou contextual (indicatif)
    #[arg(long, value_name = "FORCE",
          value_parser = PossibleValuesParser::new(["required", "preferred", "contextual"]))]
    pub enforcement: Option<String>,
    /// Utiliser aussi cette traduction dans les autres projets
    #[arg(long)]
    pub global: bool,
}

#[derive(Debug, Args)]
pub struct GlossaryListArgs {
    #[command(flatten)]
    pub project: ProjectArg,
    /// Montrer tous les termes, et pas seulement la liste courte des noms
    #[arg(long)]
    pub all: bool,
    /// Seulement les termes sans traduction
    #[arg(long)]
    pub untranslated: bool,
    /// Chercher un terme, nom ou mot ordinaire
    #[arg(long, value_name = "TEXTE")]
    pub search: Option<String>,
    /// Nombre de termes montrés (100 par défaut, 500 au plus)
    #[arg(long, value_name = "N", default_value_t = 100,
          value_parser = clap::value_parser!(u32).range(1..=500))]
    pub limit: u32,
    /// Nombre de termes à sauter
    #[arg(long, value_name = "N", default_value_t = 0)]
    pub offset: u32,
}

#[derive(Debug, Args)]
pub struct OptionsArgs {
    #[command(flatten)]
    pub project: ProjectArg,
    /// Ajuster le texte aux fenêtres du jeu à l'export : on ou off
    #[arg(long, value_name = "on|off", value_parser = PossibleValuesParser::new(["on", "off"]))]
    pub text_fit: Option<String>,
    /// Ajouter une catégorie de textes au projet (répétable)
    #[arg(long, value_name = "CATÉGORIE")]
    pub enable: Vec<String>,
    /// Retirer une catégorie, avec ses traductions (répétable)
    #[arg(long, value_name = "CATÉGORIE")]
    pub disable: Vec<String>,
    /// Accepter les conséquences affichées d'une catégorie liée
    #[arg(long)]
    pub accept_consequences: bool,
}

#[derive(Debug, Args)]
pub struct SegmentsArgs {
    #[command(flatten)]
    pub project: ProjectArg,
    /// Seulement : untranslated, translated, needs_review ou reviewed
    #[arg(long, value_name = "ÉTAT",
          value_parser = PossibleValuesParser::new(["untranslated", "translated", "needs_review", "reviewed"]))]
    pub status: Option<String>,
    /// Seulement les lignes qui empêchent l'export, avec leurs erreurs
    #[arg(long)]
    pub critical: bool,
    /// Seulement les lignes contenant ce texte, dans le jeu ou la traduction
    #[arg(long, value_name = "TEXTE")]
    pub search: Option<String>,
    /// Nombre de lignes montrées (50 par défaut, 500 au plus)
    #[arg(long, value_name = "N", default_value_t = 50,
          value_parser = clap::value_parser!(u32).range(1..=500))]
    pub limit: u32,
    /// Nombre de lignes à sauter
    #[arg(long, value_name = "N", default_value_t = 0)]
    pub offset: u32,
}

const HELP_FLAG: &str = "Afficher cette aide";
const VERSION_FLAG: &str = "Afficher la version";

/// French help text, then English.
const ENGLISH: &[(&str, &str)] = &[
    (HELP_FLAG, "Show this help"),
    (VERSION_FLAG, "Show the version"),
    ("Traduire un jeu RPG japonais depuis le terminal", "Translate a Japanese RPG from the terminal"),
    ("Répondre par un seul objet JSON, pour un programme ou une IA", "Answer with a single JSON object, for a program or an AI"),
    ("Dossier de données à utiliser au lieu de celui de l'app", "Data folder to use instead of the app's"),
    ("Ne pas utiliser de couleurs", "Do not use colours"),
    ("Lister les projets", "List the projects"),
    ("Lire et corriger les lignes dans le navigateur, jusqu'à Ctrl+C", "Read and correct the lines in the browser, until Ctrl+C"),
    ("Projet à montrer ; sans lui, la page propose de choisir", "Project to show; without it, the page lets you choose"),
    ("Afficher l'adresse de la page sans ouvrir le navigateur", "Show the address of the page without opening the browser"),
    ("Ouvrir un jeu : le détecter, en extraire les textes, créer son projet", "Open a game: detect it, extract its texts, create its project"),
    ("Montrer l'avancement d'un projet", "Show the progress of a project"),
    ("Montrer ou changer les réglages, communs avec l'app", "Show or change the settings, shared with the app"),
    ("Lister les modèles du serveur : vérifie aussi qu'il répond", "List the models of the server: also checks that it answers"),
    ("Préparer les noms et les mots à traduire partout de la même façon", "Prepare the names and words to translate the same way everywhere"),
    ("Chercher les noms et les mots du jeu", "Look for the names and words of the game"),
    ("Lister les termes du projet : les noms, sauf demande contraire", "List the terms of the project: names, unless asked otherwise"),
    ("Ajouter un terme et sa traduction, ou remettre un terme archivé", "Add a term and its translation, or bring an archived one back"),
    ("Terme, écrit comme dans le jeu", "Term, written as in the game"),
    ("Traduction à utiliser", "Translation to use"),
    ("Changer un terme", "Change a term"),
    ("Ne plus utiliser un terme, dans aucun projet", "Stop using a term, in any project"),
    ("Un ou plusieurs termes, écrits comme dans le jeu", "One or more terms, written as in the game"),
    ("Faire traduire par le modèle les noms qui n'ont pas de traduction", "Have the model translate the names without a translation"),
    ("Traduire tous les termes, et pas seulement la liste courte des noms", "Translate every term, and not only the short list of names"),
    ("Sorte de terme : character, place, item, skill, general…", "Kind of term: character, place, item, skill, general…"),
    ("Force : required (exigé), preferred (préféré) ou contextual (indicatif)", "Strength: required, preferred or contextual (a mere hint)"),
    ("Utiliser aussi cette traduction dans les autres projets", "Also use this translation in the other projects"),
    ("Montrer tous les termes, et pas seulement la liste courte des noms", "Show every term, and not only the short list of names"),
    ("Seulement les termes sans traduction", "Only the terms without a translation"),
    ("Chercher un terme, nom ou mot ordinaire", "Look for a term, name or ordinary word"),
    ("Nombre de termes montrés (100 par défaut, 500 au plus)", "Number of terms shown (100 by default, 500 at most)"),
    ("Nombre de termes à sauter", "Number of terms to skip"),
    ("Traduire ce qui reste d'un projet", "Translate what is left of a project"),
    ("Montrer ou changer les options du jeu : textes en plus, ajustement aux fenêtres", "Show or change the options of the game: extra texts, fitting to the windows"),
    ("Ajuster le texte aux fenêtres du jeu à l'export : on ou off", "Fit the text to the windows of the game at export: on or off"),
    ("Ajouter une catégorie de textes au projet (répétable)", "Add a category of texts to the project (repeatable)"),
    ("Retirer une catégorie, avec ses traductions (répétable)", "Remove a category, with its translations (repeatable)"),
    ("Accepter les conséquences affichées d'une catégorie liée", "Accept the shown consequences of a linked category"),
    ("Lister les lignes d'un projet", "List the lines of a project"),
    ("Seulement : untranslated, translated, needs_review ou reviewed", "Only: untranslated, translated, needs_review or reviewed"),
    ("Seulement les lignes qui empêchent l'export, avec leurs erreurs", "Only the lines that block the export, with their errors"),
    ("Seulement les lignes contenant ce texte, dans le jeu ou la traduction", "Only the lines holding this text, in the game or the translation"),
    ("Nombre de lignes montrées (50 par défaut, 500 au plus)", "Number of lines shown (50 by default, 500 at most)"),
    ("Nombre de lignes à sauter", "Number of lines to skip"),
    ("Corriger des traductions, lues sur l'entrée standard : [{\"id\": \"…\", \"target\": \"…\"}]", "Correct translations, read from standard input: [{\"id\": \"…\", \"target\": \"…\"}]"),
    ("Contrôler les traductions, sans rien changer", "Check the translations, without changing anything"),
    ("Créer le zip du jeu traduit ; refusé s'il manque une ligne ou si une erreur est critique", "Build the zip of the translated game; refused if a line is missing or an error is critical"),
    ("Identifiant du projet, début de l'identifiant, ou nom", "Project id, start of the id, or name"),
    ("Dossier du jeu", "Game folder"),
    ("Langue du jeu (ja, en, zh…) ; sinon celle des réglages", "Language of the game (ja, en, zh…); the settings' one by default"),
    ("Langue de la traduction (fr, en, es…) ; sinon celle des réglages", "Language of the translation (fr, en, es…); the settings' one by default"),
    ("Déchiffrer d'abord un jeu Wolf RPG empaqueté (ses archives sont déplacées, pas supprimées)", "First decrypt a packed Wolf RPG game (its archives are moved, not deleted)"),
    ("Montrer les réglages", "Show the settings"),
    ("Changer un ou plusieurs réglages", "Change one or more settings"),
    ("Un réglage puis sa valeur ; plusieurs paires sont possibles", "A setting then its value; several pairs are possible"),
    ("Serveur : ollama, lmstudio, openai, huggingface ou custom", "Server: ollama, lmstudio, openai, huggingface or custom"),
    ("Adresse du serveur ; demande aussi --provider", "Address of the server; also needs --provider"),
    ("Ne traduire que N lignes, pour juger la qualité et la durée", "Only translate N lines, to judge quality and duration"),
    ("Retraduire les lignes déjà traduites qui n'ont pas la traduction de ce nom", "Translate again the translated lines that do not have the translation of this name"),
    ("Minutes de travail avant une pause", "Minutes of work before a rest"),
    ("Minutes de pause ; 0 = aucune pause", "Minutes of rest; 0 = no rest"),
    ("Modèle à utiliser", "Model to use"),
    ("Lignes par requête, dans la limite du profil", "Lines per request, within the limit of the profile"),
    ("Profil : eco (8 lignes au plus), balanced (20) ou fast (100)", "Profile: eco (8 lines at most), balanced (20) or fast (100)"),
];

/// Names of values shown in the usage line.
const ENGLISH_VALUES: &[(&str, &str)] = &[
    ("PROJET", "PROJECT"),
    ("DOSSIER", "FOLDER"),
    ("LANGUE", "LANGUAGE"),
    ("SERVEUR", "SERVER"),
    ("ADRESSE", "ADDRESS"),
    ("MODÈLE", "MODEL"),
    ("PROFIL", "PROFILE"),
    ("TERME", "TERM"),
    ("TRADUCTION", "TRANSLATION"),
    ("FORCE", "STRENGTH"),
    ("CLÉ", "KEY"),
    ("CATÉGORIE", "CATEGORY"),
    ("ÉTAT", "STATUS"),
    ("TEXTE", "TEXT"),
    ("VALEUR", "VALUE"),
];

fn english(text: &str) -> Option<&'static str> {
    ENGLISH
        .iter()
        .chain(ENGLISH_VALUES)
        .find_map(|(fr, en)| (*fr == text).then_some(*en))
}

/// The command line in `lang`: clap itself only speaks English.
pub fn command(lang: Lang) -> clap::Command {
    localize(Cli::command(), lang, true)
}

fn localize(command: clap::Command, lang: Lang, root: bool) -> clap::Command {
    let translate = |text: String| match lang {
        Lang::Fr => text,
        Lang::En => english(&text).map_or(text, str::to_string),
    };
    let flag = |id: &'static str, short, help: &str, action| {
        clap::Arg::new(id)
            .short(short)
            .long(id)
            .help(help.to_string())
            .action(action)
            .display_order(999)
    };
    let mut command = command
        .disable_help_flag(true)
        .disable_version_flag(true)
        .arg(flag("help", 'h', HELP_FLAG, ArgAction::Help));
    if root {
        command = command.arg(flag("version", 'V', VERSION_FLAG, ArgAction::Version));
    }
    if let Some(about) = command.get_about().map(ToString::to_string) {
        command = command.about(translate(about));
    }
    let usage = lang.tr("Utilisation :", "Usage:");
    command
        .help_template(format!(
            "{{about-with-newline}}\n{usage} {{usage}}\n\n{{all-args}}\n"
        ))
        .subcommand_value_name(lang.tr("COMMANDE", "COMMAND"))
        .subcommand_help_heading(lang.tr("Commandes", "Commands"))
        .mut_args(|arg| {
            let takes_values = arg.get_action().takes_values();
            let arg = if takes_values {
                arg.hide_possible_values(true).hide_default_value(true)
            } else {
                arg
            };
            let names: Vec<String> = arg
                .get_value_names()
                .unwrap_or_default()
                .iter()
                .map(|name| translate(name.to_string()))
                .collect();
            let arg = if names.is_empty() || !takes_values {
                arg
            } else {
                arg.value_names(names)
            };
            match arg.get_help().map(ToString::to_string) {
                Some(help) => arg.help(translate(help)),
                None => arg,
            }
        })
        .mut_subcommands(|subcommand| localize(subcommand, lang, false))
}

/// What the command line asks for.
#[derive(Debug)]
pub enum Request {
    Run(Command),
    /// `--help` or `--version`.
    Show(&'static str, String),
    /// Only global options.
    Nothing,
}

pub fn parse(argv: &[OsString], lang: Lang) -> Result<Request, CliError> {
    let parsed = command(lang)
        .try_get_matches_from(argv)
        .and_then(|matches| Cli::from_arg_matches(&matches));
    match parsed {
        Ok(cli) => Ok(cli.command.map_or(Request::Nothing, Request::Run)),
        Err(error) => match error.kind() {
            ErrorKind::DisplayHelp => Ok(Request::Show("help", error.render().to_string())),
            ErrorKind::DisplayVersion => Ok(Request::Show("version", error.render().to_string())),
            _ => Err(usage_error(&error, lang)),
        },
    }
}

/// A usage error in `lang`. A value is never repeated: a key pasted in the
/// wrong place must not end up on screen or in a log.
fn usage_error(error: &clap::Error, lang: Lang) -> CliError {
    let context = |kind| match error.get(kind) {
        Some(ContextValue::String(text)) => vec![text.clone()],
        Some(ContextValue::Strings(texts)) => texts.clone(),
        _ => Vec::new(),
    };
    // Only names of options and arguments, never what was typed as a value.
    let names: Vec<String> = context(ContextKind::InvalidArg)
        .into_iter()
        .filter(|name| name.starts_with("--") || name.starts_with('<'))
        .map(|name| name.split('=').next().unwrap_or_default().to_string())
        .collect();
    let names = names.join(", ");
    let accepted = context(ContextKind::ValidValue).join(", ");
    let (code, message) = match error.kind() {
        ErrorKind::InvalidSubcommand => (
            "unknown_command",
            lang.tr("Commande inconnue.", "Unknown command."),
        ),
        ErrorKind::UnknownArgument if names.is_empty() => (
            "unexpected_argument",
            lang.tr("Argument en trop.", "Unexpected argument."),
        ),
        ErrorKind::UnknownArgument => (
            "unknown_option",
            lang.tr(
                format!("Option inconnue : {names}."),
                format!("Unknown option: {names}."),
            ),
        ),
        ErrorKind::MissingRequiredArgument => (
            "missing_argument",
            lang.tr(
                format!("Il manque : {names}."),
                format!("Missing: {names}."),
            ),
        ),
        ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand | ErrorKind::MissingSubcommand => (
            "missing_command",
            lang.tr("Il manque une commande.", "A command is missing."),
        ),
        ErrorKind::InvalidValue if accepted.is_empty() => (
            "missing_value",
            lang.tr(
                format!("Il manque une valeur pour {names}."),
                format!("A value is missing for {names}."),
            ),
        ),
        ErrorKind::InvalidValue => (
            "invalid_value",
            lang.tr(
                format!("Valeur refusée pour {names}. Valeurs possibles : {accepted}."),
                format!("Invalid value for {names}. Accepted values: {accepted}."),
            ),
        ),
        ErrorKind::ValueValidation => (
            "invalid_value",
            lang.tr(
                format!("Valeur refusée pour {names} : un nombre permis est attendu."),
                format!("Invalid value for {names}: an accepted number is expected."),
            ),
        ),
        ErrorKind::TooFewValues | ErrorKind::WrongNumberOfValues | ErrorKind::TooManyValues => (
            "missing_value",
            lang.tr(
                format!(
                    "Nombre de valeurs incorrect pour {}.",
                    names.trim_end_matches('.')
                ),
                format!(
                    "Wrong number of values for {}.",
                    names.trim_end_matches('.')
                ),
            ),
        ),
        _ => (
            "invalid_arguments",
            lang.tr("Arguments invalides.", "Invalid arguments."),
        ),
    };
    let suggestion = [ContextKind::SuggestedSubcommand, ContextKind::SuggestedArg]
        .into_iter()
        .flat_map(context)
        .next();
    let hint = match suggestion {
        Some(name) => lang.tr(
            format!("Tu voulais dire : {name} ?"),
            format!("Did you mean: {name}?"),
        ),
        None => lang.tr(
            format!("Aide : {PROGRAM} --help, ou {PROGRAM} <commande> --help"),
            format!("Help: {PROGRAM} --help, or {PROGRAM} <command> --help"),
        ),
    };
    CliError::new(exit::USAGE, code, message).hint(hint)
}

/// The global options, read before the rest: the settings that choose the
/// language of an error are in the data folder.
pub fn global_options(argv: &[OsString]) -> Global {
    let mut global = Global {
        json: false,
        data_dir: None,
        no_color: false,
    };
    let mut args = argv.iter().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--") => break,
            Some("--json") => global.json = true,
            Some("--no-color") => global.no_color = true,
            Some("--data-dir") => global.data_dir = args.next().map(PathBuf::from),
            Some(other) => {
                if let Some(folder) = other.strip_prefix("--data-dir=") {
                    global.data_dir = Some(PathBuf::from(folder));
                }
            }
            None => {}
        }
    }
    global
}

/// Whether nothing is asked for: the menu may be shown.
pub fn has_only_global_options(argv: &[OsString]) -> bool {
    matches!(parse(argv, Lang::Fr), Ok(Request::Nothing))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(args: &[&str]) -> Vec<OsString> {
        std::iter::once(PROGRAM)
            .chain(args.iter().copied())
            .map(OsString::from)
            .collect()
    }

    #[test]
    fn the_command_line_is_consistent() {
        command(Lang::Fr).debug_assert();
        command(Lang::En).debug_assert();
    }

    #[test]
    fn every_help_text_exists_in_english() {
        fn check(command: &clap::Command) {
            let about = command.get_about().expect("a command without help");
            assert!(english(&about.to_string()).is_some(), "{about}");
            for arg in command.get_arguments() {
                if ["help", "version"].contains(&arg.get_id().as_str()) {
                    continue;
                }
                let help = arg.get_help().expect("an argument without help");
                assert!(english(&help.to_string()).is_some(), "{help}");
                for name in arg.get_value_names().unwrap_or_default() {
                    let known = ["N", "MIN", "on|off", "TYPE"].contains(&name.as_str());
                    let flag = !arg.get_action().takes_values();
                    assert!(known || flag || english(name).is_some(), "{name}");
                }
            }
            command.get_subcommands().for_each(check);
        }
        check(&Cli::command());
    }

    #[test]
    fn help_follows_the_language() {
        let help = |lang| match parse(&argv(&["open", "--help"]), lang).unwrap() {
            Request::Show("help", text) => text,
            other => panic!("{other:?}"),
        };
        let (fr, en) = (help(Lang::Fr), help(Lang::En));
        assert!(fr.contains("Utilisation : hoshi2star-cli open"), "{fr}");
        assert!(fr.contains("Dossier du jeu"), "{fr}");
        assert!(en.contains("Usage: hoshi2star-cli open"), "{en}");
        assert!(en.contains("Game folder"), "{en}");
    }

    #[test]
    fn a_usage_error_never_repeats_a_value() {
        for args in [
            &["--api-key", "SECRET"][..],
            &["--api-key=SECRET"],
            &["list", "SECRET"],
            &["SECRET"],
            &["translate", "p", "--batch-size", "SECRET"],
            &["translate", "p", "--provider", "SECRET"],
            &["config", "set", "SECRET"],
        ] {
            let error = parse(&argv(args), Lang::Fr).unwrap_err();
            assert_eq!(error.exit, exit::USAGE);
            assert!(!format!("{error:?}").contains("SECRET"), "{error:?}");
        }
    }

    #[test]
    fn global_options_are_found_anywhere() {
        let global = global_options(&argv(&["status", "x", "--json", "--data-dir=/d"]));
        assert!(global.json && !global.no_color);
        assert_eq!(global.data_dir, Some(PathBuf::from("/d")));
    }
}
