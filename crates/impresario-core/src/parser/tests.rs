//! Parser and scanner unit tests: grammar coverage, recovery and spans.
//!
//! The large negative-case matrix lives in `tests/negative_cases.rs`; this
//! module covers the happy paths and the fine grammar details (type/append/
//! clear, defaults, spans, recovery).

use std::path::Path;

use super::{parse_play, parse_scene, parse_theatre, ParseOutcome};
use crate::ast::{
    ActionVerb, AppOp, Check, CheckCondition, Direction, PlayFile, SceneFile, StageItem, Step,
    StepKind, SystemAction, TheatreFile,
};
use crate::diag::{Code, Diagnostics};
use crate::keys::RemoteKey;
use crate::platforms::{Platform, ScenePlatforms};

fn codes(diagnostics: &Diagnostics) -> Vec<&'static str> {
    diagnostics.iter().map(|d| d.code.as_str()).collect()
}

fn scene_outcome(source: &str) -> ParseOutcome<SceneFile> {
    parse_scene(source, Path::new("test.scene"))
}

fn play_outcome(source: &str) -> ParseOutcome<PlayFile> {
    parse_play(source, Path::new("test.play"))
}

fn scene_ok(source: &str) -> SceneFile {
    let outcome = scene_outcome(source);
    assert!(
        !outcome.diagnostics.has_errors(),
        "unexpected diagnostics: {:?}",
        outcome.diagnostics
    );
    outcome.ast.expect("scene AST")
}

fn theatre_ok(source: &str) -> TheatreFile {
    let outcome = parse_theatre(source, Path::new("test.theatre"));
    assert!(
        !outcome.diagnostics.has_errors(),
        "unexpected diagnostics: {:?}",
        outcome.diagnostics
    );
    outcome.ast.expect("theatre AST")
}

fn play_ok(source: &str) -> PlayFile {
    let outcome = play_outcome(source);
    assert!(
        !outcome.diagnostics.has_errors(),
        "unexpected diagnostics: {:?}",
        outcome.diagnostics
    );
    outcome.ast.expect("play AST")
}

fn action(step: &Step) -> &ActionVerb {
    match step.kind() {
        StepKind::Action(action) => &action.verb,
        StepKind::Check(_) => panic!("step is a check, not an action"),
    }
}

fn check(step: &Step) -> &Check {
    match step.kind() {
        StepKind::Check(check) => check,
        StepKind::Action(_) => panic!("step is an action, not a check"),
    }
}

/// Wrap `Action:`/`Check:` lines into a minimal well-formed theatre stage.
fn theatre_with_steps(step_lines: &[&str]) -> String {
    let mut out = String::from("Theatre: T\n\nStage: S\n    Scene: Screen\n");
    for line in step_lines {
        out.push_str("        ");
        out.push_str(line);
        out.push('\n');
    }
    out
}

fn theatre_outcome(source: &str) -> ParseOutcome<TheatreFile> {
    parse_theatre(source, Path::new("test.theatre"))
}

fn theatre_steps(theatre: &TheatreFile) -> Vec<&Step> {
    theatre
        .stages
        .iter()
        .flat_map(|stage| stage.items.iter())
        .filter_map(|item| match item {
            StageItem::Scene(block) => Some(block.steps.iter()),
            StageItem::Perform(_) => None,
        })
        .flatten()
        .collect()
}

const LOGIN_SCENE: &str = "\
Scene: LoginScreen
Platforms: cross-platform

| Piece         | web        | android         | index |
|---------------|------------|-----------------|-------|
| LoginTitle    | h1.title   | id:login_title  |       |
| UsernameInput | #username  | -               | 2     |
";

const LOGIN_PLAY: &str = "\
Play: User Authentication Feature
Description: Validating secure user entry across platforms.
Var: USER = 'test_user_impresario'

Act: Successful Login Flow
Tags: smoke, auth
Platforms: android, ios, webos
    Perform: NavigateAndLogin
    Perform: VerifyOutcome
";

// ---------------------------------------------------------------------------
// Scene files
// ---------------------------------------------------------------------------

#[test]
fn scene_header_and_pieces_parse_clean() {
    let scene = scene_ok(LOGIN_SCENE);
    assert_eq!(scene.name, "LoginScreen");
    assert_eq!(scene.platforms, ScenePlatforms::CrossPlatform);
    assert_eq!(scene.pieces.len(), 2);
    let title = scene.piece("LoginTitle").expect("LoginTitle");
    assert_eq!(title.index, 0);
    assert_eq!(
        title
            .selectors
            .iter()
            .map(|selector| (selector.key, selector.raw.as_str()))
            .collect::<Vec<_>>(),
        vec![
            (Platform::Web, "h1.title"),
            (Platform::Android, "id:login_title"),
        ]
    );
    let username = scene.piece("UsernameInput").expect("UsernameInput");
    assert_eq!(username.index, 2);
    assert_eq!(username.selectors.len(), 1);
}

#[test]
fn scene_spans_are_precise() {
    let scene = scene_ok(LOGIN_SCENE);
    assert_eq!(scene.name_span.line, 1);
    assert_eq!(scene.name_span.col, 8);
    assert_eq!(scene.name_span.len, 11);
    assert_eq!(scene.platforms_span.line, 2);
    let title = scene.piece("LoginTitle").expect("LoginTitle");
    assert_eq!(title.name_span.line, 6);
    assert_eq!(title.name_span.col, 3);
    assert_eq!(title.name_span.len, 10);
    assert_eq!(title.span.line, 6);
    let selector = title.selectors.first().expect("selector");
    assert_eq!(selector.span.line, 6);
    // The span covers the table cell text.
    assert_eq!(selector.span.len, "h1.title".chars().count());
}

#[test]
fn scene_platform_lists_parse_and_deduplicate() {
    let scene = scene_ok(
        "Scene: A\nPlatforms: android, ios, android\n\n| Piece | web |\n|---|---|\n| P | #p |\n",
    );
    assert_eq!(
        scene.platforms,
        ScenePlatforms::List(vec![Platform::Android, Platform::Ios])
    );
    let outcome =
        scene_outcome("Scene: A\nPlatforms: webostv\n\n| Piece | web |\n|---|---|\n| P | #p |\n");
    assert_eq!(codes(&outcome.diagnostics), vec!["IMP-DSL-004"]);
    let message = outcome
        .diagnostics
        .iter()
        .next()
        .map(|d| d.message.clone())
        .unwrap_or_default();
    assert!(message.contains("webos"), "message: {message}");
}

#[test]
fn scene_errors_are_recovered_so_later_lines_still_parse() {
    let outcome = scene_outcome(
        "Scene: Good\n\n| Piece | web | windows |\n|---|---|---|\n| First | #first | - |\n| Second | #second | - |\n| Third | #third | - |\n",
    );
    assert_eq!(codes(&outcome.diagnostics), vec!["IMP-DSL-011"]);
    let scene = outcome.ast.expect("scene still produced");
    assert_eq!(scene.pieces.len(), 3);
    assert!(scene.piece("Third").is_some());
}

#[test]
fn scanner_errors_are_collected_with_parse_errors() {
    let outcome = scene_outcome("Scene: A\n\t| Piece | web |\n");
    let codes = codes(&outcome.diagnostics);
    assert!(codes.contains(&"IMP-DSL-001"), "{codes:?}");
    assert!(codes.contains(&"IMP-DSL-005"), "{codes:?}");
}

#[test]
fn empty_scene_reports_missing_header() {
    let outcome = scene_outcome("");
    assert_eq!(codes(&outcome.diagnostics), vec!["IMP-DSL-005"]);
    assert!(outcome.ast.is_none());
}

// ---------------------------------------------------------------------------
// Play files
// ---------------------------------------------------------------------------

#[test]
fn play_example_structure_parses_clean() {
    let play = play_ok(LOGIN_PLAY);
    assert_eq!(play.name, "User Authentication Feature");
    assert_eq!(
        play.description.as_deref(),
        Some("Validating secure user entry across platforms.")
    );
    assert_eq!(play.var_decls.len(), 1);
    assert_eq!(play.var_decls[0].name, "USER");
    assert_eq!(play.var_decls[0].value.raw, "test_user_impresario");

    let bound =
        play_ok("Play: Bound\nDescription: One app.\nApp: shop\n\nAct: A\n    Perform: S\n");
    let named = bound.app.expect("app header");
    assert_eq!(named.name, "shop");

    let act = play.acts.first().expect("act");
    assert_eq!(act.name, "Successful Login Flow");
    assert_eq!(
        act.tags
            .iter()
            .map(|tag| tag.name.as_str())
            .collect::<Vec<_>>(),
        vec!["smoke", "auth"]
    );
    assert_eq!(
        act.platforms
            .iter()
            .map(|platform| platform.name.as_str())
            .collect::<Vec<_>>(),
        vec!["android", "ios", "webos"]
    );
    assert_eq!(act.performs.len(), 2);
    assert_eq!(act.performs[0].stage_name, "NavigateAndLogin");
    assert_eq!(act.performs[1].stage_name, "VerifyOutcome");
    assert!(act.stages.is_empty());

    // Step grammar is exercised through theatres now.
    let theatre = theatre_ok(
        "Theatre: Login\n\nStage: NavigateAndLogin\n    Timeout: 15s\n    Scene: LoginScreen\n        Check: LoginTitle\n        Action: '${var.USER}' => UsernameInput\n        Action: click => SubmitButton\n\nStage: VerifyOutcome\n    Scene: DashboardScreen\n        Check: WelcomeBanner is visible timeout 20s\n",
    );
    let stage = &theatre.stages[0];
    assert_eq!(stage.name, "NavigateAndLogin");
    assert_eq!(stage.timeout.map(|timeout| timeout.millis()), Some(15_000));
    let block = stage.scenes.first().expect("scene block");
    assert_eq!(block.scene_name, "LoginScreen");
    assert_eq!(block.steps.len(), 3);
    assert!(matches!(
        check(&block.steps[0]).condition,
        CheckCondition::IsVisible
    ));
    match action(&block.steps[1]) {
        ActionVerb::Type { text, piece } => {
            assert_eq!(text.raw, "${var.USER}");
            assert_eq!(text.var_names(), vec!["USER"]);
            assert_eq!(piece.name, "UsernameInput");
        }
        other => panic!("expected Type, got {other:?}"),
    }
    assert!(matches!(action(&block.steps[2]), ActionVerb::Click { .. }));

    let verify = theatre.stages[1].scenes[0].steps[0].clone();
    assert!(matches!(
        check(&verify).condition,
        CheckCondition::IsVisible
    ));
    assert_eq!(verify.timeout.map(|timeout| timeout.millis()), Some(20_000));
}

#[test]
fn duplicate_var_declarations_last_wins() {
    let play =
        play_ok("Play: P\nVar: USER = 'first'\nVar: USER = 'second'\n\nAct: A\n    Perform: S\n");
    assert_eq!(play.var_decls.len(), 1);
    assert_eq!(play.var_decls[0].value.raw, "second");
}

#[test]
fn duplicate_var_declaration_warns_about_shadowing() {
    let outcome = parse_play(
        "Play: P\nVar: USER = 'first'\nVar: USER = 'second'\n\nAct: A\n    Perform: S\n",
        Path::new("p.play"),
    );
    assert!(outcome.ast.is_some());
    assert_eq!(
        outcome
            .diagnostics
            .iter()
            .map(|diag| diag.code.as_str())
            .collect::<Vec<_>>(),
        vec!["IMP-DSL-059"]
    );
}

#[test]
fn duplicate_act_names_are_reported() {
    let source = "\
Play: P

Act: A
    Perform: S

Act: A
    Perform: S

Act: A
    Perform: S
";
    let outcome = play_outcome(source);
    assert_eq!(
        codes(&outcome.diagnostics),
        vec!["IMP-DSL-016", "IMP-DSL-016"]
    );
}

#[test]
fn theatre_recovery_keeps_good_steps() {
    let outcome = theatre_outcome(&theatre_with_steps(&[
        "Check: A",
        "Action: tap => B",
        "Check: C",
    ]));
    assert_eq!(codes(&outcome.diagnostics), vec!["IMP-DSL-010"]);
    let theatre = outcome.ast.expect("theatre AST");
    assert_eq!(theatre_steps(&theatre).len(), 2);
}

#[test]
fn empty_play_reports_missing_header() {
    let outcome = play_outcome("");
    assert_eq!(codes(&outcome.diagnostics), vec!["IMP-DSL-005"]);
    assert!(outcome.ast.is_none());
}

#[test]
fn unknown_keywords_carry_hints() {
    // A near miss of a depth-0 keyword gets a "did you mean" hint.
    let outcome = play_outcome("Play: P\n\nAct: A\n    Perform: S\n\nDescrption: late\n");
    assert_eq!(codes(&outcome.diagnostics), vec!["IMP-DSL-004"]);
    let message = outcome
        .diagnostics
        .iter()
        .next()
        .map(|d| d.message.clone())
        .unwrap_or_default();
    assert!(message.contains("Description"), "message: {message}");
}

#[test]
fn misplaced_keywords_report_parse_errors() {
    // `Act:` inside a Stage is valid syntax elsewhere but invalid here.
    let outcome = play_outcome(
        "Play: P\n\nAct: A\n    Perform: S\n    Stage: Inline\n        Scene: Screen\n",
    );
    assert_eq!(codes(&outcome.diagnostics), vec!["IMP-DSL-005"]);
    // `Scene:` inside a scene block.
    let outcome = theatre_outcome(&theatre_with_steps(&["Check: A", "Scene: Other"]));
    assert_eq!(codes(&outcome.diagnostics), vec!["IMP-DSL-004"]);
}

// ---------------------------------------------------------------------------
// Actions
// ---------------------------------------------------------------------------

#[test]
fn type_append_and_clear_are_distinct() {
    let theatre = theatre_ok(&theatre_with_steps(&[
        "Action: 'abc' => Field",
        "Action: type 'abc' => Field",
        "Action: append 'abc' => Field",
        "Action: clear => Field",
    ]));
    let all = theatre_steps(&theatre);
    assert_eq!(all.len(), 4);
    // `'abc' => P` is exactly `type 'abc' => P` (D-06).
    for step in [all[0], all[1]] {
        match action(step) {
            ActionVerb::Type { text, piece } => {
                assert_eq!(text.raw, "abc");
                assert_eq!(piece.name, "Field");
            }
            other => panic!("expected Type, got {other:?}"),
        }
    }
    match action(all[2]) {
        ActionVerb::Append { text, piece } => {
            assert_eq!(text.raw, "abc");
            assert_eq!(piece.name, "Field");
        }
        other => panic!("expected Append, got {other:?}"),
    }
    match action(all[3]) {
        ActionVerb::Clear { piece } => assert_eq!(piece.name, "Field"),
        other => panic!("expected Clear, got {other:?}"),
    }
}

#[test]
fn step_timeouts_are_captured() {
    let theatre = theatre_ok(&theatre_with_steps(&[
        "Action: click => Button timeout 2s",
        "Check: Title timeout 500ms",
    ]));
    let all = theatre_steps(&theatre);
    assert_eq!(all[0].timeout.map(|timeout| timeout.millis()), Some(2000));
    assert_eq!(all[1].timeout.map(|timeout| timeout.millis()), Some(500));
}

#[test]
fn timeout_is_rejected_on_master_and_key_actions() {
    for line in [
        "Action: back timeout 5s",
        "Action: keyboard hide timeout 5s",
        "Action: wait 1s timeout 2s",
        "Action: key ok timeout 1s",
        "Action: screenshot 's' timeout 1s",
        "Action: app launch timeout 1s",
    ] {
        let outcome = theatre_outcome(&theatre_with_steps(&[line]));
        assert_eq!(codes(&outcome.diagnostics), vec!["IMP-DSL-022"], "{line}");
    }
    // Allowed elsewhere.
    let theatre = theatre_ok(&theatre_with_steps(&[
        "Action: click => P timeout 5s",
        "Action: type 'x' => P timeout 5s",
        "Action: longpress 2s => P timeout 5s",
        "Action: scroll down => P timeout 5s",
        "Action: swipe up => P timeout 5s",
        "Action: focus => P timeout 5s",
        "Action: select 'x' => P timeout 5s",
        "Action: clear => P timeout 5s",
    ]));
    assert_eq!(theatre_steps(&theatre).len(), 8);
}

#[test]
fn longpress_defaults_to_one_second() {
    let theatre = theatre_ok(&theatre_with_steps(&[
        "Action: longpress => Card",
        "Action: longpress 250ms => Card",
    ]));
    let all = theatre_steps(&theatre);
    match action(all[0]) {
        ActionVerb::LongPress { duration, piece } => {
            assert_eq!(duration.millis(), 1000);
            assert_eq!(piece.name, "Card");
        }
        other => panic!("expected LongPress, got {other:?}"),
    }
    match action(all[1]) {
        ActionVerb::LongPress { duration, .. } => assert_eq!(duration.millis(), 250),
        other => panic!("expected LongPress, got {other:?}"),
    }
}

#[test]
fn scroll_and_swipe_variants() {
    let theatre = theatre_ok(&theatre_with_steps(&[
        "Action: scroll down",
        "Action: scroll up 3 => List",
        "Action: scrollto => Footer",
        "Action: swipe left",
        "Action: swipe right => Carousel",
    ]));
    let all = theatre_steps(&theatre);
    match action(all[0]) {
        ActionVerb::Scroll {
            direction,
            count,
            piece,
        } => {
            assert_eq!(*direction, Direction::Down);
            assert_eq!(*count, 1);
            assert!(piece.is_none());
        }
        other => panic!("expected Scroll, got {other:?}"),
    }
    match action(all[1]) {
        ActionVerb::Scroll {
            direction,
            count,
            piece,
        } => {
            assert_eq!(*direction, Direction::Up);
            assert_eq!(*count, 3);
            assert_eq!(piece.as_ref().map(|p| p.name.as_str()), Some("List"));
        }
        other => panic!("expected Scroll, got {other:?}"),
    }
    match action(all[2]) {
        ActionVerb::ScrollTo { piece } => assert_eq!(piece.name, "Footer"),
        other => panic!("expected ScrollTo, got {other:?}"),
    }
    match action(all[3]) {
        ActionVerb::Swipe { direction, piece } => {
            assert_eq!(*direction, Direction::Left);
            assert!(piece.is_none());
        }
        other => panic!("expected Swipe, got {other:?}"),
    }
    match action(all[4]) {
        ActionVerb::Swipe { direction, piece } => {
            assert_eq!(*direction, Direction::Right);
            assert_eq!(piece.as_ref().map(|p| p.name.as_str()), Some("Carousel"));
        }
        other => panic!("expected Swipe, got {other:?}"),
    }
}

#[test]
fn key_wait_screenshot_and_app_verbs() {
    let theatre = theatre_ok(&theatre_with_steps(&[
        "Action: key ok",
        "Action: key rewind 3",
        "Action: back",
        "Action: wait 2s",
        "Action: screenshot 'after login'",
        "Action: app launch",
        "Action: app terminate",
        "Action: app restart",
        "Action: app background",
        "Action: app activate",
        "Action: system notifications",
        "Action: system settings",
    ]));
    let all = theatre_steps(&theatre);
    match action(all[0]) {
        ActionVerb::Key { key, repeat } => {
            assert_eq!(key.key, RemoteKey::Ok);
            assert_eq!(*repeat, 1);
        }
        other => panic!("expected Key, got {other:?}"),
    }
    match action(all[1]) {
        ActionVerb::Key { key, repeat } => {
            assert_eq!(key.key, RemoteKey::Rewind);
            assert_eq!(*repeat, 3);
        }
        other => panic!("expected Key, got {other:?}"),
    }
    assert!(matches!(action(all[2]), ActionVerb::Back));
    match action(all[3]) {
        ActionVerb::Wait { duration } => assert_eq!(duration.millis(), 2000),
        other => panic!("expected Wait, got {other:?}"),
    }
    match action(all[4]) {
        ActionVerb::Screenshot { name } => assert_eq!(name.raw, "after login"),
        other => panic!("expected Screenshot, got {other:?}"),
    }
    match action(all[5]) {
        ActionVerb::App { op } => assert_eq!(*op, AppOp::Launch),
        other => panic!("expected App, got {other:?}"),
    }
    match action(all[6]) {
        ActionVerb::App { op } => assert_eq!(*op, AppOp::Terminate),
        other => panic!("expected App, got {other:?}"),
    }
    match action(all[7]) {
        ActionVerb::App { op } => assert_eq!(*op, AppOp::Restart),
        other => panic!("expected App, got {other:?}"),
    }
    match action(all[8]) {
        ActionVerb::App { op } => assert_eq!(*op, AppOp::Background),
        other => panic!("expected App, got {other:?}"),
    }
    match action(all[9]) {
        ActionVerb::App { op } => assert_eq!(*op, AppOp::Activate),
        other => panic!("expected App, got {other:?}"),
    }
    match action(all[10]) {
        ActionVerb::System { target } => assert_eq!(*target, SystemAction::Notifications),
        other => panic!("expected System, got {other:?}"),
    }
    match action(all[11]) {
        ActionVerb::System { target } => assert_eq!(*target, SystemAction::Settings),
        other => panic!("expected System, got {other:?}"),
    }
}

#[test]
fn keyboard_hide_parses_and_unknown_operations_fail() {
    let theatre = theatre_ok(&theatre_with_steps(&["Action: keyboard hide"]));
    assert!(matches!(
        action(theatre_steps(&theatre)[0]),
        ActionVerb::KeyboardHide
    ));
    let outcome = theatre_outcome(&theatre_with_steps(&["Action: keyboard dismiss"]));
    assert_eq!(codes(&outcome.diagnostics), vec!["IMP-DSL-010"]);
}

#[test]
fn unknown_directions_and_keys_report_precisely() {
    let outcome = theatre_outcome(&theatre_with_steps(&["Action: scroll sideways"]));
    assert_eq!(codes(&outcome.diagnostics), vec!["IMP-DSL-010"]);
    let message = outcome
        .diagnostics
        .iter()
        .next()
        .map(|d| d.message.clone())
        .unwrap_or_default();
    assert!(message.contains("sideways"), "message: {message}");

    let outcome = theatre_outcome(&theatre_with_steps(&["Action: swipe"]));
    let message = outcome
        .diagnostics
        .iter()
        .next()
        .map(|d| d.message.clone())
        .unwrap_or_default();
    assert!(message.contains("needs a direction"), "message: {message}");

    let outcome = theatre_outcome(&theatre_with_steps(&["Action: key rewindd"]));
    assert_eq!(codes(&outcome.diagnostics), vec!["IMP-DSL-018"]);
}

#[test]
fn invalid_strings_report_dsl_003() {
    for line in [
        "Action: type 'unterminated => Field",
        "Action: type 'bad \\q escape' => Field",
        "Action: type 'bad \\u{zz}' => Field",
        "Action: screenshot 'x",
        "Check: Field text 'x",
    ] {
        let outcome = theatre_outcome(&theatre_with_steps(&[line]));
        assert_eq!(codes(&outcome.diagnostics), vec!["IMP-DSL-003"], "{line}");
    }
}

#[test]
fn duration_errors_report_dsl_015() {
    for line in [
        "Action: wait",
        "Action: wait 0s",
        "Action: wait 11m",
        "Action: click => P timeout 5x",
        "Check: P timeout 0ms",
    ] {
        let outcome = theatre_outcome(&theatre_with_steps(&[line]));
        assert_eq!(codes(&outcome.diagnostics), vec!["IMP-DSL-015"], "{line}");
    }
}

// ---------------------------------------------------------------------------
// Checks
// ---------------------------------------------------------------------------

#[test]
fn check_conditions_all_parse() {
    let theatre = theatre_ok(&theatre_with_steps(&[
        "Check: A",
        "Check: B is visible",
        "Check: C is hidden",
        "Check: D is enabled",
        "Check: E is disabled",
        "Check: F is focused",
        "Check: G text 'hello world'",
        "Check: H textContains 'ell'",
        "Check: I count 3",
    ]));
    let all = theatre_steps(&theatre);
    assert_eq!(check(all[0]).piece.name, "A");
    assert!(matches!(check(all[0]).condition, CheckCondition::IsVisible));
    assert!(matches!(check(all[1]).condition, CheckCondition::IsVisible));
    assert!(matches!(check(all[2]).condition, CheckCondition::IsHidden));
    assert!(matches!(check(all[3]).condition, CheckCondition::IsEnabled));
    assert!(matches!(
        check(all[4]).condition,
        CheckCondition::IsDisabled
    ));
    assert!(matches!(check(all[5]).condition, CheckCondition::IsFocused));
    match &check(all[6]).condition {
        CheckCondition::TextEquals { text } => assert_eq!(text.raw, "hello world"),
        other => panic!("expected TextEquals, got {other:?}"),
    }
    match &check(all[7]).condition {
        CheckCondition::TextContains { text } => assert_eq!(text.raw, "ell"),
        other => panic!("expected TextContains, got {other:?}"),
    }
    match &check(all[8]).condition {
        CheckCondition::Count { count } => assert_eq!(*count, 3),
        other => panic!("expected Count, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// Diagnostics quality
// ---------------------------------------------------------------------------

#[test]
fn diagnostics_point_at_the_offending_span() {
    // Unknown action verb `tap` on line 5: the span covers the verb itself.
    let source = "Theatre: T\n\nStage: S\n    Scene: Screen\n        Action: tap => P\n";
    let outcome = theatre_outcome(source);
    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|d| d.code == Code::DslUnknownAction)
        .expect("IMP-DSL-010");
    let span = diagnostic.span.clone().expect("span");
    assert_eq!(span.line, 5);
    assert_eq!(span.col, 17);
    assert_eq!(span.len, 3);
    assert!(
        diagnostic.message.contains("type"),
        "message: {}",
        diagnostic.message
    );

    // Trailing input on a Check line: `junk` at the end.
    let outcome = theatre_outcome(&theatre_with_steps(&["Check: P junk"]));
    let diagnostic = outcome.diagnostics.iter().next().expect("diagnostic");
    let span = diagnostic.span.clone().expect("span");
    assert_eq!(span.line, 5);
    assert_eq!(span.col, 18);
    assert_eq!(span.len, 4);
}

#[test]
fn duplicate_piece_names_are_reported() {
    let outcome =
        scene_outcome("Scene: A\n\n| Piece | web |\n|---|---|\n| Title | #a |\n| Title | #b |\n");
    assert_eq!(codes(&outcome.diagnostics), vec!["IMP-DSL-007"]);
    let help = outcome
        .diagnostics
        .iter()
        .next()
        .and_then(|d| d.help.clone())
        .unwrap_or_default();
    assert!(help.contains("line 5"), "help: {help}");
}

#[test]
fn tabular_scene_parses_cells_spans_and_absent_values() {
    let scene = scene_ok(
        "Scene: LoginScreen\nPlatforms: web, android\n\n| Piece | web | android | index |\n|---|---|---|---|\n| LoginTitle | h1.title | id:login_title | |\n| PromoBanner | .promo | - | 2 |\n",
    );
    assert_eq!(
        scene.platforms,
        ScenePlatforms::List(vec![Platform::Web, Platform::Android])
    );
    assert_eq!(scene.columns.len(), 3);
    assert_eq!(scene.columns[0].platform, Some(Platform::Web));
    assert_eq!(scene.columns[2].platform, None);
    assert_eq!(scene.pieces.len(), 2);
    let title = &scene.pieces[0];
    assert_eq!(title.name, "LoginTitle");
    assert_eq!(title.selectors.len(), 2);
    assert_eq!(title.selectors[0].raw, "h1.title");
    assert_eq!(title.selectors[0].span.line, 6);
    let promo = &scene.pieces[1];
    assert_eq!(promo.index, 2);
    assert_eq!(promo.selectors.len(), 1);
    assert_eq!(promo.selectors[0].key, Platform::Web);
}

#[test]
fn tabular_scene_defaults_to_cross_platform_and_accepts_omitted_column() {
    let scene = scene_ok(
        "Scene: Home\n| Piece | android | web |\n|---|---|---|\n| Play | id:play | #play |\n",
    );
    assert_eq!(scene.platforms, ScenePlatforms::CrossPlatform);
    assert_eq!(scene.pieces[0].selectors.len(), 2);
}

#[test]
fn theatre_parses_parameters_platforms_and_ordered_items() {
    let theatre = theatre_ok(
        "Theatre: Authentication\n\nStage: Login(user, password, remember = 'false')\n    Description: Fills the login form.\n    Audience: web, android\n    Timeout: 15s\n    Scene: LoginScreen\n        Check: LoginTitle\n        Action: '${param.user}' => UsernameInput\n    Perform: DashboardShown\n\nStage: DashboardShown\n    Scene: DashboardScreen\n        Check: WelcomeBanner\n",
    );
    assert_eq!(theatre.name, "Authentication");
    assert_eq!(theatre.stages.len(), 2);
    let login = &theatre.stages[0];
    assert_eq!(login.name, "Login");
    assert_eq!(login.params.len(), 3);
    assert_eq!(login.params[2].name, "remember");
    assert_eq!(
        login.params[2]
            .default
            .as_ref()
            .map(|value| value.raw.as_str()),
        Some("false")
    );
    assert_eq!(login.audience.len(), 2);
    assert_eq!(login.scenes.len(), 1);
    assert_eq!(login.items.len(), 2);
    assert!(matches!(login.items[0], StageItem::Scene(_)));
    assert!(matches!(login.items[1], StageItem::Perform(_)));
}

#[test]
fn theatrical_play_parses_examples_and_performs() {
    let play = play_ok(
        "Play: Login feature\nApp: shop\nVar: USER = 'alice'\n\nAct: Login(user, password)\nTags: smoke\nPlatforms: android, web\n    Examples:\n        | user | password |\n        | alice | wrong-1 |\n        | bob | wrong-2 |\n    Perform: Login(user = '${example.user}', password = '${example.password}')\n    Perform: DashboardShown\n",
    );
    let act = &play.acts[0];
    assert_eq!(act.name, "Login");
    assert_eq!(act.params.len(), 2);
    assert_eq!(act.performs.len(), 2);
    let table = act.examples.as_ref().expect("examples");
    assert_eq!(table.columns.len(), 2);
    assert_eq!(table.rows.len(), 2);
    assert_eq!(table.rows[0].values[0].as_deref(), Some("alice"));
    assert_eq!(act.performs[0].args.len(), 2);
    assert_eq!(act.performs[0].args[0].value.example_names(), vec!["user"]);
}

#[test]
fn theatrical_play_rejects_inline_stage_blocks() {
    let outcome = play_outcome(
        "Play: P\n\nAct: A\n    Perform: S\n    Stage: Inline\n        Scene: Screen\n            Check: P\n",
    );
    assert!(outcome
        .diagnostics
        .iter()
        .any(|d| d.message.contains("inline Stage")));
}

#[test]
fn check_showing_parses_options() {
    let theatre = theatre_ok(&theatre_with_steps(&[
        "Check: Showing => PlayerSurface with coverage>=50%, decoded, source~\"https://cdn.example\" timeout 12s",
        "Check: not Showing => PlayerSurface",
    ]));
    let parsed = theatre_steps(&theatre);
    match &check(parsed[0]).condition {
        CheckCondition::Showing(showing) => {
            assert!(!showing.negated);
            assert_eq!(
                showing.options,
                vec![
                    crate::ast::ShowingOption::Coverage { percent: 50 },
                    crate::ast::ShowingOption::Decoded,
                    crate::ast::ShowingOption::Source {
                        contains: "https://cdn.example".to_string()
                    },
                ]
            );
        }
        other => panic!("expected Showing, got {other:?}"),
    }
    assert_eq!(parsed[0].timeout.map(|t| t.millis()), Some(12_000));
    match &check(parsed[1]).condition {
        CheckCondition::Showing(showing) => assert!(showing.negated),
        other => panic!("expected negated Showing, got {other:?}"),
    }
}

#[test]
fn check_player_parses_status_drm_and_assertions() {
    let theatre = theatre_ok(&theatre_with_steps(&[
        "Check: Player => VideoContainer Paused DRM-enabled FairPlay with position>30s, resolution>=1080p, not muted timeout 20s",
        "Check: Player => VideoContainer DRM-disabled with license=active, keyStatus=usable",
        "Check: Player => VideoContainer not Buffering",
    ]));
    let parsed = theatre_steps(&theatre);
    match &check(parsed[0]).condition {
        CheckCondition::Player(player) => {
            let status = player.status.expect("status");
            assert_eq!(status.status, crate::probe::PlayerStatus::Paused);
            assert!(!status.negated);
            let drm = player.drm.as_ref().expect("drm");
            assert!(drm.enabled);
            assert_eq!(drm.provider, Some(crate::probe::DrmProvider::FairPlay));
            assert_eq!(player.assertions.len(), 3);
            assert_eq!(player.assertions[0].value, "30");
            assert_eq!(player.assertions[1].value, "1080");
            assert_eq!(
                player.assertions[2].property,
                crate::probe::ProbeProperty::Muted
            );
            assert!(player.assertions[2].negated);
        }
        other => panic!("expected Player, got {other:?}"),
    }
    assert_eq!(parsed[0].timeout.map(|t| t.millis()), Some(20_000));
    match &check(parsed[1]).condition {
        CheckCondition::Player(player) => {
            assert!(player.status.is_none());
            assert!(!player.drm.as_ref().expect("drm").enabled);
            assert_eq!(player.assertions[0].value, "active");
        }
        other => panic!("expected Player, got {other:?}"),
    }
    match &check(parsed[2]).condition {
        CheckCondition::Player(player) => {
            let status = player.status.expect("status");
            assert_eq!(status.status, crate::probe::PlayerStatus::Buffering);
            assert!(status.negated);
        }
        other => panic!("expected Player, got {other:?}"),
    }
}

#[test]
fn check_player_rejects_empty_and_unknown_terms() {
    let outcome = theatre_outcome(&theatre_with_steps(&["Check: Player => VideoContainer"]));
    assert_eq!(codes(&outcome.diagnostics), vec!["IMP-DSL-010"]);

    let outcome = theatre_outcome(&theatre_with_steps(&[
        "Check: Player => VideoContainer with nonsense=1",
    ]));
    assert_eq!(codes(&outcome.diagnostics), vec!["IMP-DSL-010"]);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.message.contains("unknown player property")));
}
