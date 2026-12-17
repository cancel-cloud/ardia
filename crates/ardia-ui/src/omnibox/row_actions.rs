use ardia_state::omnibox::suggest::Suggestion;

use crate::primitives::icons::Icon;

pub const SEARCH_SETTINGS_URL: &str = "ardia://settings/engines";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowAction {
    Open,
    SwitchToTab,
    OpenInNewTab,
    OpenInBackground,
    OpenInSplitView,
    OpenInNewWindow,
    CopyUrl,
    CopyLink,
    CopyResult,
    SearchInstead,
    CloseTab,
    RemoveFromHistory,
    RunCommand,
    SearchSettings,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RowActionsMsg {
    Toggle,
    OpenFor(usize),
    Query(String),
    Move(i32),
    Hover(usize),
    RunSelected,
    Run(RowAction),
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Open,
    Copy,
    Manage,
    Settings,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RowActionLine {
    pub action: RowAction,
    pub title: &'static str,
    pub icon: Icon,
    pub keys: Option<&'static str>,
    pub destructive: bool,
    pub group: Group,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowFacts {
    pub can_split: bool,
    pub typed: bool,
    pub removable: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowActions {
    pub row_key: String,
    pub query: String,
    pub selected: usize,
}

impl RowActions {
    pub fn new(row_key: String) -> Self {
        Self {
            row_key,
            query: String::new(),
            selected: 0,
        }
    }

    pub fn set_query(&mut self, text: &str) {
        if self.query != text {
            self.query = text.to_owned();
            self.selected = 0;
        }
    }

    pub fn move_by(&mut self, delta: i32, shown: usize) {
        if shown == 0 {
            self.selected = 0;
            return;
        }
        let last = shown as i64 - 1;
        let at = (self.selected as i64 + delta as i64).clamp(0, last);
        self.selected = at as usize;
    }

    pub fn hover(&mut self, at: usize, shown: usize) {
        if at < shown {
            self.selected = at;
        }
    }

    pub fn shown(&self, lines: &[RowActionLine]) -> Vec<RowActionLine> {
        filtered(lines, &self.query)
    }

    pub fn chosen(&self, lines: &[RowActionLine]) -> Option<RowAction> {
        let shown = self.shown(lines);
        shown
            .get(self.selected.min(shown.len().saturating_sub(1)))
            .map(|line| line.action)
    }
}

fn line(
    action: RowAction,
    title: &'static str,
    icon: Icon,
    keys: Option<&'static str>,
    group: Group,
) -> RowActionLine {
    RowActionLine {
        action,
        title,
        icon,
        keys,
        destructive: false,
        group,
    }
}

fn open_lines(first: RowActionLine, facts: RowFacts) -> Vec<RowActionLine> {
    let mut lines = vec![
        first,
        line(
            RowAction::OpenInNewTab,
            "Open in New Tab",
            Icon::PlusSquareOnSquare,
            Some("⌘↩"),
            Group::Open,
        ),
        line(
            RowAction::OpenInBackground,
            "Open in Background Tab",
            Icon::Tabs,
            None,
            Group::Open,
        ),
    ];
    if facts.can_split {
        lines.push(line(
            RowAction::OpenInSplitView,
            "Open in Split View",
            Icon::Split,
            Some("⌥↩"),
            Group::Open,
        ));
    }
    lines.push(line(
        RowAction::OpenInNewWindow,
        "Open in New Window",
        Icon::Window,
        Some("⇧↩"),
        Group::Open,
    ));
    lines
}

fn copy_lines() -> Vec<RowActionLine> {
    vec![
        line(
            RowAction::CopyUrl,
            "Copy URL",
            Icon::Link,
            Some("⌘C"),
            Group::Copy,
        ),
        line(
            RowAction::CopyLink,
            "Copy as Markdown Link",
            Icon::Copy,
            None,
            Group::Copy,
        ),
    ]
}

fn search_instead(facts: RowFacts) -> Option<RowActionLine> {
    facts.typed.then(|| {
        line(
            RowAction::SearchInstead,
            "Search the Web Instead",
            Icon::Search,
            Some("⇧⌘↩"),
            Group::Open,
        )
    })
}

fn settings_line() -> RowActionLine {
    line(
        RowAction::SearchSettings,
        "Search Settings…",
        Icon::Gear,
        None,
        Group::Settings,
    )
}

pub fn actions_for(row: &Suggestion, facts: RowFacts) -> Vec<RowActionLine> {
    let open = line(
        RowAction::Open,
        "Open",
        Icon::ArrowUpRight,
        Some("↩"),
        Group::Open,
    );
    let mut lines = match row {
        Suggestion::Page {
            tab_id: Some(_), ..
        } => {
            let switch = line(
                RowAction::SwitchToTab,
                "Switch to Tab",
                Icon::ArrowRight,
                Some("↩"),
                Group::Open,
            );
            let mut lines = open_lines(switch, facts);
            lines.extend(copy_lines());
            lines.push(RowActionLine {
                destructive: true,
                ..line(
                    RowAction::CloseTab,
                    "Close Tab",
                    Icon::XMark,
                    None,
                    Group::Manage,
                )
            });
            lines
        }
        Suggestion::Page { url, .. } if url.starts_with("javascript:") => {
            vec![line(
                RowAction::Open,
                "Run Bookmarklet",
                Icon::Play,
                Some("↩"),
                Group::Open,
            )]
        }
        Suggestion::Page { .. } | Suggestion::Provider { .. } => {
            let mut lines = open_lines(open, facts);
            lines.extend(copy_lines());
            if facts.removable {
                lines.push(RowActionLine {
                    destructive: true,
                    ..line(
                        RowAction::RemoveFromHistory,
                        "Remove from History",
                        Icon::Trash,
                        Some("⇧⌦"),
                        Group::Manage,
                    )
                });
            }
            lines
        }
        Suggestion::Search { .. } => {
            let search = line(
                RowAction::Open,
                "Search",
                Icon::Search,
                Some("↩"),
                Group::Open,
            );
            let mut lines = open_lines(search, facts);
            lines.push(line(
                RowAction::CopyUrl,
                "Copy Search URL",
                Icon::Link,
                Some("⌘C"),
                Group::Copy,
            ));
            lines
        }
        Suggestion::Calc { .. } => vec![
            line(
                RowAction::CopyResult,
                "Copy Result",
                Icon::Clipboard,
                Some("↩"),
                Group::Copy,
            ),
            line(
                RowAction::OpenInNewTab,
                "Search in New Tab",
                Icon::PlusSquareOnSquare,
                Some("⌘↩"),
                Group::Open,
            ),
        ],
        Suggestion::Action { .. } => vec![line(
            RowAction::RunCommand,
            "Run Command",
            Icon::Command,
            Some("↩"),
            Group::Open,
        )],
        Suggestion::Extension { .. } => vec![line(
            RowAction::RunCommand,
            "Open Extension",
            Icon::PuzzleExtension,
            Some("↩"),
            Group::Open,
        )],
    };
    if let Some(search) = search_instead(facts)
        && !matches!(row, Suggestion::Search { .. })
    {
        let at = lines
            .iter()
            .rposition(|l| l.group == Group::Open)
            .map_or(0, |at| at + 1);
        lines.insert(at, search);
    }
    lines.push(settings_line());
    lines
}

fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

pub fn score(title: &str, query: &str) -> Option<u32> {
    let wanted = words(query);
    if wanted.is_empty() {
        return Some(0);
    }
    let have = words(title);
    if have.is_empty() {
        return None;
    }
    if wanted.len() == 1 {
        let initials: String = have.iter().filter_map(|w| w.chars().next()).collect();
        if wanted[0].chars().count() > 1 && initials.starts_with(wanted[0].as_str()) {
            return Some(
                2 + if have[0].starts_with(wanted[0].as_str()) {
                    4
                } else {
                    0
                },
            );
        }
    }
    let mut total = 0;
    for (at, want) in wanted.iter().enumerate() {
        if at == 0 && have[0].starts_with(want.as_str()) {
            total += 4;
        } else if have.iter().any(|w| w.starts_with(want.as_str())) {
            total += 3;
        } else {
            return None;
        }
    }
    Some(total)
}

pub fn filtered(lines: &[RowActionLine], query: &str) -> Vec<RowActionLine> {
    if words(query).is_empty() {
        return lines.to_vec();
    }
    let mut scored: Vec<(u32, usize, &RowActionLine)> = lines
        .iter()
        .enumerate()
        .filter_map(|(at, l)| score(l.title, query).map(|s| (s, at, l)))
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    scored.into_iter().map(|(_, _, l)| l.clone()).collect()
}

pub fn markdown_link(title: &str, url: &str) -> String {
    let label = if title.trim().is_empty() {
        url
    } else {
        title.trim()
    };
    let escaped: String = label
        .chars()
        .flat_map(|c| match c {
            '[' | ']' | '\\' => vec!['\\', c],
            _ => vec![c],
        })
        .collect();
    let target = url.replace(' ', "%20").replace(')', "%29");
    format!("[{escaped}]({target})")
}

pub fn row_title(row: &Suggestion) -> String {
    match row {
        Suggestion::Page { title, url, .. } => {
            if title.trim().is_empty() {
                url.clone()
            } else {
                title.clone()
            }
        }
        Suggestion::Search { query, .. } => query.clone(),
        Suggestion::Calc { expression, .. } => expression.clone(),
        Suggestion::Action { title, .. } | Suggestion::Extension { title, .. } => title.clone(),
        Suggestion::Provider { title, .. } => title.clone(),
    }
}

impl super::CommandPanel {
    pub fn actions_row(&self) -> Option<(usize, &Suggestion)> {
        let wanted = &self.row_actions.as_ref()?.row_key;
        self.result
            .items
            .iter()
            .enumerate()
            .find(|(_, row)| &row.key() == wanted)
    }

    pub fn row_facts(&self, row: &Suggestion) -> RowFacts {
        RowFacts {
            can_split: self.split_from,
            typed: !self.typed.trim().is_empty(),
            removable: super::labels::removable_url(Some(row)).is_some(),
        }
    }

    pub fn action_lines(&self) -> Vec<RowActionLine> {
        match self.actions_row() {
            Some((_, row)) => actions_for(row, self.row_facts(row)),
            None => Vec::new(),
        }
    }

    pub fn shown_action_lines(&self) -> Vec<RowActionLine> {
        match &self.row_actions {
            Some(state) => state.shown(&self.action_lines()),
            None => Vec::new(),
        }
    }

    fn open_row_actions(&mut self, index: Option<usize>, cx: &mut gpui::App) {
        if self.result.items.is_empty() {
            return;
        }
        if let Some(at) = index.filter(|at| *at < self.result.items.len()) {
            self.select(at, cx);
        }
        let row = self.selected_index();
        self.add_menu = None;
        self.row_actions = self.result.items.get(row).map(|s| RowActions::new(s.key()));
        if self.row_actions.is_some() {
            self.action_input
                .update(cx, |input, cx| input.set_text(String::new(), false, cx));
        }
    }

    pub fn row_actions_msg(
        &mut self,
        msg: RowActionsMsg,
        engine: &ardia_state::omnibox::engines::SearchEngine,
        cx: &mut gpui::App,
    ) -> super::Outcome {
        let shown = self.shown_action_lines().len();
        match msg {
            RowActionsMsg::Toggle => {
                if self.row_actions.is_some() {
                    self.row_actions = None;
                } else {
                    self.open_row_actions(None, cx);
                }
            }
            RowActionsMsg::OpenFor(index) => self.open_row_actions(Some(index), cx),
            RowActionsMsg::Close => self.row_actions = None,
            RowActionsMsg::Query(text) => {
                if let Some(state) = &mut self.row_actions {
                    state.set_query(&text);
                }
            }
            RowActionsMsg::Move(delta) => {
                if let Some(state) = &mut self.row_actions {
                    state.move_by(delta, shown);
                }
            }
            RowActionsMsg::Hover(at) => {
                if let Some(state) = &mut self.row_actions {
                    state.hover(at, shown);
                }
            }
            RowActionsMsg::RunSelected => {
                let chosen = self
                    .row_actions
                    .as_ref()
                    .and_then(|state| state.chosen(&self.action_lines()));
                if let Some(action) = chosen {
                    return self.run_row_action(action, engine, cx);
                }
            }
            RowActionsMsg::Run(action) => return self.run_row_action(action, engine, cx),
        }
        super::Outcome::Stay
    }

    pub fn run_row_action(
        &mut self,
        action: RowAction,
        engine: &ardia_state::omnibox::engines::SearchEngine,
        cx: &mut gpui::App,
    ) -> super::Outcome {
        use super::{Disposition, Outcome};
        let Some((index, row)) = self.actions_row().map(|(at, row)| (at, row.clone())) else {
            self.row_actions = None;
            return Outcome::Stay;
        };
        self.row_actions = None;
        let url = row.url().map(str::to_owned);
        match action {
            RowAction::Open
            | RowAction::SwitchToTab
            | RowAction::RunCommand
            | RowAction::CopyResult => self.choose(Some(index), Disposition::Current, engine, cx),
            RowAction::OpenInNewTab => self.choose(Some(index), Disposition::NewTab, engine, cx),
            RowAction::OpenInSplitView => self.choose(Some(index), Disposition::Split, engine, cx),
            RowAction::OpenInNewWindow => {
                self.choose(Some(index), Disposition::NewWindow, engine, cx)
            }
            RowAction::OpenInBackground => url.map_or(Outcome::Stay, Outcome::Background),
            RowAction::CopyUrl => url.map_or(Outcome::Stay, Outcome::CopyAndDismiss),
            RowAction::CopyLink => url.map_or(Outcome::Stay, |url| {
                Outcome::CopyAndDismiss(markdown_link(&row_title(&row), &url))
            }),
            RowAction::SearchInstead => {
                match super::force_search_url(self.scope.as_ref(), &self.typed, engine) {
                    Some(url) => self.go(url, Disposition::Current),
                    None => Outcome::Stay,
                }
            }
            RowAction::CloseTab => match row {
                Suggestion::Page {
                    tab_id: Some(tab), ..
                } => Outcome::CloseTab(tab),
                _ => Outcome::Stay,
            },
            RowAction::RemoveFromHistory => self.remove_at(index),
            RowAction::SearchSettings => Outcome::OpenSettings(SEARCH_SETTINGS_URL.to_owned()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(tab: bool, visited: bool) -> Suggestion {
        Suggestion::Page {
            url: "https://example.com/a".into(),
            title: "Example".into(),
            favicon: None,
            tab_id: tab.then(|| ardia_state::TabId::new("t1")),
            bookmarked: false,
            visited,
        }
    }

    fn actions(lines: &[RowActionLine]) -> Vec<RowAction> {
        lines.iter().map(|l| l.action).collect()
    }

    #[test]
    fn a_history_page_offers_every_way_to_open_it_and_removal() {
        let facts = RowFacts {
            can_split: true,
            typed: true,
            removable: true,
        };
        assert_eq!(
            actions(&actions_for(&page(false, true), facts)),
            vec![
                RowAction::Open,
                RowAction::OpenInNewTab,
                RowAction::OpenInBackground,
                RowAction::OpenInSplitView,
                RowAction::OpenInNewWindow,
                RowAction::SearchInstead,
                RowAction::CopyUrl,
                RowAction::CopyLink,
                RowAction::RemoveFromHistory,
                RowAction::SearchSettings,
            ]
        );
    }

    #[test]
    fn split_view_is_only_offered_beside_a_page() {
        let lines = actions_for(&page(false, false), RowFacts::default());
        assert!(!actions(&lines).contains(&RowAction::OpenInSplitView));
        assert!(!actions(&lines).contains(&RowAction::RemoveFromHistory));
        assert!(!actions(&lines).contains(&RowAction::SearchInstead));
    }

    #[test]
    fn an_open_tab_switches_first_and_can_be_closed() {
        let lines = actions_for(&page(true, false), RowFacts::default());
        assert_eq!(lines[0].action, RowAction::SwitchToTab);
        let close = lines
            .iter()
            .find(|l| l.action == RowAction::CloseTab)
            .unwrap();
        assert!(close.destructive);
    }

    #[test]
    fn shortcut_hints_match_the_bar_keys() {
        let lines = actions_for(
            &page(false, true),
            RowFacts {
                can_split: true,
                typed: true,
                removable: true,
            },
        );
        let keys = |a: RowAction| lines.iter().find(|l| l.action == a).and_then(|l| l.keys);
        assert_eq!(keys(RowAction::Open), Some("↩"));
        assert_eq!(keys(RowAction::OpenInNewTab), Some("⌘↩"));
        assert_eq!(keys(RowAction::OpenInSplitView), Some("⌥↩"));
        assert_eq!(keys(RowAction::OpenInNewWindow), Some("⇧↩"));
        assert_eq!(keys(RowAction::SearchInstead), Some("⇧⌘↩"));
        assert_eq!(keys(RowAction::RemoveFromHistory), Some("⇧⌦"));
        assert_eq!(keys(RowAction::OpenInBackground), None);
    }

    #[test]
    fn commands_and_calculations_get_their_own_short_lists() {
        let command = Suggestion::Action {
            id: "newTab".into(),
            title: "New Tab".into(),
            hint: None,
            icon: None,
        };
        assert_eq!(
            actions(&actions_for(&command, RowFacts::default())),
            vec![RowAction::RunCommand, RowAction::SearchSettings]
        );
    }

    #[test]
    fn word_prefixes_and_initials_rank_matches() {
        assert_eq!(score("Open in New Tab", ""), Some(0));
        assert_eq!(score("Open in New Tab", "open"), Some(4));
        assert_eq!(score("Open in New Tab", "new"), Some(3));
        assert_eq!(score("Open in New Tab", "new tab"), Some(6));
        assert_eq!(score("Open in Split View", "oisv"), Some(2));
        assert_eq!(score("Copy URL", "cu"), Some(2));
        assert_eq!(score("Copy URL", "paste"), None);
    }

    #[test]
    fn filtering_keeps_the_best_match_first_and_drops_misses() {
        let lines = actions_for(
            &page(false, true),
            RowFacts {
                can_split: true,
                typed: false,
                removable: true,
            },
        );
        let shown = filtered(&lines, "split");
        assert_eq!(actions(&shown), vec![RowAction::OpenInSplitView]);
        let shown = filtered(&lines, "copy");
        assert_eq!(
            actions(&shown),
            vec![RowAction::CopyUrl, RowAction::CopyLink]
        );
        assert!(filtered(&lines, "zzz").is_empty());
    }

    #[test]
    fn the_query_filters_and_moving_stays_in_bounds() {
        let lines = actions_for(&page(false, false), RowFacts::default());
        let mut state = RowActions::new("page:x".into());
        state.move_by(100, state.shown(&lines).len());
        assert_eq!(state.chosen(&lines), Some(RowAction::SearchSettings));
        state.move_by(-100, state.shown(&lines).len());
        assert_eq!(state.chosen(&lines), Some(RowAction::Open));
        state.set_query("co");
        assert_eq!(state.chosen(&lines), Some(RowAction::CopyUrl));
        state.selected = 1;
        state.set_query("co");
        assert_eq!(state.selected, 1);
        state.set_query("");
        assert_eq!(state.selected, 0);
        state.set_query("zz");
        assert_eq!(state.chosen(&lines), None);
    }

    #[test]
    fn markdown_links_escape_brackets_and_fall_back_to_the_url() {
        assert_eq!(
            markdown_link("A [b] c", "https://x.dev/a b)"),
            "[A \\[b\\] c](https://x.dev/a%20b%29)"
        );
        assert_eq!(
            markdown_link(" ", "https://x.dev"),
            "[https://x.dev](https://x.dev)"
        );
    }
}
