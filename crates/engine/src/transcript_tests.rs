use std::sync::Arc;

use serde_json::json;

use crate::Session;
use filmcraft_project::{ItemId, Transcript, Word};
use filmcraft_speech::FixedTranscriber;
use filmcraft_time::Tick;

/// The demo project with a fake transcriber whose transcript fits the first A1 clip's media:
/// "Hello um world." (Speaker 1), a 1.2 s pause, "Second speaker here." (Speaker 2).
fn session() -> (Session, ItemId, Tick) {
    let mut s = Session::default();
    s.execute("file.openDemoProject", json!({})).unwrap();
    let q = s.active_sequence().unwrap();
    let a = &q.audio_tracks[0].items[0];
    let (item, sin) = (a.item, a.source_in);
    let sec = |x: f64| sin + Tick::from_seconds_f64(x);
    let mut t = Transcript { language: "en".into(), ..Default::default() };
    for (text, a, b, sp) in
        [("Hello", 0.2, 0.5, 0), ("um", 0.6, 0.9, 0), ("world.", 1.0, 1.4, 0), ("Second", 2.6, 3.0, 1), ("speaker", 3.0, 3.5, 1), ("here.", 3.5, 4.0, 1)]
    {
        let mut w = Word::new(text, sec(a), sec(b));
        w.speaker = Some(sp);
        t.words.push(w);
    }
    t.normalize();
    s.transcriber = Some(Arc::new(FixedTranscriber { transcript: t, id: "fixed".into() }));
    let start = a_start(&s);
    (s, item, start)
}

fn a_start(s: &Session) -> Tick {
    s.active_sequence().unwrap().audio_tracks[0].items[0].start
}

fn words(s: &mut Session) -> Vec<String> {
    let r = s.execute("transcript.inspect", json!({})).unwrap();
    r["words"].as_array().unwrap().iter().map(|w| w["text"].as_str().unwrap().to_string()).collect()
}

#[test]
fn generate_inspect_search_and_rename() {
    let (mut s, item, start) = session();
    assert!(s.execute("transcript.select", json!({"from": 0})).is_err(), "disabled before transcribing");
    let r = s.execute("transcript.generate", json!({"items": [item.0]})).unwrap();
    assert_eq!(r["items"][0]["words"], 6, "{r}");
    assert_eq!(r["items"][0]["source"], "fixed");
    assert_eq!(s.project.transcripts[&item].words.len(), 6);

    let r = s.execute("transcript.inspect", json!({})).unwrap();
    assert_eq!(words(&mut s), ["Hello", "um", "world.", "Second", "speaker", "here."]);
    assert_eq!(r["words"][0]["start"].as_i64().unwrap(), (start + Tick::from_seconds_f64(0.2)).0, "mapped to sequence time");
    assert_eq!(r["paragraphs"].as_array().unwrap().len(), 2, "speaker change splits paragraphs: {}", r["paragraphs"]);
    assert_eq!(r["speakers"], json!(["Speaker 1", "Speaker 2"]));

    let r = s.execute("transcript.search", json!({"query": "second spea"})).unwrap();
    assert_eq!(r["matches"], json!([{"from": 3, "to": 4, "start": r["matches"][0]["start"], "end": r["matches"][0]["end"]}]));

    s.execute("transcript.renameSpeaker", json!({"speaker": "Speaker 2", "name": "Ann"})).unwrap();
    let r = s.execute("transcript.inspect", json!({})).unwrap();
    assert_eq!(r["words"][3]["speaker"], "Ann");
    s.execute("edit.undo", json!({})).unwrap();
    assert_eq!(s.project.transcripts[&item].speakers[1].name, "Speaker 2");
    s.execute("transcript.renameSpeaker", json!({"speaker": 0, "item": item.0, "name": "Bo"})).unwrap();
    assert_eq!(s.project.transcripts[&item].speakers[0].name, "Bo");
    assert!(s.execute("transcript.renameSpeaker", json!({"speaker": "Nobody", "name": "X"})).is_err());

    // transcribing is one undo step
    s.execute("edit.undo", json!({})).unwrap();
    s.execute("edit.undo", json!({})).unwrap();
    assert!(s.project.transcripts.is_empty());
}

#[test]
fn suggest_broll_is_read_only_and_reports_only_available_media() {
    let (mut s, item, _) = session();
    let sin = s.active_sequence().unwrap().audio_tracks[0].items[0].source_in;
    let mut t = Transcript { language: "en".into(), ..Default::default() };
    t.words.push(Word::new("travel", sin + Tick::from_seconds_f64(0.2), sin + Tick::from_seconds_f64(0.5)));
    t.words.push(Word::new("hello", sin + Tick::from_seconds_f64(0.6), sin + Tick::from_seconds_f64(0.9)));
    s.execute("transcript.set", json!({"item":item.0,"transcript":t})).unwrap();
    let before = s.project.clone();
    let undo = s.history.undo.len();
    let playhead = s.playhead();
    let r = s.execute("transcript.suggestBroll", json!({})).unwrap();
    assert_eq!(r["reviewOnly"], true);
    assert_eq!(r["autoCut"], false);
    let inventory = r["availableMedia"].as_array().unwrap();
    assert!(!inventory.is_empty());
    let suggestions = r["suggestions"].as_array().unwrap();
    assert_eq!(suggestions.len(), 1);
    assert_eq!(suggestions[0]["cue"], "travel");
    assert!(suggestions[0].get("availableMedia").is_none(), "do not replicate or imply matched inventory");
    for m in inventory {
        let id = ItemId(m["item"].as_u64().unwrap());
        let media = s.project.items[&id].as_media().unwrap();
        assert!(media.info.has_video() && !media.offline);
    }
    assert_eq!(*s.project, *before);
    assert_eq!(s.history.undo.len(), undo);
    assert_eq!(s.playhead(), playhead);
}
#[test]
fn select_extract_and_lift_by_words() {
    let (mut s, item, _) = session();
    s.execute("transcript.generate", json!({"items": [item.0]})).unwrap();
    let rate = s.sequence_rate();
    let before = s.active_sequence().unwrap().duration();

    let r = s.execute("transcript.select", json!({"from": 3, "to": 5})).unwrap();
    let (a, b) = (Tick(r["start"].as_i64().unwrap()), Tick(r["end"].as_i64().unwrap()));
    let q = s.active_sequence().unwrap();
    assert_eq!(q.mark_in, Some(a));
    assert_eq!(q.mark_out, Some(b - rate.frame_duration()), "Out is the last frame inside");
    assert_eq!(rate.snap(a), a, "frame aligned");
    assert_eq!(s.playhead(), a);

    // Extract "um": the sequence gets shorter by the word's frames and the word is gone
    let r = s.execute("transcript.extract", json!({"from": 1})).unwrap();
    let cut = Tick(r["end"].as_i64().unwrap()) - Tick(r["start"].as_i64().unwrap());
    assert!(cut > Tick::ZERO);
    assert_eq!(s.active_sequence().unwrap().duration(), before - cut);
    assert!(!words(&mut s).contains(&"um".to_string()), "{:?}", words(&mut s));
    s.active_sequence().unwrap().check().unwrap();
    s.execute("edit.undo", json!({})).unwrap();
    assert_eq!(s.active_sequence().unwrap().duration(), before);

    // Lift leaves a gap: same duration, word gone
    s.execute("transcript.lift", json!({"from": 1, "to": 1})).unwrap();
    assert_eq!(s.active_sequence().unwrap().duration(), before);
    assert_eq!(words(&mut s), ["Hello", "world.", "Second", "speaker", "here."]);
    assert!(s.execute("transcript.extract", json!({"from": 99})).is_err());
}

#[test]
fn remove_fillers_pauses_and_create_captions() {
    let (mut s, item, _) = session();
    s.execute("transcript.generate", json!({"items": [item.0]})).unwrap();
    let before = s.active_sequence().unwrap().duration();
    let r = s.execute("transcript.removeFillers", json!({})).unwrap();
    assert_eq!(r["removed"], 1, "{r}");
    assert!(!words(&mut s).contains(&"um".to_string()));
    let r = s.execute("transcript.removePauses", json!({"minSeconds": 1.0, "keepSeconds": 0.1})).unwrap();
    assert_eq!(r["removed"], 1, "{r}");
    let after = s.active_sequence().unwrap().duration();
    assert!(after < before - Tick::from_seconds_f64(1.0), "the pause and the filler are gone");
    assert_eq!(words(&mut s).len(), 5);
    s.active_sequence().unwrap().check().unwrap();

    let r = s.execute("transcript.createCaptions", json!({"maxChars": 32})).unwrap();
    assert_eq!(r["captions"], 2, "one caption per speaker: {r}");
    let q = s.active_sequence().unwrap();
    let tr = &q.caption_tracks[0];
    assert_eq!(tr.captions[0].text, "Hello world.");
    assert_eq!(tr.captions[1].speaker.as_deref(), Some("Speaker 2"));
    q.check().unwrap();
}

#[test]
fn set_delete_and_models() {
    let (mut s, item, _) = session();
    let t = json!({"language": "en", "words": [
        {"text": "b", "start": 2000, "end": 3000, "speaker": 1},
        {"text": "a", "start": 0, "end": 1000},
    ]});
    let r = s.execute("transcript.set", json!({"item": item.0, "transcript": t})).unwrap();
    assert_eq!(r["words"], 2);
    let tr = &s.project.transcripts[&item];
    assert_eq!(tr.words[0].text, "a", "normalized: sorted");
    assert_eq!(tr.speakers.len(), 2, "missing speaker labels added");
    assert_eq!(tr.source, "imported");
    assert!(s.execute("transcript.set", json!({"item": 999_999, "transcript": {}})).is_err());
    assert!(s.execute("transcript.set", json!({"item": item.0, "transcript": {"words": 3}})).is_err());

    // survives save/load
    let bytes = filmcraft_format::encode(&s.project, true);
    let back = filmcraft_format::decode(&bytes).unwrap();
    assert_eq!(back.project.transcripts[&item].words.len(), 2);

    s.execute("transcript.delete", json!({"items": [item.0]})).unwrap();
    assert!(s.project.transcripts.is_empty());
    assert!(s.execute("transcript.delete", json!({})).is_err());

    let m = s.execute("transcript.models", json!({})).unwrap();
    assert_eq!(m["available"], filmcraft_speech::available());
    assert!(m["models"].as_array().unwrap().iter().any(|x| x["id"] == "whisper-base"));
}

#[test]
fn generate_without_a_transcriber() {
    let (mut s, item, _) = session();
    s.transcriber = None;
    let e = s.execute("transcript.generate", json!({"items": [item.0], "model": "nope"})).unwrap_err().to_string();
    // a build without speech-to-text says that first: the command is disabled (#97)
    let why = if filmcraft_speech::available() { "unknown speech model" } else { "not available in this build" };
    assert!(e.contains(why), "{e}");
    if !filmcraft_speech::available() {
        assert!(!s.is_enabled("sequence.transcribe"), "Transcribe Sequence follows transcript.generate");
        let e = s.execute("transcript.generate", json!({"items": [item.0]})).unwrap_err().to_string();
        assert!(e.contains("whisper") && e.contains("not available"), "{e}");
        #[cfg(not(feature = "speech-download"))]
        assert!(s.execute("transcript.downloadModel", json!({})).unwrap_err().to_string().contains("not available"));
    }
    // defaults to the media of the open sequence's audio clips
    s.transcriber = Some(Arc::new(FixedTranscriber { transcript: Transcript::default(), id: "empty".into() }));
    assert!(s.is_enabled("sequence.transcribe"), "an installed recogniser enables Transcribe Sequence");
    let r = s.execute("transcript.generate", json!({})).unwrap();
    assert!(r["items"].as_array().unwrap().len() >= 2, "{r}");
}

#[test]
fn publishing_exports_follow_edited_timeline_without_mutating_project() {
    let (mut s, item, _) = session();
    s.execute("transcript.generate", json!({"items":[item.0]})).unwrap();
    let before = s.project.clone();
    let undo = s.history.undo.len();
    let dir = tempfile::tempdir().unwrap();
    let text = dir.path().join("English.txt");
    let structured = dir.path().join("English.json");
    s.execute("transcript.exportText", json!({"path":text})).unwrap();
    s.execute("transcript.exportJson", json!({"path":structured})).unwrap();
    let readable = std::fs::read_to_string(text).unwrap();
    assert!(readable.contains("Hello um world."));
    assert!(readable.contains("Second speaker here."));
    let exported: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(structured).unwrap()).unwrap();
    let inspected = s.execute("transcript.inspect", json!({})).unwrap();
    assert_eq!(exported["words"], inspected["words"]);
    assert_eq!(exported["timeBasis"], "sequenceElapsed");
    assert_eq!(*s.project, *before);
    assert_eq!(s.history.undo.len(), undo);
    assert!(s.execute("transcript.exportText", json!({"path":" "})).is_err());
}

#[test]
fn review_edits_is_nondestructive_and_validates_parameters() {
    let (mut s, item, _) = session();
    assert!(s.execute("transcript.reviewEdits", json!({})).is_err());
    s.execute("transcript.generate", json!({"items":[item.0]})).unwrap();
    let before = s.project.clone();
    let undo = s.history.undo.len();
    let playhead = s.playhead();
    let result = s.execute("transcript.reviewEdits", json!({"minSeconds":1.0})).unwrap();
    let suggestions = result["suggestions"].as_array().unwrap();
    assert!(suggestions.iter().any(|v| v["kind"] == "transcriptGap"));
    assert!(suggestions.iter().any(|v| v["kind"] == "filler" && v["text"] == "um"));
    assert!(suggestions.iter().all(|v| v["end"].as_i64().unwrap() > v["start"].as_i64().unwrap()));
    assert!(s.execute("transcript.reviewEdits", json!({"minSeconds":-1})).is_err());
    assert!(s.execute("transcript.reviewEdits", json!({"keepSeconds":"bad"})).is_err());
    assert_eq!(*s.project, *before);
    assert_eq!(s.history.undo.len(), undo);
    assert_eq!(s.playhead(), playhead);
}

#[test]
fn review_edits_flags_repeated_phrases_with_context_without_mutating() {
    let (mut s, item, _) = session();
    let sin = s.active_sequence().unwrap().audio_tracks[0].items[0].source_in;
    let mut t = Transcript { language: "en".into(), ..Default::default() };
    for (text, a, b) in [("Before", 0.1, 0.3), ("we", 0.4, 0.6), ("ship", 0.7, 1.0), ("we", 1.4, 1.6), ("ship", 1.7, 2.0), ("After", 2.1, 2.3)] {
        let mut w = Word::new(text, sin + Tick::from_seconds_f64(a), sin + Tick::from_seconds_f64(b));
        w.speaker = Some(0);
        t.words.push(w);
    }
    t.normalize();
    s.execute("transcript.set", json!({"item":item.0,"transcript":t})).unwrap();
    let before = s.project.clone();
    let r = s.execute("transcript.reviewEdits", json!({})).unwrap();
    let hit = r["suggestions"].as_array().unwrap().iter().find(|v| v["kind"] == "repeatedPhrase").expect("repeated phrase");
    assert_eq!(hit["text"], "we ship");
    assert_eq!(hit["occurrences"].as_array().unwrap().len(), 2);
    assert_eq!(hit["context"]["from"], 0);
    assert_eq!(hit["context"]["to"], 5);
    assert_eq!(*s.project, *before);
}
