use super::action::{Action, Program, SearchAction};

const NAMED_ACTIONS: &[(&str, fn() -> Action)] = &[
    ("paste", || Action::Paste),
    ("quit", || Action::Quit),
    ("copy", || Action::Copy),
    ("selectall", || Action::SelectAll),
    ("searchforward", || Action::SearchForward),
    ("searchbackward", || Action::SearchBackward),
    ("searchconfirm", || Action::Search(SearchAction::SearchConfirm)),
    ("searchcancel", || Action::Search(SearchAction::SearchCancel)),
    ("searchclear", || Action::Search(SearchAction::SearchClear)),
    ("searchfocusnext", || Action::Search(SearchAction::SearchFocusNext)),
    ("searchfocusprevious", || Action::Search(SearchAction::SearchFocusPrevious)),
    ("searchdeleteword", || Action::Search(SearchAction::SearchDeleteWord)),
    ("searchhistorynext", || Action::Search(SearchAction::SearchHistoryNext)),
    ("searchhistoryprevious", || Action::Search(SearchAction::SearchHistoryPrevious)),
    ("clearhistory", || Action::ClearHistory),
    ("resetfontsize", || Action::ResetFontSize),
    ("increasefontsize", || Action::IncreaseFontSize),
    ("decreasefontsize", || Action::DecreaseFontSize),
    ("createwindow", || Action::WindowCreateNew),
    ("togglequake", || Action::ToggleQuake),
    ("scrolltoprevprompt", || Action::ScrollToPrevPrompt),
    ("scrolltonextprompt", || Action::ScrollToNextPrompt),
    ("copylastcommandoutput", || Action::CopyLastCommandOutput),
    ("createtab", || Action::TabCreateNew),
    ("movecurrenttabtoprev", || Action::MoveCurrentTabToPrev),
    ("movecurrenttabtonext", || Action::MoveCurrentTabToNext),
    ("closetab", || Action::TabCloseCurrent),
    ("closesplitortab", || Action::CloseCurrentSplitOrTab),
    ("closeunfocusedtabs", || Action::TabCloseUnfocused),
    ("openconfigeditor", || Action::ConfigEditor),
    ("selectprevtab", || Action::SelectPrevTab),
    ("selectnexttab", || Action::SelectNextTab),
    ("selectlasttab", || Action::SelectLastTab),
    ("receivechar", || Action::ReceiveChar),
    ("scrollpageup", || Action::ScrollPageUp),
    ("scrollpagedown", || Action::ScrollPageDown),
    ("scrollhalfpageup", || Action::ScrollHalfPageUp),
    ("scrollhalfpagedown", || Action::ScrollHalfPageDown),
    ("scrolltotop", || Action::ScrollToTop),
    ("scrolltobottom", || Action::ScrollToBottom),
    ("splitright", || Action::SplitRight),
    ("splitdown", || Action::SplitDown),
    ("selectnextsplit", || Action::SelectNextSplit),
    ("selectprevsplit", || Action::SelectPrevSplit),
    ("selectnextsplitortab", || Action::SelectNextSplitOrTab),
    ("selectprevsplitortab", || Action::SelectPrevSplitOrTab),
    ("movedividerup", || Action::MoveDividerUp),
    ("movedividerdown", || Action::MoveDividerDown),
    ("movedividerleft", || Action::MoveDividerLeft),
    ("movedividerright", || Action::MoveDividerRight),
    ("togglevimode", || Action::ToggleViMode),
    ("toggleappearancetheme", || Action::ToggleAppearanceTheme),
    ("togglefullscreen", || Action::ToggleFullscreen),
    ("opencommandpalette", || Action::OpenCommandPalette),
    ("none", || Action::None),
];

impl From<String> for Action {
    fn from(action: String) -> Action {
        let lower = action.to_lowercase();
        if let Some((_, ctor)) = NAMED_ACTIONS.iter().find(|(name, _)| *name == lower) {
            return ctor();
        }
        parse_param_action(&lower).unwrap_or(Action::None)
    }
}

fn parse_param_action(action: &str) -> Option<Action> {
    if let Some(arg) = extract_call_arg(action, "selecttab") {
        return Some(Action::SelectTab(arg.parse().unwrap_or(0)));
    }
    if let Some(arg) = extract_call_arg(action, "run") {
        return Some(Action::Run(parse_program(arg)));
    }
    if let Some(arg) = extract_call_arg(action, "scroll") {
        return Some(Action::Scroll(arg.parse().unwrap_or(1)));
    }
    None
}

fn parse_program(cmd: &str) -> Program {
    if cmd.contains(' ') {
        let mut parts: Vec<String> = cmd.split(' ').map(String::from).collect();
        let program = parts.remove(0);
        Program::WithArgs { program, args: parts }
    } else {
        Program::Just(cmd.to_string())
    }
}

fn extract_call_arg<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let prefix = format!("{name}(");
    let (_, rest) = text.split_once(&prefix)?;
    let (inner, _) = rest.split_once(')')?;
    if inner.is_empty() || inner.contains('(') {
        return None;
    }
    Some(inner)
}
