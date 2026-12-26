use crate::crosswords::vi_mode::ViMotion;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FontSizeAction {
    Increase,
    Decrease,
    Reset,
}

/// Mouse binding specific actions.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum MouseAction {
    ExpandSelection,
}

impl From<MouseAction> for Action {
    fn from(action: MouseAction) -> Self {
        Self::Mouse(action)
    }
}

/// Search mode specific actions.
#[allow(clippy::enum_variant_names)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum SearchAction {
    SearchFocusNext,
    SearchFocusPrevious,
    SearchConfirm,
    SearchCancel,
    SearchClear,
    SearchDeleteWord,
    SearchHistoryPrevious,
    SearchHistoryNext,
}

impl From<SearchAction> for Action {
    fn from(action: SearchAction) -> Self {
        Self::Search(action)
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
#[allow(unused)]
pub enum Program {
    Just(String),
    WithArgs { program: String, args: Vec<String> },
}

impl Program {
    pub fn program(&self) -> &str {
        match self {
            Program::Just(program) => program,
            Program::WithArgs { program, .. } => program,
        }
    }

    pub fn args(&self) -> &[String] {
        match self {
            Program::Just(_) => &[],
            Program::WithArgs { args, .. } => args,
        }
    }
}

/// Vi mode specific actions.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ViAction {
    ToggleNormalSelection,
    ToggleLineSelection,
    ToggleBlockSelection,
    ToggleSemanticSelection,
    CenterAroundViCursor,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Esc(String),
    Run(Program),
    Scroll(i32),
    Hint(std::rc::Rc<terminal_backend::config::hints::Hint>),
    ViMotion(ViMotion),
    Vi(ViAction),
    Mouse(MouseAction),
    Paste,
    Copy,
    PasteSelection,
    IncreaseFontSize,
    DecreaseFontSize,
    ResetFontSize,
    ScrollPageUp,
    ScrollPageDown,
    ScrollHalfPageUp,
    ScrollHalfPageDown,
    ScrollToTop,
    ScrollToBottom,
    ClearHistory,
    #[allow(dead_code)]
    Hide,
    #[cfg(target_os = "macos")]
    #[allow(dead_code)]
    HideOtherApplications,
    #[allow(dead_code)]
    Minimize,
    Quit,
    ClearLogNotice,
    #[allow(dead_code)]
    WindowCreateNew,
    ConfigEditor,
    TabCreateNew,
    MoveCurrentTabToPrev,
    MoveCurrentTabToNext,
    SelectNextTab,
    SelectPrevTab,
    TabCloseCurrent,
    CloseCurrentSplitOrTab,
    TabCloseUnfocused,
    #[allow(dead_code)]
    ToggleFullscreen,
    ClearSelection,
    SelectAll,
    ToggleQuake,
    ScrollToPrevPrompt,
    ScrollToNextPrompt,
    CopyLastCommandOutput,
    ToggleViMode,
    ToggleAppearanceTheme,
    SelectTab(usize),
    SelectLastTab,
    Search(SearchAction),
    SearchForward,
    SearchBackward,
    SplitRight,
    SplitDown,
    SelectNextSplit,
    SelectPrevSplit,
    SelectNextSplitOrTab,
    SelectPrevSplitOrTab,
    MoveDividerUp,
    MoveDividerDown,
    MoveDividerLeft,
    MoveDividerRight,
    OpenCommandPalette,
    ReceiveChar,
    None,
}

impl From<&'static str> for Action {
    fn from(s: &'static str) -> Action {
        Action::Esc(s.into())
    }
}

impl From<ViMotion> for Action {
    fn from(motion: ViMotion) -> Self {
        Self::ViMotion(motion)
    }
}

impl From<ViAction> for Action {
    fn from(action: ViAction) -> Self {
        Self::Vi(action)
    }
}
