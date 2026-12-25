use super::*;
use crate::core::terminology::types::Enforcement;

/// A project of dialogues and names, and a glossary.
struct Game {
    db: SqlitePool,
    _file: NamedTempFile,
    lines: Vec<(String, String)>,
}

impl Game {
    /// `(id, kind, source)` for each line.
    async fn new(lines: &[(&str, &str, &str)]) -> Self {
        let (db, _file) = test_db().await;
        for sql in [
            "INSERT INTO projects (id, name, engine, game_path, source_language, target_language) \
             VALUES ('p', 'Game', 'mv_mz', '/tmp', 'ja', 'en')",
            "INSERT INTO source_files (id, project_id, file_name, file_path, file_type) \
             VALUES ('f', 'p', 'Map001.json', '/tmp/Map001.json', 'map')",
        ] {
            sqlx::query(sql).execute(&db).await.unwrap();
        }
        for (index, (id, kind, source)) in lines.iter().enumerate() {
            sqlx::query(
                "INSERT INTO segments \
                 (id, source_file_id, json_key, source_text, segment_kind, scene_id, sequence_index) \
                 VALUES (?1, 'f', '/' || ?1, ?2, ?3, 'scene-' || ?1, ?4)",
            )
            .bind(id)
            .bind(source)
            .bind(kind)
            .bind(index as i64)
            .execute(&db)
            .await
            .unwrap();
        }
        let lines = lines
            .iter()
            .map(|(id, _, source)| (id.to_string(), source.to_string()))
            .collect();
        Self { db, _file, lines }
    }

    /// A proper noun, in every line that holds it.
    async fn name(&self, source: &str, target: &str, enforcement: &str) {
        sqlx::query(
            "INSERT INTO terminology_entries (\
                id, source_language, canonical_text, normalized_text, part_of_speech, \
                semantic_type, sense_key, status, origin, confidence\
             ) VALUES (?1, 'ja', ?1, ?1, 'proper_noun', 'character', '', 'active', 'manual', 1.0)",
        )
        .bind(source)
        .execute(&self.db)
        .await
        .unwrap();
        for (id, text) in &self.lines {
            if text.contains(source) {
                sqlx::query(
                    "INSERT INTO terminology_occurrences (entry_id, project_id, segment_id, \
                     surface_text, engine_kind, occurrence_count) \
                     VALUES (?1, 'p', ?2, ?1, 'dialogue', 1)",
                )
                .bind(source)
                .bind(id)
                .execute(&self.db)
                .await
                .unwrap();
            }
        }
        sqlx::query(
            "INSERT INTO terminology_translations (\
                id, entry_id, target_language, target_text, enforcement, confidence\
             ) VALUES ('t-' || ?1, ?1, 'en', ?2, ?3, 1.0)",
        )
        .bind(source)
        .bind(target)
        .bind(enforcement)
        .execute(&self.db)
        .await
        .unwrap();
    }

    async fn write(&self, id: &str, target: &str) {
        sqlx::query("UPDATE segments SET target_text = ?, status = 'translated' WHERE id = ?")
            .bind(target)
            .bind(id)
            .execute(&self.db)
            .await
            .unwrap();
    }

    async fn run(&self, provider: &MockProvider) -> Vec<TranslationResult> {
        let lines = self.lines.clone();
        run_inner(
            lines,
            provider,
            ctx(),
            &self.db,
            None,
            None,
            None,
            |_, _| {},
        )
        .await
        .unwrap()
    }

    /// Translate again the lines without the name `source`.
    async fn rerun(&self, source: &str, provider: &MockProvider) -> Vec<TranslationResult> {
        let outdated = crate::core::terminology::renamed::outdated_lines(&self.db, "p", source)
            .await
            .unwrap()
            .lines;
        let lines = outdated
            .iter()
            .map(|line| (line.id.clone(), line.source.clone()))
            .collect();
        let current = outdated
            .into_iter()
            .map(|line| (line.id, line.target))
            .collect();
        let events = RecordedEvents::default();
        rerun(
            lines,
            &current,
            provider,
            ctx(),
            &self.db,
            &events,
            None,
            None,
            &AtomicBool::new(false),
        )
        .await
        .unwrap()
        .results
    }

    async fn target(&self, id: &str) -> String {
        segment_state(&self.db, id).await.0
    }
}

fn answers(texts: &[&str]) -> MockProvider {
    MockProvider::new(
        texts
            .iter()
            .map(|text| Ok(vec![text.to_string()]))
            .collect(),
    )
}

const HIT: (&str, &str, &str) = ("hit", "dialogue", "リンが来た");

#[tokio::test]
async fn a_line_that_is_a_name_takes_its_translation_without_a_request() {
    let game = Game::new(&[("name", "speaker", " リン "), ("talk", "dialogue", "リン")]).await;
    game.name("リン", "Rin", "preferred").await;
    let provider = answers(&[]);
    let results = game.run(&provider).await;
    assert_eq!(provider.calls(), 0);
    assert!(results
        .iter()
        .all(|result| result.from_tm && !result.failed));
    assert_eq!(game.target("name").await, "Rin");
    assert_eq!(game.target("talk").await, "Rin");
}

#[tokio::test]
async fn an_informative_name_or_one_that_breaks_the_line_is_asked_to_the_model() {
    for (source, target, enforcement) in [
        ("リン", "Rin", "contextual"),
        // Without the code of the line.
        (r"\V[1]リン", "Rin", "preferred"),
        // An unknown mark.
        ("リン", "Rin ⟦ph_7⟧", "preferred"),
    ] {
        let game = Game::new(&[("name", "dialogue", source)]).await;
        game.name(source, target, enforcement).await;
        let provider = MockProvider::new(
            (0..4)
                .map(|_| {
                    Ok(vec![source
                        .replace(r"\V[1]リン", "⟦ph_0⟧Lynn")
                        .replace("リン", "Lynn")])
                })
                .collect(),
        );
        game.run(&provider).await;
        assert!(provider.calls() > 0, "{source} {target} {enforcement}");
        assert!(game.target("name").await.ends_with("Lynn"), "{source}");
    }
}

#[tokio::test]
async fn a_name_corrected_by_hand_comes_before_the_glossary() {
    let game = Game::new(&[("done", "speaker", "リン"), ("left", "speaker", "リン")]).await;
    game.name("リン", "Lynn", "preferred").await;
    game.write("done", "Rin").await;
    let left = vec![game.lines[1].clone()];
    let run = |lines| run_inner(lines, &DEAF, ctx(), &game.db, None, None, None, |_, _| {});

    // Written by the model: the glossary wins.
    run(left.clone()).await.unwrap();
    assert_eq!(game.target("left").await, "Lynn");

    tm::insert("リン", "Rin", "mv_mz", "ja-en", &game.db)
        .await
        .unwrap();
    run(left).await.unwrap();
    assert_eq!(game.target("left").await, "Rin");
}

/// A model that must not be asked.
struct Deaf;
static DEAF: Deaf = Deaf;

impl LlmProvider for Deaf {
    async fn translate(
        &self,
        _: Vec<String>,
        _: TranslationContext,
    ) -> Result<Vec<String>, LlmError> {
        panic!("asked");
    }
    async fn health_check(&self) -> Result<(), LlmError> {
        Ok(())
    }
    async fn chat(&self, _: &str, _: &str) -> Result<String, LlmError> {
        panic!("asked");
    }
}

#[tokio::test]
async fn a_line_without_its_name_is_asked_once_more() {
    let game = Game::new(&[HIT]).await;
    game.name("リン", "Rin", "preferred").await;
    let provider = answers(&["Lynn has come", "Rin has come"]);
    let results = game.run(&provider).await;
    assert_eq!(provider.calls(), 2);
    assert_eq!(game.target("hit").await, "Rin has come");
    assert!(!results[0].needs_review);
    let hints = provider.last_context().terminology_hints;
    assert_eq!(hints[0].enforcement, Enforcement::Required);
    assert_eq!(
        provider.contexts()[0].terminology_hints[0].enforcement,
        Enforcement::Preferred
    );
}

/// Defence stat / Defense Power: the first answer stays, whatever the second.
#[tokio::test]
async fn an_answer_that_is_not_better_is_not_kept() {
    for second in [
        "Defense Power went up!",
        "防御力 Defense stat",
        "",
        "Power up!",
    ] {
        let game = Game::new(&[("up", "dialogue", "防御力が上がった！")]).await;
        game.name("防御力", "Defense stat", "preferred").await;
        let provider = answers(&["Defense Power rose!", second]);
        let results = game.run(&provider).await;
        assert_eq!(provider.calls(), 2, "{second}");
        assert_eq!(game.target("up").await, "Defense Power rose!", "{second}");
        // Pointed out as before, but nothing fails.
        assert!(!results[0].needs_review && !results[0].failed, "{second}");
    }
}

#[tokio::test]
async fn a_failed_second_request_keeps_the_first_answer() {
    let game = Game::new(&[HIT]).await;
    game.name("リン", "Rin", "preferred").await;
    let provider = MockProvider::new(vec![
        Ok(vec!["Lynn has come".to_string()]),
        Err(LlmError::GatewayTimeout),
    ]);
    let results = game.run(&provider).await;
    assert_eq!(provider.calls(), 2);
    assert_eq!(game.target("hit").await, "Lynn has come");
    assert!(!results[0].failed);
}

/// The cost: one request at most for each line, and none without a reason.
#[tokio::test]
async fn only_the_lines_without_their_name_are_asked_again() {
    let game = Game::new(&[
        ("a", "dialogue", "リンが来た"),
        ("b", "dialogue", "リンが笑った"),
        ("c", "dialogue", "雨が降る"),
    ])
    .await;
    game.name("リン", "Rin", "preferred").await;
    let provider = MockProvider::new(vec![
        Ok(vec![
            "Lynn has come".to_string(),
            "Rin laughed".to_string(),
            "It is raining".to_string(),
        ]),
        Ok(vec!["Lynn is here".to_string()]),
    ]);
    game.run(&provider).await;
    assert_eq!(provider.calls(), 2);

    let game = Game::new(&[HIT]).await;
    game.name("リン", "Rin", "contextual").await;
    let provider = answers(&["Lynn has come"]);
    game.run(&provider).await;
    assert_eq!(provider.calls(), 1);
}

#[tokio::test]
async fn a_renamed_line_only_changes_for_a_better_one() {
    let game = Game::new(&[HIT]).await;
    game.write("hit", "Lynn has come").await;
    game.name("リン", "Rin", "preferred").await;

    let provider = answers(&["Lynn is here", "Lynn came"]);
    let results = game.rerun("リン", &provider).await;
    assert!(results[0].failed);
    assert_eq!(game.target("hit").await, "Lynn has come");

    let refused = MockProvider::new(
        (0..8)
            .map(|_| Err(LlmError::ResponseFormat("x".into())))
            .collect(),
    );
    let results = game.rerun("リン", &refused).await;
    assert!(results[0].failed);
    assert_eq!(game.target("hit").await, "Lynn has come");

    let results = game.rerun("リン", &answers(&["Rin has come"])).await;
    assert!(!results[0].failed);
    assert_eq!(game.target("hit").await, "Rin has come");
    assert!(game.rerun("リン", &answers(&[])).await.is_empty());
}

/// Two lines with the same name: one is not a source for the other while
/// both have the old translation.
#[tokio::test]
async fn renamed_names_do_not_copy_the_old_translation() {
    let game = Game::new(&[("a", "speaker", "騎士リン"), ("b", "speaker", "騎士リン")]).await;
    game.write("a", "Lynn the Knight").await;
    game.write("b", "Lynn the Knight").await;
    game.name("リン", "Rin", "preferred").await;
    let provider = answers(&["Rin the Knight"]);
    game.rerun("リン", &provider).await;
    assert_eq!(provider.calls(), 1);
    assert_eq!(game.target("a").await, "Rin the Knight");
    assert_eq!(game.target("b").await, "Rin the Knight");
}

#[tokio::test]
async fn a_correction_made_during_the_run_is_kept() {
    let game = Game::new(&[HIT]).await;
    game.write("hit", "Lynn has come").await;
    let chosen = HashMap::from([("hit".to_string(), "Lynn has come".to_string())]);
    game.write("hit", "Here comes Lynn").await;
    let mut results = vec![TranslationResult {
        id: "hit".into(),
        translated_text: "Rin has come".into(),
        needs_review: false,
        qa_score: 100,
        from_tm: false,
        failed: false,
        qa_errors: vec![],
    }];
    persist_batch_results(&game.db, &mut results, &[], Some(&chosen))
        .await
        .unwrap();
    assert!(results[0].failed);
    assert_eq!(game.target("hit").await, "Here comes Lynn");
}

#[tokio::test]
async fn lines_that_a_person_may_have_written_are_protected() {
    let game = Game::new(&[
        ("model", "dialogue", "リンが来た"),
        ("hand", "dialogue", "リンが笑った"),
        ("read", "dialogue", "リンが寝た"),
        ("good", "dialogue", "リンが走る"),
        ("left", "dialogue", "リンが歩く"),
    ])
    .await;
    game.name("リン", "Rin", "preferred").await;
    for (id, target) in [
        ("model", "Lynn has come"),
        ("hand", "Lynn laughed"),
        ("read", "Lynn slept"),
        ("good", "RIN runs"),
    ] {
        game.write(id, target).await;
    }
    // Whatever the memory says: the line was written by a person once.
    tm::insert("リンが笑った", "Lynn smiled", "mv_mz", "ja-en", &game.db)
        .await
        .unwrap();
    sqlx::query("UPDATE segments SET status = 'reviewed' WHERE id = 'read'")
        .execute(&game.db)
        .await
        .unwrap();
    let outdated = crate::core::terminology::renamed::outdated_lines(&game.db, "p", "リン")
        .await
        .unwrap();
    let ids: Vec<_> = outdated.lines.iter().map(|line| line.id.as_str()).collect();
    assert_eq!(ids, ["model"]);
    assert_eq!(outdated.protected, 2);
}
