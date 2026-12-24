//! `options`: what the project leaves out unless asked (CL-D13), that is
//! optional categories of texts (MV/MZ) and fitting the text to the windows.

use serde_json::{json, Value};

use crate::cli::args::OptionsArgs;
use crate::cli::output::{exit, CliError, CommandResult, Lang, Mark, Outcome};
use crate::cli::{projects, Context};
use crate::commands::coverage::{
    scan_text_coverage_core, set_text_categories_core, CategoryChange, CategoryView, CoverageView,
};
use crate::commands::text_fit::{get_text_fit_core, set_text_fit_core, TextFitView};
use crate::domain::types::Project;
use crate::engines::mv_mz::coverage::CategoryState;
use crate::state::AppState;

/// Options of a project that are available, for `open` and `status`.
pub struct Available {
    /// Categories with texts in this game, not extracted.
    disabled: Vec<CategoryView>,
    text_fit: Option<TextFitView>,
    /// An option that could not be read, and why.
    unknown: Vec<String>,
}

pub async fn available(state: &AppState, project: &Project) -> Available {
    let mut unknown = Vec::new();
    let disabled = match scan_text_coverage_core(state, project.id.clone()).await {
        Ok(coverage) => coverage
            .categories
            .into_iter()
            .filter(|category| {
                !category.enabled
                    && category.segment_count > 0
                    && category.state != CategoryState::Blocked
            })
            .collect(),
        Err(error) => {
            unknown.push(error);
            Vec::new()
        }
    };
    let text_fit = match get_text_fit_core(state, project.id.clone()).await {
        Ok(view) => Some(view),
        Err(error) => {
            unknown.push(error);
            None
        }
    };
    Available {
        disabled,
        text_fit,
        unknown,
    }
}

impl Available {
    fn text_fit_available(&self) -> bool {
        self.text_fit.as_ref().is_some_and(|fit| fit.supported)
    }

    fn text_fit_enabled(&self) -> bool {
        self.text_fit
            .as_ref()
            .is_some_and(|fit| fit.settings.enabled())
    }

    pub fn json(&self) -> Value {
        json!({
            "disabledCategories": self
                .disabled
                .iter()
                .map(|category| json!({
                    "key": category.key,
                    "title": category.title,
                    "segmentCount": category.segment_count,
                    "state": category.state,
                }))
                .collect::<Vec<_>>(),
            "textFitAvailable": self.text_fit_available(),
            "textFitEnabled": self.text_fit_enabled(),
        })
    }

    /// Say what is available but off. Nothing is ever turned on by itself.
    pub fn report(&self, lang: Lang, id: &str, outcome: &mut Outcome) {
        let mut off = Vec::new();
        if !self.disabled.is_empty() {
            let lines: usize = self
                .disabled
                .iter()
                .map(|category| category.segment_count)
                .sum();
            let count = lang.count(
                self.disabled.len(),
                (
                    "catégorie de textes en plus",
                    "catégories de textes en plus",
                ),
                ("extra category of texts", "extra categories of texts"),
            );
            off.push(format!("{count} ({})", lang.lines(lines)));
        }
        if self.text_fit_available() && !self.text_fit_enabled() {
            off.push(lang.tr(
                "l'ajustement du texte aux fenêtres",
                "fitting the text to the windows",
            ));
        }
        if !off.is_empty() {
            let off = off.join(lang.tr(" et ", " and ").as_str());
            outcome.warn(
                "options_disabled",
                lang.tr(
                    format!("Disponible mais désactivé : {off}."),
                    format!("Available but off: {off}."),
                ),
            );
            outcome.next.push(format!("options {id}"));
        }
        for error in &self.unknown {
            outcome.warn(
                "options_unavailable",
                lang.tr(
                    format!("Options du jeu illisibles : {error}"),
                    format!("Cannot read the options of the game: {error}"),
                ),
            );
        }
    }
}

pub async fn options(context: &Context, args: OptionsArgs) -> CommandResult {
    let state = context.state().await?;
    let project = projects::find(context, &state, &args.project.project).await?;
    let id = project.id.clone();
    let lang = context.lang();
    let mut coverage = scan_text_coverage_core(&state, id.clone())
        .await
        .map_err(|error| context.engine_error(error))?;
    let mut fit = get_text_fit_core(&state, id.clone())
        .await
        .map_err(|error| context.engine_error(error))?;

    // Everything is checked before the first change.
    let changes = category_changes(lang, &args, &coverage)?;
    let text_fit = args.text_fit.as_deref().map(|value| value == "on");
    if text_fit == Some(true) && !fit.supported {
        return Err(CliError::new(
            exit::ERROR,
            "text_fit_unsupported",
            lang.tr(
                "L'ajustement du texte n'est pas possible pour ce jeu.",
                "Fitting the text is not possible for this game.",
            ),
        )
        .hint(fit.reason.unwrap_or_default()));
    }
    let changed = !changes.is_empty() || text_fit.is_some();
    if let Some(on) = text_fit {
        let mut settings = fit.settings.clone();
        settings.enabled_dialogue = on;
        // Wolf RPG only lays out its messages.
        settings.enabled_descriptions = on && fit.wolf.is_none();
        set_text_fit_core(&state, id.clone(), settings)
            .await
            .map_err(|error| CliError::new(exit::ERROR, "text_fit_refused", error))?;
        fit = get_text_fit_core(&state, id.clone())
            .await
            .map_err(|error| context.engine_error(error))?;
    }
    if !changes.is_empty() {
        coverage = set_text_categories_core(&state, id.clone(), changes)
            .await
            .map_err(|error| context.engine_error(error))?;
    }
    let stats = projects::stats(context, &state, &id).await?;

    let mut outcome = Outcome::new(json!({
        "projectId": id,
        "categoriesSupported": coverage.supported,
        "categories": coverage.categories,
        "textFit": {
            "supported": fit.supported,
            "enabled": fit.settings.enabled(),
            "reason": fit.reason,
            "settings": fit.settings,
        },
        "stats": stats,
    }))
    .title(projects::project_title(&project));
    if changed {
        outcome = outcome.line(Mark::Ok, lang.tr("Options enregistrées.", "Options saved."));
    }
    outcome = describe(lang, outcome, &coverage, &fit);
    let short = id.get(..8).unwrap_or(&id);
    Ok(if changed && stats.resumable_count > 0 {
        outcome.next(format!("translate {short}"))
    } else if changed {
        outcome.next(format!("status {short}"))
    } else {
        outcome.next(lang.tr(
            format!("options {short} --enable <catégorie>"),
            format!("options {short} --enable <category>"),
        ))
    })
}

fn describe(lang: Lang, outcome: Outcome, coverage: &CoverageView, fit: &TextFitView) -> Outcome {
    let fit_state = match (fit.supported, fit.settings.enabled()) {
        (false, _) => lang.tr("impossible pour ce jeu", "not possible for this game"),
        (true, true) => lang.tr("activé", "on"),
        (true, false) => lang.tr("désactivé", "off"),
    };
    let outcome = outcome.fields(vec![(
        lang.tr("Ajustement du texte", "Text fitting"),
        fit_state,
    )]);
    if coverage.categories.is_empty() {
        return outcome.line(
            Mark::Plain,
            lang.tr(
                "Aucune catégorie de textes en plus pour ce jeu.",
                "No extra category of texts for this game.",
            ),
        );
    }
    let rows = coverage
        .categories
        .iter()
        .map(|category| {
            let state = match (category.enabled, category.state) {
                (true, _) => lang.tr("activée", "on"),
                (false, CategoryState::Verified) => lang.tr("désactivée", "off"),
                (false, CategoryState::Linked) => lang.tr("désactivée, liée", "off, linked"),
                (false, CategoryState::Blocked) => lang.tr("impossible", "not possible"),
            };
            vec![
                category.key.clone(),
                category.title.clone(),
                lang.number(category.segment_count as i64),
                state,
            ]
        })
        .collect();
    outcome.table(
        vec![
            lang.tr("Catégorie", "Category"),
            lang.tr("Textes", "Texts"),
            lang.tr("Lignes", "Lines"),
            lang.tr("État", "State"),
        ],
        rows,
    )
}

/// The changes asked for, once each of them is known to be possible.
fn category_changes(
    lang: Lang,
    args: &OptionsArgs,
    coverage: &CoverageView,
) -> Result<Vec<CategoryChange>, CliError> {
    let usage = |code, message| CliError::new(exit::USAGE, code, message);
    let find = |key: &str| {
        coverage
            .categories
            .iter()
            .find(|category| category.key == key)
            .ok_or_else(|| {
                let known: Vec<&str> = coverage
                    .categories
                    .iter()
                    .map(|category| category.key.as_str())
                    .collect();
                usage(
                    "unknown_category",
                    lang.tr(
                        "Ce jeu n'a pas cette catégorie de textes.",
                        "This game does not have this category of texts.",
                    ),
                )
                .hint(lang.tr(
                    format!("Catégories : {}", known.join(", ")),
                    format!("Categories: {}", known.join(", ")),
                ))
                .details(json!({ "categories": known }))
            })
    };
    if args.enable.iter().any(|key| args.disable.contains(key)) {
        return Err(usage(
            "invalid_arguments",
            lang.tr(
                "La même catégorie est à la fois activée et désactivée.",
                "The same category is both enabled and disabled.",
            ),
        ));
    }
    let mut changes = Vec::new();
    for key in &args.enable {
        let category = find(key)?;
        match category.state {
            CategoryState::Blocked => {
                return Err(usage(
                    "category_blocked",
                    lang.tr(
                        format!("« {} » ne peut pas être activée.", category.title),
                        format!("\"{}\" cannot be enabled.", category.title),
                    ),
                )
                .hint(category.blocked_reason.clone().unwrap_or_default()))
            }
            CategoryState::Linked if !args.accept_consequences => {
                let consequences = category.consequences.join("\n");
                return Err(usage(
                    "consequences_not_accepted",
                    lang.tr(
                        format!("« {} » change d'autres données du jeu.", category.title),
                        format!("\"{}\" changes other data of the game.", category.title),
                    ),
                )
                .hint(lang.tr(
                    format!("{consequences}\nPour l'activer quand même : --accept-consequences"),
                    format!("{consequences}\nTo enable it anyway: --accept-consequences"),
                ))
                .details(json!({ "category": key, "consequences": category.consequences })));
            }
            _ => {}
        }
    }
    for key in &args.disable {
        find(key)?;
    }
    for (keys, enabled) in [(&args.enable, true), (&args.disable, false)] {
        changes.extend(keys.iter().map(|key| CategoryChange {
            category_key: key.clone(),
            enabled,
            accept_consequences: args.accept_consequences,
        }));
    }
    Ok(changes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::args::ProjectArg;
    use crate::engines::mv_mz::coverage::CategoryGroup;

    /// A linked category needs the plugin of a real game: checked here.
    #[test]
    fn a_linked_category_needs_its_consequences_accepted() {
        let coverage = CoverageView {
            supported: true,
            has_decisions: false,
            reconstructed: false,
            drifted_files: Vec::new(),
            plugins_unreadable: None,
            categories: vec![CategoryView {
                key: "system.skill_types".into(),
                title: "Skill type names".into(),
                group: CategoryGroup::System,
                state: CategoryState::Linked,
                enabled: false,
                decided: false,
                default_enabled: false,
                visible_in: String::new(),
                consequences: vec!["Rewrites note tags.".into()],
                constraints: Vec::new(),
                segment_count: 2,
                translated_count: 0,
                samples: Vec::new(),
                references: Vec::new(),
                reference_count: 1,
                blocked_reason: None,
            }],
            core_warnings: Vec::new(),
            not_covered: Vec::new(),
        };
        let mut args = OptionsArgs {
            project: ProjectArg {
                project: "p".into(),
            },
            text_fit: None,
            enable: vec!["system.skill_types".into()],
            disable: Vec::new(),
            accept_consequences: false,
        };

        let refused = category_changes(Lang::Fr, &args, &coverage).unwrap_err();
        assert_eq!(refused.code, "consequences_not_accepted");
        assert!(refused.hint.unwrap().contains("Rewrites note tags."));

        args.accept_consequences = true;
        let changes = category_changes(Lang::Fr, &args, &coverage).unwrap();
        assert!(changes[0].enabled && changes[0].accept_consequences);
    }
}
