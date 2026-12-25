//! "Read the names", in the menu: the short list of the names of the game,
//! to correct one, add one or remove one, and the question about those that
//! contradict each other. Every change is a command of `glossary`, or was
//! made in the page of the browser: its lines are asked about here.

use serde_json::Value;

use super::web::Back;
use super::Menu;
use crate::cli::entries::Entry;
use crate::cli::glossary::{corrected_in_page, lines_to_redo, Corrected};
use crate::cli::guided::{say_error, Steps};
use crate::cli::output::{exit, printable, Block, CliError, Lang, Mark};
use crate::cli::runtime;
use crate::cli::web::Screen;

/// Names read at a time.
const PAGE: usize = 100;
/// Contradictions shown at a time: the next ones come once these are settled.
const PAIRS: usize = 10;
/// Names corrected in the page shown at a time.
const CORRECTED: usize = 10;

impl Menu<'_> {
    pub(super) fn names(&self, id: &str) -> Result<u8, dialoguer::Error> {
        let lang = self.lang();
        let (mut first, mut place) = (0, 0);
        loop {
            if let Err(code) = self.offer_corrected(id)? {
                return Ok(code);
            }
            let data = match self.list_names(id, PAGE, first) {
                Ok(data) => data,
                Err(error) => {
                    say_error(self, &error);
                    return Ok(error.exit);
                }
            };
            let names = array(&data, "terms");
            if names.is_empty() && first > 0 {
                // The last name of the last page was removed.
                (first, place) = (0, 0);
                continue;
            }
            let last = first + names.len();
            let total = data["total"].as_u64().unwrap_or(0) as usize;
            // Without any name, the page has nothing to show either.
            let to_page = usize::from(!names.is_empty());
            let mut lines = Vec::new();
            if to_page > 0 {
                lines.push(in_browser(lang));
            }
            lines.extend(names.iter().map(|name| self.name_line(name)));
            let more = last < total;
            if more {
                lines.push(lang.tr("Voir la suite", "Show the rest"));
            }
            lines.push(lang.tr("Ajouter un nom…", "Add a name…"));
            lines.push(lang.tr("Retour", "Back"));
            let prompt = if names.is_empty() {
                let entry = Entry::Scan.named(lang);
                lang.tr(
                    format!("Aucun nom. Pour les chercher : {entry}"),
                    format!("No name. To look for them: {entry}"),
                )
            } else {
                lang.tr(
                    format!(
                        "Noms {} à {last} sur {total}. Choisis un nom pour le corriger ou le retirer",
                        first + 1
                    ),
                    format!(
                        "Names {} to {last} of {total}. Choose a name to correct or remove it",
                        first + 1
                    ),
                )
            };
            let Some(chosen) = self.choose(prompt, &lines, to_page + place)? else {
                return Ok(exit::OK);
            };
            let Some(chosen) = chosen.checked_sub(to_page) else {
                (first, place) = (0, 0);
                match self.names_in_page(id)? {
                    Back::GoOn | Back::Here => continue,
                    Back::Stop => return Ok(exit::OK),
                }
            };
            match chosen.checked_sub(names.len()) {
                None => {
                    place = chosen;
                    self.change_name(id, &names[chosen])?;
                }
                Some(0) if more => (first, place) = (last, 0),
                Some(entry) if entry == usize::from(more) => self.add_name(id)?,
                Some(_) => return Ok(exit::OK),
            }
        }
    }

    fn list_names(&self, id: &str, limit: usize, offset: usize) -> Result<Value, CliError> {
        let (limit, offset) = (limit.to_string(), offset.to_string());
        let page = [
            "glossary", "list", "--limit", &limit, "--offset", &offset, id,
        ];
        Ok(self.ask(&page)?.data)
    }

    /// `リン → Rin · 12 lines`, set back under the name it is linked to.
    fn name_line(&self, name: &Value) -> String {
        let lang = self.lang();
        let target = name["target"].as_str().map_or_else(
            || lang.tr("(sans traduction)", "(no translation)"),
            printable,
        );
        let source = printable(text(name, "source"));
        let lines = lang.lines(name["lines"].as_u64().unwrap_or(0) as usize);
        let linked = if name["linkedTo"].is_string() {
            "└ "
        } else {
            ""
        };
        format!("{linked}{source} → {target} · {lines}")
    }

    fn change_name(&self, id: &str, name: &Value) -> Result<(), dialoguer::Error> {
        let lang = self.lang();
        let lines = [
            lang.tr("Corriger la traduction", "Correct the translation"),
            lang.tr("Retirer ce nom", "Remove this name"),
            lang.tr("Retour", "Back"),
        ];
        match self.choose(self.name_line(name), &lines, 0)? {
            Some(0) => self.correct_name(id, name),
            Some(1) => self.remove_name(id, text(name, "source")),
            _ => Ok(()),
        }
    }

    fn correct_name(&self, id: &str, name: &Value) -> Result<(), dialoguer::Error> {
        let lang = self.lang();
        let (source, current) = (text(name, "source"), text(name, "target"));
        if let Some(example) = name["examples"][0].as_str() {
            let label = lang.tr("Dans le jeu", "In the game");
            self.say(Block::Fields(vec![(label, printable(example))]));
        }
        let shown = printable(source);
        let prompt = lang.tr(
            format!("Traduction de {shown} (vide : laisser)"),
            format!("Translation of {shown} (empty: leave)"),
        );
        let typed = self.typed_over(prompt, current)?;
        let target = typed.trim();
        if target.is_empty() || target == current {
            self.say_line(
                Mark::Plain,
                lang.tr("Nom laissé tel quel.", "Name left as it is."),
            );
            return Ok(());
        }
        let option = format!("--target={target}");
        self.save_name(id, &["glossary", "edit", &option, "--", id, source])
    }

    fn add_name(&self, id: &str) -> Result<(), dialoguer::Error> {
        let lang = self.lang();
        let source = self.typed(lang.tr(
            "Nom, écrit comme dans le jeu (vide : retour)",
            "Name, written as in the game (empty: back)",
        ))?;
        if source.is_empty() {
            return Ok(());
        }
        let shown = printable(&source);
        let target = self.typed(lang.tr(
            format!("Traduction de {shown} (vide : retour)"),
            format!("Translation of {shown} (empty: back)"),
        ))?;
        if target.is_empty() {
            return Ok(());
        }
        self.save_name(id, &["glossary", "add", "--", id, &source, &target])
    }

    /// Run the command that writes a name, then offer to translate again the
    /// lines that do not follow it.
    fn save_name(&self, id: &str, command: &[&str]) -> Result<(), dialoguer::Error> {
        let lang = self.lang();
        let answer = self.command(command);
        let saved = answer.1.as_ref().ok().map(|outcome| outcome.data.clone());
        self.print(answer);
        let Some(saved) = saved else {
            return Ok(());
        };
        let count = |field: &str| saved[field].as_u64().unwrap_or(0) as usize;
        let (outdated, protected) = (count("linesToRedo"), count("linesProtected"));
        if protected > 0 {
            let lines = lang.lines(protected);
            self.say_line(
                Mark::Plain,
                lang.tr(
                    format!(
                        "Sans ce nom, mais peut-être écrites à la main : {lines}. Elles ne seront \
                         pas retraduites."
                    ),
                    format!(
                        "Without this name, but maybe written by hand: {lines}. They will not be \
                         translated again."
                    ),
                ),
            );
        }
        // Asked here, also if it was corrected in the page before.
        self.link.forget_renamed(id, text(&saved["term"], "id"));
        if outdated == 0 {
            return Ok(());
        }
        let target = printable(text(&saved["term"], "target"));
        let lines = lang.lines(outdated);
        let question = lang.tr(
            format!("Déjà traduites sans « {target} » : {lines}. Les retraduire maintenant ?"),
            format!("Already translated without \"{target}\": {lines}. Translate them again now?"),
        );
        if self.yes_or_no(question, false)? {
            if Steps::server_ready(self)?.is_ok() {
                let again = format!("--again={}", text(&saved["term"], "source"));
                self.run(&["translate", &again, id]);
            }
            return Ok(());
        }
        self.say_left(saved["term"]["enforcement"] == "required");
        Ok(())
    }

    /// Where the lines without a name are, once left as they are.
    fn say_left(&self, is_required: bool) {
        let lang = self.lang();
        // A required name prevents the export of the lines without it.
        let entry = if is_required {
            Entry::Correct
        } else {
            Entry::PointedOut
        };
        let entry = entry.named(lang);
        self.say_line(
            Mark::Plain,
            lang.tr(
                format!("Laissées telles quelles. Pour les relire : {entry}."),
                format!("Left as they are. To read them: {entry}."),
            ),
        );
    }

    /// Correct the names in the page.
    fn names_in_page(&self, id: &str) -> Result<Back, dialoguer::Error> {
        match self.send_to_page(id, Screen::Names) {
            Some(page) => self.is_back(&page),
            // Said: the names can still be corrected here.
            None => Ok(Back::Here),
        }
    }

    /// One question for all the names corrected in the page: their lines again,
    /// or not. The error is the exit code of what went wrong, already explained;
    /// the names not done yet are then asked about again.
    fn offer_corrected(&self, id: &str) -> Result<Result<(), u8>, dialoguer::Error> {
        let lang = self.lang();
        let read = || {
            runtime().and_then(|runtime| {
                runtime.block_on(corrected_in_page(self.context, &self.link, id))
            })
        };
        let refuse = |error: CliError| {
            say_error(self, &error);
            error.exit
        };
        let names = match read() {
            Ok(names) => names,
            Err(error) => return Ok(Err(refuse(error))),
        };
        let is_settled =
            |name: &Corrected| name.outdated.lines.is_empty() && name.outdated.protected == 0;
        let (settled, names): (Vec<_>, Vec<_>) = names.into_iter().partition(is_settled);
        for name in &settled {
            self.link.forget_renamed(id, &name.entry_id);
        }
        if names.is_empty() {
            return Ok(Ok(()));
        }
        let title = lang.tr("Noms corrigés dans la page", "Names corrected in the page");
        self.say(Block::Title(title));
        for name in names.iter().take(CORRECTED) {
            self.say_line(Mark::Plain, corrected_line(lang, name));
        }
        if let Some(hidden @ 1..) = names.len().checked_sub(CORRECTED) {
            self.say_hidden(hidden);
        }
        let lines = lines_to_redo(names.iter().map(|name| &name.outdated));
        let mut is_wanted = false;
        if lines > 0 {
            let lines = lang.lines(lines);
            let question = lang.tr(
                format!("Déjà traduites sans ces noms : {lines}. Les retraduire maintenant ?"),
                format!(
                    "Already translated without these names: {lines}. Translate them again now?"
                ),
            );
            is_wanted = self.yes_or_no(question, false)?;
            if !is_wanted {
                self.say_left(names.iter().any(|name| name.is_required));
            }
        }
        if is_wanted {
            if let Err(code) = Steps::server_ready(self)? {
                return Ok(Err(code));
            }
        }
        for name in names {
            // A line with several of them is translated with all of them.
            let is_left =
                |now: &Corrected| now.entry_id == name.entry_id && !now.outdated.lines.is_empty();
            if is_wanted && !name.outdated.lines.is_empty() {
                let now = match read() {
                    Ok(now) => now,
                    Err(error) => return Ok(Err(refuse(error))),
                };
                if now.iter().any(is_left) {
                    let again = format!("--again={}", name.source);
                    let reply = self.run(&["translate", &again, id]);
                    // Some lines may be left for the user to read: done too.
                    if reply.stopped || !matches!(reply.exit, exit::OK | exit::TO_REVIEW) {
                        return Ok(Err(reply.exit));
                    }
                }
            }
            self.link.forget_renamed(id, &name.entry_id);
        }
        Ok(Ok(()))
    }

    fn say_hidden(&self, hidden: usize) {
        let lang = self.lang();
        let hidden = lang.number(hidden as i64);
        self.say_line(
            Mark::Plain,
            lang.tr(
                format!("… et {hidden} de plus."),
                format!("… and {hidden} more."),
            ),
        );
    }

    fn remove_name(&self, id: &str, source: &str) -> Result<(), dialoguer::Error> {
        let lang = self.lang();
        let shown = printable(source);
        self.say_line(
            Mark::Warn,
            lang.tr(
                format!(
                    "{shown} ne servira plus, dans aucun de tes jeux. Les lignes déjà traduites ne \
                     changent pas. L'ajouter de nouveau le remet en service."
                ),
                format!(
                    "{shown} will no longer be used, in any of your games. The lines already \
                     translated do not change. Adding it again brings it back."
                ),
            ),
        );
        let question = lang.tr(format!("Retirer {shown} ?"), format!("Remove {shown}?"));
        if self.yes_or_no(question, false)? {
            self.print(self.command(&["glossary", "archive", "--", id, source]));
        }
        Ok(())
    }

    /// Show the names that contradict each other, until they are corrected or
    /// accepted. False to stop there.
    pub(super) fn names_agree(&self, id: &str) -> Result<Result<bool, u8>, dialoguer::Error> {
        let lang = self.lang();
        // The page first (WB-D18), until it cannot be opened.
        let mut first = 0;
        loop {
            if let Err(code) = self.offer_corrected(id)? {
                return Ok(Err(code));
            }
            let data = match self.list_names(id, 1, 0) {
                Ok(data) => data,
                Err(error) => {
                    say_error(self, &error);
                    return Ok(Err(error.exit));
                }
            };
            let pairs = array(&data, "contradictions");
            if pairs.is_empty() {
                return Ok(Ok(true));
            }
            self.say(Block::Title(
                lang.tr("Des noms se contredisent", "Names contradict each other"),
            ));
            let mut names: Vec<&Value> = Vec::new();
            for pair in pairs.iter().take(PAIRS) {
                let (name, inside) = (&pair["name"], &pair["inside"]);
                let said = |name: &Value| {
                    let field = |field| printable(text(name, field));
                    format!("{} → {}", field("source"), field("target"))
                };
                self.say_line(Mark::Warn, format!("{} / {}", said(inside), said(name)));
                for name in [inside, name] {
                    if !names.iter().any(|known| known["id"] == name["id"]) {
                        names.push(name);
                    }
                }
            }
            if let Some(hidden @ 1..) = pairs.len().checked_sub(PAIRS) {
                self.say_hidden(hidden);
            }
            let mut lines = vec![in_browser(lang)];
            lines.extend(names.iter().map(|name| {
                let (source, target) = (text(name, "source"), text(name, "target"));
                lang.tr(
                    format!("Corriger {source} → {target}"),
                    format!("Correct {source} → {target}"),
                )
            }));
            lines.push(lang.tr("Continuer ainsi", "Go on like this"));
            lines.push(lang.tr("Retour", "Back"));
            let question = lang.tr(
                "Le même nom aurait deux traductions dans le jeu. Que faire ?",
                "The same name would have two translations in the game. What to do?",
            );
            match self.choose(question, &lines, first)? {
                Some(0) => match self.names_in_page(id)? {
                    Back::GoOn => {}
                    Back::Here => first = 1,
                    Back::Stop => return Ok(Ok(false)),
                },
                Some(chosen) if chosen <= names.len() => {
                    self.correct_name(id, names[chosen - 1])?;
                }
                Some(chosen) if chosen == names.len() + 1 => return Ok(Ok(true)),
                _ => return Ok(Ok(false)),
            }
        }
    }
}

fn in_browser(lang: Lang) -> String {
    lang.tr("Relire dans le navigateur", "Read in the browser")
}

/// `リン → Rin: 3 lines to translate again, 1 maybe written by hand`.
fn corrected_line(lang: Lang, name: &Corrected) -> String {
    let (source, target) = (printable(&name.source), printable(&name.target));
    let lines = lang.lines(name.outdated.lines.len());
    let mut line = lang.tr(
        format!("{source} → {target} : {lines} sans ce nom"),
        format!("{source} → {target}: {lines} without this name"),
    );
    if name.outdated.protected > 0 {
        let by_hand = lang.lines(name.outdated.protected);
        line += &lang.tr(
            format!(" ; peut-être écrites à la main, et laissées : {by_hand}"),
            format!("; maybe written by hand, and left: {by_hand}"),
        );
    }
    line
}

fn text<'a>(name: &'a Value, field: &str) -> &'a str {
    name[field].as_str().unwrap_or_default()
}

fn array<'a>(data: &'a Value, field: &str) -> &'a [Value] {
    data[field].as_array().map_or(&[], Vec::as_slice)
}
