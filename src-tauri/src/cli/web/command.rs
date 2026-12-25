//! Opening the page from the terminal, and `web`: the page without the menu.

use std::sync::Arc;

use serde_json::json;
use tokio::sync::Notify;

use super::access::OPENING;
use super::link::Link;
use super::{page, Server, Target};
use crate::cli::args::WebArgs;
use crate::cli::glossary::corrected_in_page;
use crate::cli::output::{exit, printable, Block, CliError, CommandResult, Mark, Outcome};
use crate::cli::{opening, projects, shell_quoted, signals, Context};

/// Show the page in the browser, or say where it is. Returns whether the browser
/// opened.
pub fn open_page(context: &Context, server: &Server, target: Target) -> bool {
    let lang = context.lang();
    let say = |mark, text| context.ui.notice_block(Block::Line(mark, text));
    if !page::is_there() {
        let command = page::BUILD_COMMAND;
        say(
            Mark::Warn,
            lang.tr(
                format!("Ce programme a été compilé sans sa page. Refais-le avec : {command}"),
                format!("This program was compiled without its page. Build it with: {command}"),
            ),
        );
    }
    if opening::address(&server.address(target.clone(), Some(OPENING))) {
        say(
            Mark::Ok,
            lang.tr(
                "Page ouverte dans le navigateur.",
                "Page open in the browser.",
            ),
        );
        return true;
    }
    say(
        Mark::Warn,
        lang.tr(
            "Impossible d'ouvrir le navigateur d'ici.",
            "The browser cannot be opened from here.",
        ),
    );
    say_address(context, server, target);
    false
}

/// An address typed by hand has no time limit, but opens the page once too.
fn say_address(context: &Context, server: &Server, target: Target) {
    let lang = context.lang();
    let address = server.address(target, None);
    context.ui.notice_block(Block::Line(
        Mark::Plain,
        lang.tr(
            "Ouvre cette adresse dans un navigateur de cet ordinateur (elle sert une seule fois) :",
            "Open this address in a browser of this computer (it works only once):",
        ),
    ));
    context.ui.notice(&format!("\n  {address}\n"));
}

/// `web [project]`: serve the page until Ctrl+C.
pub async fn web(context: &Context, args: WebArgs) -> CommandResult {
    let lang = context.lang();
    if context.ui.json {
        return Err(CliError::new(
            exit::USAGE,
            "no_json",
            lang.tr(
                "Cette commande ouvre une page pour une personne : elle n'a pas de réponse en \
                 JSON.",
                "This command opens a page for a person: it has no answer in JSON.",
            ),
        )
        .hint(lang.tr(
            "Pour lire et corriger des lignes sans page : segments, puis set.",
            "To read and correct lines without a page: segments, then set.",
        )));
    }
    let project_id = match &args.project {
        Some(asked) => {
            let state = context.state().await?;
            Some(projects::find(context, &state, asked).await?.id)
        }
        None => None,
    };
    let target = context.target(project_id);
    let stop = Arc::new(Notify::new());
    let on_stop = Arc::clone(&stop);
    let _listening = signals::listen(move || on_stop.notify_one())
        .map_err(|error| context.engine_error(error))?;
    let link = Arc::new(Link::default());
    let server = Server::start(context, Arc::clone(&link)).await?;
    if args.no_open {
        say_address(context, &server, target);
    } else {
        open_page(context, &server, target);
    }
    context.ui.notice_block(Block::Line(
        Mark::Plain,
        lang.tr(
            "Ctrl+C pour arrêter : la page ne pourra alors plus enregistrer.",
            "Ctrl+C to stop: the page will then no longer be able to save.",
        ),
    ));
    stop.notified().await;
    drop(server);
    let mut outcome =
        Outcome::new(json!({})).line(Mark::Ok, lang.tr("Page arrêtée.", "Page stopped."));
    // The menu asks about it instead.
    for project_id in link.renamed_projects() {
        let corrected = corrected_in_page(context, &link, &project_id).await?;
        let mut lines = Vec::new();
        for name in corrected {
            if !name.outdated.lines.is_empty() {
                lines.push((name.source, name.outdated.lines.len()));
            }
        }
        let short = project_id.get(..8).unwrap_or(&project_id);
        for (source, count) in lines {
            let (name, count) = (printable(&source), lang.lines(count));
            outcome = outcome
                .line(
                    Mark::Plain,
                    lang.tr(
                        format!("Déjà traduites sans le nouveau {name} : {count}."),
                        format!("Already translated without the new {name}: {count}."),
                    ),
                )
                .next(format!(
                    "translate {short} --again {}",
                    shell_quoted(&source)
                ));
        }
    }
    Ok(outcome)
}
