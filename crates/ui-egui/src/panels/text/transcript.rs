//! Transcript search, selection and editing.

use craft::behavior::IconId;
use craft::behavior::fit::FitKeep;
use craft::keymap::CommandRef;
use craft::ui::bars::{Bar, BarItem, BarItems, BarKind};
use craft::ui::buttons::Button;
use craft::ui::contract::{Bind, Gap, Lazy, Pad, Props as _, Scroll, Show as _, ShowContainer as _};
use craft::ui::display::{Shade, Text};
use craft::ui::layout_components::{Row, Stack};
use craft::ui::notices::{NoticeAction, NoticeIcon};
use craft::ui::primitives::IconSpec;
use craft::ui::runtime::env::Env as UiEnv;
use craft::ui::style::{Span, SurfaceKind, TypeRole};
use craft::ui::text::{RunWord, TextField, WordRange, WordRun, WordState};
use filmcraft_time::{Tick, TimeDisplay, format_time};
use serde_json::{Value, json};

use crate::FilmcraftApp;
use crate::dock::PanelKind;

/// Whether speech generation is available, including a held availability value.
pub(crate) fn filmcraft_speech_available(app: &FilmcraftApp) -> bool {
    app.holds.speech_available.unwrap_or_else(|| app.session.transcriber.is_some() || filmcraft_engine::transcript::speech_available())
}

/// The transcript selection (`app.ui.transcript_sel`), dropped once another sequence or document is shown: its word
/// indices are the sequence's it was made in, and would pick other words of another.
pub(crate) fn selection(app: &mut FilmcraftApp) -> Option<(usize, usize)> {
    let now = (app.session.document_epoch, app.session.state.active_sequence);
    if app.ui.transcript_sel_of.is_some_and(|of| of != now) {
        app.ui.transcript_sel = None;
        app.ui.transcript_review.clear();
    }
    app.ui.transcript_sel_of = Some(now);
    app.ui.transcript_sel
}

/// The suggested edits under the toolbar, each to seek to, accept or reject.
fn review_list(app: &mut FilmcraftApp, ui: &mut egui::Ui) {
    if app.ui.transcript_review.is_empty() {
        return;
    }
    let rate = app.session.sequence_rate();
    let df = app.session.active_sequence().is_some_and(|seq| seq.settings.drop_frame);
    let time = |ticks: i64| format_time(Tick(ticks), rate, df, TimeDisplay::Timecode, 48_000);
    let mut accept = None;
    let mut reject = None;
    // The list scrolls in part of the panel, so a long review leaves the transcript in view.
    let room = ui.available_height() * 0.4;
    Stack::new().fill_width().room_height(room).show(ui, |ui, _| {
        Stack::new().fill_width().pad(Pad::Control).scroll(Scroll::vertical()).show(ui, |ui, _| {
            Text::new(tl!("Suggested edits — review each result before applying")).show(ui);
            for (index, suggestion) in app.ui.transcript_review.iter().enumerate() {
                let (start, end) = bounds(suggestion);
                let kind = suggestion["kind"].as_str().unwrap_or_default();
                let name = match kind {
                    "transcriptGap" => tl!("Gap"),
                    "filler" => tl!("Filler"),
                    _ => tl!("Repeated phrase"),
                };
                let text = suggestion["text"].as_str().map(|text| format!("  “{text}”")).unwrap_or_default();
                let key = |part: &str| format!("text.transcript.review.{index}.{part}");
                Row::new().fill_width().show(ui, |ui, _| {
                    if Button::new(tl!("Seek")).automation_key(key("seek")).show(ui).clicked() {
                        app.session.set_playhead(Tick(start));
                    }
                    // A repeated phrase is for review only: which take to cut is the editor's choice.
                    if matches!(kind, "transcriptGap" | "filler") && Button::new(tl!("Accept")).automation_key(key("accept")).show(ui).clicked() {
                        accept = Some(index);
                    }
                    if Button::new(tl!("Reject")).automation_key(key("reject")).show(ui).clicked() {
                        reject = Some(index);
                    }
                    Text::new(format!("{name}  {}–{}{text}", time(start), time(end))).automation_key(key("label")).show(ui);
                });
            }
        });
    });
    if let Some(index) = accept {
        let suggestion = app.ui.transcript_review[index].clone();
        let (start, end) = bounds(&suggestion);
        match app.session.execute("transcript.acceptReviewedEdit", json!({"kind": suggestion["kind"], "start": start, "end": end})) {
            Ok(_) => {
                app.ui.transcript_review.remove(index);
                shift_after_cut(&mut app.ui.transcript_review, start, end);
            }
            Err(error) => app.ui.status = error.to_string(),
        }
    } else if let Some(index) = reject {
        app.ui.transcript_review.remove(index);
    }
}

/// A suggestion's start and end, in sequence ticks.
fn bounds(suggestion: &Value) -> (i64, i64) {
    (suggestion["start"].as_i64().unwrap_or_default(), suggestion["end"].as_i64().unwrap_or_default())
}

/// Moves the suggestions after the ripple-deleted `start..end` with the cut, and drops those that overlapped it.
fn shift_after_cut(review: &mut Vec<Value>, start: i64, end: i64) {
    review.retain_mut(|suggestion| {
        let (from, to) = bounds(suggestion);
        if from >= end {
            suggestion["start"] = json!(from - (end - start));
            suggestion["end"] = json!(to - (end - start));
        }
        from >= end || to <= start
    });
}

/// Shows the transcript and its editing actions.
pub(super) fn show(app: &mut FilmcraftApp, ui: &mut egui::Ui, rect: egui::Rect) {
    let selected = selection(app);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).id_salt("text-transcript"));
    if app.session.active_sequence().is_none() {
        crate::panels::empty_state(tl!("Open a sequence to see its transcript")).show(&mut child);
        return;
    }
    // Transcribe without the speech model asked to download it (G19): the notice stands above the transcript, in place
    // of the invitation to transcribe while there is none
    if app.ui.speech_download.is_some() {
        Stack::new().pad(Pad::Regular).fill_width().show(&mut child, |ui, _| crate::panels::speech_model::show(app, ui));
        if app.transcript_cache.content(&app.session).words.is_empty() {
            return;
        }
    }
    let content = app.transcript_cache.content(&app.session);
    let words = &content.words;
    if words.is_empty() {
        let note = if filmcraft_speech_available(app) {
            tl!("Speech-to-text turns the dialogue into editable text.")
        } else {
            tl!("This build has no speech-to-text; import a transcript with transcript.set.")
        };
        let notice = crate::panels::empty_state(note)
            .icon(NoticeIcon::Custom(IconSpec::svg(IconId::new("captions"))))
            .title(tl!("Transcribe sequence"))
            .action(NoticeAction::command("transcript.generate").part("generate"))
            .automation_key("text.transcript");
        crate::panels::show_feature_empty_state(notice, &mut child);
        return;
    }
    let mut range = selected.filter(|(a, b)| *a < words.len() && *b < words.len()).map(|(anchor, end)| WordRange::new(anchor, end));
    let mut actions = Vec::new();
    Stack::new().fill().show(&mut child, |ui, _| {
        Bar::new(tl!("Transcript"), BarKind::Tool).show(ui, |ui, _| {
            // Select Find Box focuses the shown tab's search field by the Text panel's find key.
            let mut search = TextField::search(tl!("Search transcript"), Bind::bound(&mut app.ui.transcript_search))
                .placeholder(tl!("Search"))
                .automation_key("text.transcript.search");
            if let Some(key) = crate::panels::keyboard::find_key(PanelKind::Text) {
                search = search.doc_key(key);
            }
            search.show(ui);
            let params = range.as_ref().map_or_else(|| json!({}), |r| json!({"from": r.first(), "to": r.last()}));
            let items = [
                ("extract", "transcript.extract", true),
                ("lift", "transcript.lift", true),
                ("removeFillers", "transcript.removeFillers", false),
                ("createCaptions", "transcript.createCaptions", false),
            ]
            .into_iter()
            .map(|(part, command, needs_range)| {
                let command = CommandRef::with_params(command, if needs_range { params.clone() } else { json!({}) });
                // The selection actions stay on the strip beside the search field; the rest may move into "More".
                let keep = if needs_range { FitKeep::Pinned } else { FitKeep::Free };
                BarItem::new(command).keep(keep).automation_key(format!("text.transcript.{part}")).enabled(!needs_range || range.is_some())
            })
            .collect();
            BarItems::new(items).show(ui);
            if Button::new(tl!("Review edits")).automation_key("text.transcript.review").show(ui).clicked() {
                match app.session.execute("transcript.reviewEdits", json!({})) {
                    Ok(result) => {
                        app.ui.transcript_review = result["suggestions"].as_array().cloned().unwrap_or_default();
                        if app.ui.transcript_review.is_empty() {
                            app.ui.status = tl!("No suggested edits").into();
                        }
                    }
                    Err(error) => {
                        app.ui.transcript_review.clear();
                        app.ui.status = error.to_string();
                    }
                }
            }
        });
        review_list(app, ui);
        let highlights = app.transcript_cache.highlights(&app.ui.transcript_search);
        let current = filmcraft_edit::transcript::word_at(words, app.session.playhead());
        let rate = app.session.sequence_rate();
        let df = app.session.active_sequence().is_some_and(|seq| seq.settings.drop_frame);
        // The words sit in a sunken well under the toolbar, as production set them apart from the panel.
        Stack::new().fill().surface(SurfaceKind::Sunken).pad(Pad::Control).gap(Gap::Item).scroll(Scroll::vertical()).show(ui, |ui, _| {
            // A paragraph out of view does not run: it keeps the size of its last run, and a paragraph never shown takes
            // an upper estimate from its type roles' line heights and its word count.
            let (heading_line, body_line, body_size) = {
                let type_env = UiEnv::of(ui);
                let type_tokens = &type_env.tokens.typography;
                (type_tokens.get(TypeRole::Caption).line_height, type_tokens.get(TypeRole::Body).line_height, type_tokens.get(TypeRole::Body).size)
            };
            for (pi, paragraph) in content.paragraphs.iter().enumerate() {
                let characters: usize = paragraph.clone().map(|i| words[i].text.chars().count() + 1).sum();
                let lines = (characters as f32 * body_size / ui.available_width().max(body_size)).ceil().max(1.0);
                Lazy::new(pi, heading_line + lines * body_line).show(ui, |ui| {
                    let first = &words[paragraph.start];
                    let heading = format!(
                        "{}  {}",
                        first.speaker.as_deref().unwrap_or(tl!("Speaker")),
                        format_time(first.start, rate, df, TimeDisplay::Timecode, 48_000)
                    );
                    // The speaker line reads muted, not bold, as production drew it.
                    Text::styled(vec![Span::new(heading)])
                        .role(TypeRole::Caption)
                        .shade(Shade::Muted)
                        .automation_key(format!("text.transcript.paragraph.{pi}.heading"))
                        .show(ui);
                    let run: Vec<_> = paragraph
                        .clone()
                        .map(|i| RunWord {
                            key: i,
                            text: words[i].text.clone(),
                            state: if highlights.get(i).copied().unwrap_or(false) { WordState::Match } else { WordState::Normal },
                        })
                        .collect();
                    let out = WordRun::new(tl!("Transcript words"), &run, Bind::bound(&mut range))
                        .current(current)
                        .automation_key(format!("text.transcript.paragraph.{pi}"))
                        // production's word keys, by the word's place in the whole transcript
                        .word_keys("text.transcript.word")
                        .show(ui);
                    match out.edit.value() {
                        Some(Some(picked)) => {
                            app.ui.transcript_sel = Some((picked.anchor, picked.end));
                            actions.push(("transcript.select".into(), json!({"from": picked.first(), "to": picked.last()})));
                        }
                        // The run cleared its range (a click off the words, or Escape): Extract and Lift go with it.
                        Some(None) => app.ui.transcript_sel = None,
                        None => {}
                    }
                });
            }
        });
    });
    super::run(app, ui, actions);
}
