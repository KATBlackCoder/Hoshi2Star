//! Ollama for a beginner, in the menu: is it there, how to get it, and the
//! download of a model. Nothing is installed or started from here.

use std::ffi::OsStr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Notify;

use crate::cli::output::{exit, CliError, Lang};
use crate::cli::progress::Meter;
use crate::cli::{server, signals, Context};
use crate::llm::ollama::{pull_model, PullError};

const DOWNLOAD_PAGE: &str = "https://ollama.com/download";
/// The official one (`docs/linux.mdx` of Ollama), for the user to run.
const LINUX_INSTALL: &str = "curl -fsSL https://ollama.com/install.sh | sh";
/// Time between two lines without a bar.
const LINE_INTERVAL: Duration = Duration::from_secs(30);

/// Whether this Ollama is on this computer, where its state can be told.
pub fn is_local(provider: &str, url: &str) -> bool {
    provider == "ollama" && server::is_local(url)
}

/// The program, among the folders of `PATH`. Not finding it proves nothing: it
/// can be in a container or in another folder.
fn found_in(path: Option<&OsStr>) -> Option<PathBuf> {
    let name = format!("ollama{}", std::env::consts::EXE_SUFFIX);
    std::env::split_paths(path?)
        .map(|folder| folder.join(&name))
        .find(|program| program.is_file())
}

pub fn is_found() -> bool {
    found_in(std::env::var_os("PATH").as_deref()).is_some()
}

/// Nothing answers at `url`: what to do, with `found` from [`is_found`].
pub fn silent(lang: Lang, url: &str, found: bool) -> CliError {
    let (message, hint) = if found {
        (
            lang.tr(
                format!("Ollama est installé, mais ne répond pas : {url}"),
                format!("Ollama is installed, but does not answer: {url}"),
            ),
            lang.tr(
                "Démarre Ollama : ouvre l'application, ou lance « ollama serve » dans un autre \
                 terminal.",
                "Start Ollama: open the application, or run \"ollama serve\" in another terminal.",
            ),
        )
    } else {
        let mut hint = lang.tr(
            format!(
                "Ollama fait tourner le modèle sur ce PC, gratuitement. Pour l'installer : \
                 {DOWNLOAD_PAGE}"
            ),
            format!(
                "Ollama runs the model on this computer, for free. To install it: {DOWNLOAD_PAGE}"
            ),
        );
        if cfg!(target_os = "linux") {
            hint.push_str(&lang.tr(
                format!(
                    "\nCommande officielle pour Linux, à lancer toi-même dans un autre terminal :\
                     \n    {LINUX_INSTALL}"
                ),
                format!(
                    "\nOfficial command for Linux, to run yourself in another terminal:\
                     \n    {LINUX_INSTALL}"
                ),
            ));
        }
        hint.push_str(&lang.tr(
            "\nS'il est déjà installé ailleurs (conteneur, autre dossier), démarre-le.",
            "\nIf it is already installed elsewhere (container, other folder), start it.",
        ));
        (
            lang.tr(
                format!("Ollama : pas trouvé sur ce PC, et rien ne répond à {url}"),
                format!("Ollama: not found on this computer, and nothing answers at {url}"),
            ),
            hint,
        )
    };
    CliError::new(exit::PROVIDER_UNAVAILABLE, "provider_unavailable", message).hint(hint)
}

/// `6,6 Go`, in the decimal units of download pages.
pub fn size(lang: Lang, bytes: u64) -> String {
    let (value, fr, en) = if bytes < 1_000_000_000 {
        (format!("{}", bytes / 1_000_000), "Mo", "MB")
    } else {
        (format!("{:.1}", bytes as f64 / 1e9), "Go", "GB")
    };
    lang.tr(
        format!("{} {fr}", value.replace('.', ",")),
        format!("{value} {en}"),
    )
}

/// Download `model`, with a bar. Ctrl+C stops it without ending the program.
pub fn download(context: &Context, url: &str, model: &str) -> Result<(), CliError> {
    let lang = context.lang();
    let failed =
        |error: std::io::Error| CliError::new(exit::ERROR, "operation_failed", error.to_string());
    let runtime = super::runtime()?;
    let stop = Arc::new(Notify::new());
    let asked = Arc::clone(&stop);
    let _listening = signals::listen(move || asked.notify_one()).map_err(failed)?;
    let label = lang.tr("Téléchargement", "Download");
    let meter = Meter::new(&context.ui, &label, LINE_INTERVAL);
    let details = |done, total| {
        let mut text = if total == 0 {
            lang.tr("Préparation…", "Preparing…")
        } else if done == total {
            lang.tr("Vérification…", "Checking…")
        } else {
            let (done, total) = (size(lang, done), size(lang, total));
            lang.tr(format!("{done} sur {total}"), format!("{done} of {total}"))
        };
        text.push_str(&lang.tr(" · Ctrl+C : arrêter", " · Ctrl+C: stop"));
        format!("  {text}")
    };
    let show = |done: u64, total: u64| {
        let text = || details(done, total);
        meter.show(done as usize, total as usize, text, text);
    };
    show(0, 0);
    let result = runtime.block_on(async {
        tokio::select! {
            result = pull_model(url, model, show) => Some(result),
            () = stop.notified() => None,
        }
    });
    drop(meter);
    runtime.shutdown_background();
    match result {
        Some(Ok(())) => Ok(()),
        Some(Err(error)) => Err(in_plain_words(lang, &error)),
        None => Err(CliError::new(
            exit::INTERRUPTED,
            "interrupted",
            lang.tr(
                "Téléchargement arrêté à ta demande.",
                "Download stopped at your request.",
            ),
        )
        .hint(lang.tr(
            "Si tu le relances, Ollama reprend là où il en était.",
            "If you start it again, Ollama goes on from there.",
        ))),
    }
}

fn in_plain_words(lang: Lang, error: &PullError) -> CliError {
    let detail = error.to_string();
    let words = detail.to_lowercase();
    let any = |known: &[&str]| known.iter().any(|known| words.contains(known));
    let (reason, action) = if matches!(error, PullError::Unreachable(_) | PullError::Cut) {
        (
            lang.tr("Ollama ne répond plus.", "Ollama no longer answers."),
            lang.tr(
                "Vérifie qu'il est toujours démarré, puis recommence.",
                "Check that it is still started, then try again.",
            ),
        )
    } else if any(&["no space left", "not enough space", "disk full"]) {
        (
            lang.tr(
                "Il n'y a plus assez de place sur le disque.",
                "There is not enough space left on the disk.",
            ),
            lang.tr(
                "Libère de la place, ou choisis un modèle plus petit.",
                "Free some space, or choose a smaller model.",
            ),
        )
    } else if any(&["newer version"]) {
        (
            lang.tr(
                "Ton Ollama est trop ancien pour ce modèle.",
                "Your Ollama is too old for this model.",
            ),
            lang.tr(
                format!("Mets-le à jour ({DOWNLOAD_PAGE}), puis recommence."),
                format!("Update it ({DOWNLOAD_PAGE}), then try again."),
            ),
        )
    } else if any(&[
        "dial tcp",
        "lookup",
        "timeout",
        "timed out",
        "connection",
        "unreachable",
        "max retries",
        "stalled",
        "eof",
    ]) {
        (
            lang.tr(
                "Ollama n'arrive pas à télécharger : problème de connexion.",
                "Ollama cannot download: connection problem.",
            ),
            lang.tr(
                "Vérifie ta connexion à Internet, puis recommence : ce qui est déjà téléchargé est \
                 gardé.",
                "Check your Internet connection, then try again: what is already downloaded is \
                 kept.",
            ),
        )
    } else {
        (
            lang.tr(
                "Ollama n'a pas pu télécharger ce modèle.",
                "Ollama could not download this model.",
            ),
            lang.tr(
                "Recommence plus tard, ou choisis un autre modèle.",
                "Try again later, or choose another model.",
            ),
        )
    };
    let detail = lang.tr(format!("Détail : {detail}"), format!("Detail: {detail}"));
    CliError::new(exit::ERROR, "download_failed", reason).hint(format!("{action}\n{detail}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_program_is_looked_for_in_the_path() {
        let dir = tempfile::tempdir().unwrap();
        let empty = dir.path().join("empty");
        let path = std::env::join_paths([&empty, &dir.path().to_path_buf()]).unwrap();
        assert_eq!(found_in(None), None);
        assert_eq!(found_in(Some(&path)), None);
        let name = format!("ollama{}", std::env::consts::EXE_SUFFIX);
        let program = dir.path().join(name);
        std::fs::write(&program, "").unwrap();
        assert_eq!(found_in(Some(&path)), Some(program));
    }

    #[test]
    fn a_failed_download_is_said_in_plain_words() {
        let said = |message: &str| {
            let error = PullError::Failed(message.to_string());
            in_plain_words(Lang::Fr, &error)
        };
        for (message, words) in [
            ("write /x: no space left on device", "place sur le disque"),
            (
                "dial tcp: lookup registry.ollama.ai: no such host",
                "problème de connexion",
            ),
            (
                "this model requires a newer version of Ollama",
                "trop ancien",
            ),
            ("file does not exist", "n'a pas pu"),
        ] {
            let error = said(message);
            assert!(error.message.contains(words), "{error:?}");
            assert!(error.hint.unwrap().contains(message));
        }
        let cut = in_plain_words(Lang::Fr, &PullError::Cut);
        assert!(cut.message.contains("ne répond plus"));
    }

    #[test]
    fn a_size_is_readable() {
        assert_eq!(size(Lang::Fr, 6_580_000_000), "6,6 Go");
        assert_eq!(size(Lang::En, 4_590_000_000), "4.6 GB");
        assert_eq!(size(Lang::Fr, 12_400_000), "12 Mo");
    }
}
