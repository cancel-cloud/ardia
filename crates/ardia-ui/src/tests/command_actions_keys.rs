use ardia_state::Action;
use ardia_state::shortcuts::Shortcut;
use gpui::{Focusable, TestAppContext};

use super::support::{Browser, SteppedClock, window_of};
use crate::popovers::context_menu::{MenuEntry, find};
use crate::popovers::menu_items::tab_or_selection;

fn rebind(browser: &Browser, cx: &mut TestAppContext, id: &str, glyphs: Option<&str>) {
    browser.act(
        cx,
        Action::SetShortcut {
            id: id.to_owned(),
            shortcut: glyphs.map(|glyphs| Shortcut::parse_glyphs(glyphs).expect("keys")),
        },
    );
    browser.redraw(cx);
}

fn actions_open(browser: &Browser, cx: &mut TestAppContext) -> bool {
    browser.view(cx, |view| view.panel.row_actions.is_some())
}

fn focused(browser: &Browser, cx: &mut TestAppContext) -> (bool, bool) {
    browser
        .handle
        .update(cx, |view, window, cx| {
            (
                view.panel.input.focus_handle(cx).is_focused(window),
                view.panel.action_input.focus_handle(cx).is_focused(window),
            )
        })
        .expect("the window is open")
}

fn action_text(browser: &Browser, cx: &mut TestAppContext) -> String {
    browser
        .handle
        .update(cx, |view, _, cx| {
            view.panel.action_input.read(cx).text().to_owned()
        })
        .expect("the window is open")
}

fn bar_with_results(cx: &mut TestAppContext) -> Browser {
    let browser = Browser::open(cx);
    browser.keys(cx, "cmd-l");
    browser.typed(cx, "example");
    browser.redraw(cx);
    assert!(browser.view(cx, |view| !view.panel.result.items.is_empty()));
    browser
}

#[gpui::test]
fn command_k_opens_a_real_search_field_and_escape_returns_to_the_bar(cx: &mut TestAppContext) {
    let browser = bar_with_results(cx);
    let selected = browser.view(cx, |view| view.panel.selected_index());
    browser.keys(cx, "cmd-k");
    assert!(actions_open(&browser, cx));
    assert_eq!(focused(&browser, cx), (false, true));

    browser.typed(cx, "copx");
    browser.keys(cx, "backspace");
    browser.typed(cx, "y");
    assert_eq!(action_text(&browser, cx), "copy");
    assert_eq!(
        browser.view(cx, |view| view
            .panel
            .row_actions
            .as_ref()
            .map(|a| a.query.clone())),
        Some("copy".to_owned())
    );
    browser.keys(cx, "cmd-a");
    browser.typed(cx, "new");
    assert_eq!(action_text(&browser, cx), "new");

    browser.keys(cx, "escape");
    assert!(!actions_open(&browser, cx));
    assert_eq!(focused(&browser, cx), (true, false));
    assert_eq!(
        browser.view(cx, |view| view.panel.typed().to_owned()),
        "example"
    );
    assert_eq!(
        browser.view(cx, |view| view.panel.selected_index()),
        selected
    );

    browser.keys(cx, "cmd-k");
    assert!(actions_open(&browser, cx));
    assert_eq!(action_text(&browser, cx), "");
    browser.keys(cx, "cmd-k");
    assert!(!actions_open(&browser, cx));
    assert_eq!(focused(&browser, cx), (true, false));
}

#[gpui::test]
fn the_footer_shows_an_actions_control_with_its_shortcut(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let browser = bar_with_results(cx);
    crate::sidebar::motion_clock::advance(std::time::Duration::from_secs(1));
    browser.redraw(cx);
    assert!(browser.bounds(cx, "command-actions-label").is_some());
    assert!(browser.bounds(cx, "command-actions-keys").is_some());
    browser.click(cx, "command-actions");
    assert!(actions_open(&browser, cx));
    assert_eq!(focused(&browser, cx), (false, true));

    rebind(&browser, cx, "showActions", None);
    assert!(browser.bounds(cx, "command-actions-label").is_some());
    assert!(browser.bounds(cx, "command-actions-keys").is_none());
}

#[gpui::test]
fn the_actions_shortcut_is_a_remappable_command(cx: &mut TestAppContext) {
    let browser = bar_with_results(cx);
    rebind(&browser, cx, "showActions", Some("⌥⌘J"));
    browser.keys(cx, "cmd-k");
    assert!(!actions_open(&browser, cx));
    browser.keys(cx, "cmd-alt-j");
    assert!(actions_open(&browser, cx));
    browser.keys(cx, "escape");

    rebind(&browser, cx, "showActions", None);
    browser.keys(cx, "cmd-alt-j");
    browser.keys(cx, "cmd-k");
    assert!(!actions_open(&browser, cx));
    assert_eq!(
        crate::keybindings::hint(&browser.state(), "showActions"),
        None
    );
}

#[gpui::test]
fn command_k_outside_the_bar_leaves_the_page_its_key(cx: &mut TestAppContext) {
    let browser = Browser::open(cx);
    let tabs = browser.tab_count();
    browser.keys(cx, "cmd-k");
    assert!(!browser.view(cx, |view| view.panel.is_open()));
    assert_eq!(browser.tab_count(), tabs);
}

fn close_tab_hint(browser: &Browser, tab: &ardia_state::TabId) -> Option<String> {
    let state = browser.state();
    match find(
        &tab_or_selection(&state, &window_of(browser, &state), tab),
        &["Close Tab"],
    ) {
        Some(MenuEntry::Item(item)) => item.shortcut.clone(),
        other => panic!("close tab: {other:?}"),
    }
}

#[gpui::test]
fn tab_menu_hints_follow_the_configured_shortcut_on_the_active_tab_only(cx: &mut TestAppContext) {
    let browser = Browser::open(cx);
    let first = browser.active();
    let second = browser.new_tab(cx, "https://second.example/");
    assert_eq!(browser.active(), second);

    let default = crate::keybindings::hint(&browser.state(), "closeTab");
    assert!(default.is_some());
    assert_eq!(close_tab_hint(&browser, &second), default);
    assert_eq!(close_tab_hint(&browser, &first), None);

    rebind(&browser, cx, "closeTab", Some("⌃⌥⌘W"));
    let remapped = crate::keybindings::hint(&browser.state(), "closeTab");
    assert_ne!(remapped, default);
    assert_eq!(close_tab_hint(&browser, &second), remapped);

    rebind(&browser, cx, "closeTab", None);
    assert_eq!(close_tab_hint(&browser, &second), None);
}
