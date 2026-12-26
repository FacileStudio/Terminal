#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteAction {
    TabCreate,
    TabClose,
    TabCloseUnfocused,
    SelectNextTab,
    SelectPrevTab,
    SplitRight,
    SplitDown,
    SelectNextSplit,
    SelectPrevSplit,
    ConfigEditor,
    WindowCreateNew,
    IncreaseFontSize,
    DecreaseFontSize,
    ResetFontSize,
    ToggleViMode,
    ToggleFullscreen,
    ToggleAppearanceTheme,
    Copy,
    Paste,
    SearchForward,
    SearchBackward,
    ClearHistory,
    CloseCurrentSplitOrTab,
    ListFonts,
    Quit,
}

pub(crate) struct Command {
    pub title: &'static str,
    pub shortcut: &'static str,
    pub action: PaletteAction,
}

pub(crate) const COMMANDS: &[Command] = &[
    Command { title: "New Tab", shortcut: "Cmd+T", action: PaletteAction::TabCreate },
    Command { title: "Close Tab", shortcut: "Cmd+W", action: PaletteAction::TabClose },
    Command { title: "Close Other Tabs", shortcut: "", action: PaletteAction::TabCloseUnfocused },
    Command { title: "Next Tab", shortcut: "Ctrl+Tab", action: PaletteAction::SelectNextTab },
    Command { title: "Previous Tab", shortcut: "Ctrl+Shift+Tab", action: PaletteAction::SelectPrevTab },
    Command { title: "Split Right", shortcut: "Cmd+D", action: PaletteAction::SplitRight },
    Command { title: "Split Down", shortcut: "Cmd+Shift+D", action: PaletteAction::SplitDown },
    Command { title: "Next Split", shortcut: "", action: PaletteAction::SelectNextSplit },
    Command { title: "Previous Split", shortcut: "", action: PaletteAction::SelectPrevSplit },
    Command { title: "Close Split or Tab", shortcut: "", action: PaletteAction::CloseCurrentSplitOrTab },
    Command { title: "Settings", shortcut: "Cmd+,", action: PaletteAction::ConfigEditor },
    Command { title: "New Window", shortcut: "Cmd+N", action: PaletteAction::WindowCreateNew },
    Command { title: "Increase Font Size", shortcut: "Cmd++", action: PaletteAction::IncreaseFontSize },
    Command { title: "Decrease Font Size", shortcut: "Cmd+-", action: PaletteAction::DecreaseFontSize },
    Command { title: "Reset Font Size", shortcut: "Cmd+0", action: PaletteAction::ResetFontSize },
    Command { title: "Toggle Vi Mode", shortcut: "", action: PaletteAction::ToggleViMode },
    Command { title: "Toggle Fullscreen", shortcut: "", action: PaletteAction::ToggleFullscreen },
    Command { title: "Toggle Appearance Theme", shortcut: "", action: PaletteAction::ToggleAppearanceTheme },
    Command { title: "Copy", shortcut: "Cmd+C", action: PaletteAction::Copy },
    Command { title: "Paste", shortcut: "Cmd+V", action: PaletteAction::Paste },
    Command { title: "Search Forward", shortcut: "Cmd+F", action: PaletteAction::SearchForward },
    Command { title: "Search Backward", shortcut: "", action: PaletteAction::SearchBackward },
    Command { title: "Clear History", shortcut: "", action: PaletteAction::ClearHistory },
    Command { title: "List Fonts", shortcut: "", action: PaletteAction::ListFonts },
    Command { title: "Quit", shortcut: "Cmd+Q", action: PaletteAction::Quit },
];

pub(crate) enum PaletteMode {
    Commands,
    Fonts(Vec<String>),
}

pub(crate) enum PaletteRow<'a> {
    Command {
        title: &'a str,
        shortcut: &'a str,
        action: PaletteAction,
    },
    Font {
        family: &'a str,
    },
}

impl<'a> PaletteRow<'a> {
    pub(crate) fn title(&self) -> &'a str {
        match *self {
            PaletteRow::Command { title, .. } => title,
            PaletteRow::Font { family } => family,
        }
    }

    pub(crate) fn shortcut(&self) -> &'a str {
        match *self {
            PaletteRow::Command { shortcut, .. } => shortcut,
            PaletteRow::Font { .. } => "",
        }
    }

    pub(crate) fn action(&self) -> Option<PaletteAction> {
        match *self {
            PaletteRow::Command { action, .. } => Some(action),
            PaletteRow::Font { .. } => None,
        }
    }
}

fn match_bonus(target: &[char], idx: usize, prev_match: bool) -> i32 {
    let consecutive = if prev_match { 5 } else { 0 };
    let boundary = if idx == 0 || !target[idx - 1].is_alphanumeric() { 10 } else { 0 };
    consecutive + boundary
}

pub(crate) fn fuzzy_score(query: &str, target: &str) -> Option<i32> {
    let query_lower: Vec<char> = query.to_lowercase().chars().collect();
    if query_lower.is_empty() {
        return Some(0);
    }
    let target_lower: Vec<char> = target.to_lowercase().chars().collect();
    let (mut qi, mut score, mut prev_match, mut first_pos) = (0, 0_i32, false, None);

    for (ti, &tc) in target_lower.iter().enumerate() {
        if qi < query_lower.len() && tc == query_lower[qi] {
            first_pos.get_or_insert(ti);
            score += match_bonus(&target_lower, ti, prev_match);
            prev_match = true;
            qi += 1;
        } else {
            prev_match = false;
        }
    }

    (qi == query_lower.len()).then(|| {
        score + first_pos.map_or(0, |pos| 20_i32.saturating_sub(pos as i32))
    })
}
