use super::action::{Action, SearchAction};
use super::{BindingKey, BindingMode, KeyBinding};
use terminal_window::keyboard::Key::*;
use terminal_window::keyboard::NamedKey::*;
use terminal_window::keyboard::{Key, KeyLocation, ModifiersState};

pub(super) fn unix_key_bindings(
    use_navigation_key_bindings: bool,
    use_splits: bool,
) -> Vec<KeyBinding> {
    let mut key_bindings = unix_core_bindings();
    key_bindings.extend(unix_search_bindings());
    if use_navigation_key_bindings {
        key_bindings.extend(unix_nav_bindings());
    }
    if use_splits {
        key_bindings.extend(unix_split_bindings());
    }
    key_bindings
}

fn unix_core_bindings() -> Vec<KeyBinding> {
    bindings!(
        KeyBinding;
        "v", ModifiersState::CONTROL | ModifiersState::SHIFT, ~BindingMode::VI; Action::Paste;
        Key::Named(ArrowUp), ModifiersState::CONTROL | ModifiersState::SHIFT, ~BindingMode::ALT_SCREEN; Action::ScrollToPrevPrompt;
        Key::Named(ArrowDown), ModifiersState::CONTROL | ModifiersState::SHIFT, ~BindingMode::ALT_SCREEN; Action::ScrollToNextPrompt;
        "o", ModifiersState::CONTROL | ModifiersState::SHIFT, ~BindingMode::ALT_SCREEN; Action::CopyLastCommandOutput;
        "c", ModifiersState::CONTROL | ModifiersState::SHIFT; Action::Copy;
        "c", ModifiersState::CONTROL | ModifiersState::SHIFT, +BindingMode::VI; Action::ClearSelection;
        Key::Named(Insert), ModifiersState::SHIFT, ~BindingMode::VI; Action::PasteSelection;
        "0", ModifiersState::CONTROL; Action::ResetFontSize;
        "=", ModifiersState::CONTROL; Action::IncreaseFontSize;
        "+", ModifiersState::CONTROL; Action::IncreaseFontSize;
        "-", ModifiersState::CONTROL; Action::DecreaseFontSize;
        "n", ModifiersState::CONTROL | ModifiersState::SHIFT; Action::WindowCreateNew;
        ",", ModifiersState::CONTROL | ModifiersState::SHIFT; Action::ConfigEditor;
        "p", ModifiersState::CONTROL | ModifiersState::SHIFT; Action::OpenCommandPalette;
    )
}

fn unix_search_bindings() -> Vec<KeyBinding> {
    bindings!(
        KeyBinding;
        "f", ModifiersState::CONTROL | ModifiersState::SHIFT, ~BindingMode::SEARCH; Action::SearchForward;
        "b", ModifiersState::CONTROL | ModifiersState::SHIFT, ~BindingMode::SEARCH; Action::SearchBackward;
        "c", ModifiersState::CONTROL, +BindingMode::SEARCH; SearchAction::SearchCancel;
        "u", ModifiersState::CONTROL, +BindingMode::SEARCH; SearchAction::SearchClear;
        "w", ModifiersState::CONTROL, +BindingMode::SEARCH; SearchAction::SearchDeleteWord;
        "p", ModifiersState::CONTROL, +BindingMode::SEARCH; SearchAction::SearchHistoryPrevious;
        "n", ModifiersState::CONTROL, +BindingMode::SEARCH; SearchAction::SearchHistoryNext;
        Key::Named(ArrowUp), +BindingMode::SEARCH; SearchAction::SearchHistoryPrevious;
        Key::Named(ArrowDown), +BindingMode::SEARCH; SearchAction::SearchHistoryNext;
    )
}

fn unix_nav_bindings() -> Vec<KeyBinding> {
    bindings!(
        KeyBinding;
        "t", ModifiersState::CONTROL | ModifiersState::SHIFT; Action::TabCreateNew;
        Key::Named(Tab), ModifiersState::CONTROL; Action::SelectNextTab;
        Key::Named(Tab), ModifiersState::CONTROL | ModifiersState::SHIFT; Action::SelectPrevTab;
        "[", ModifiersState::CONTROL | ModifiersState::SHIFT; Action::SelectPrevTab;
        "]", ModifiersState::CONTROL | ModifiersState::SHIFT; Action::SelectNextTab;
        "w", ModifiersState::CONTROL | ModifiersState::SHIFT; Action::CloseCurrentSplitOrTab;
    )
}

fn unix_split_bindings() -> Vec<KeyBinding> {
    bindings!(
        KeyBinding;
        "r", ModifiersState::CONTROL | ModifiersState::SHIFT, ~BindingMode::SEARCH, ~BindingMode::VI; Action::SplitRight;
        "d", ModifiersState::CONTROL | ModifiersState::SHIFT, ~BindingMode::SEARCH, ~BindingMode::VI; Action::SplitDown;
        "]", ModifiersState::CONTROL | ModifiersState::SHIFT, ~BindingMode::SEARCH, ~BindingMode::VI; Action::SelectNextSplit;
        "[", ModifiersState::CONTROL | ModifiersState::SHIFT, ~BindingMode::SEARCH, ~BindingMode::VI; Action::SelectPrevSplit;
        Key::Named(ArrowUp), ModifiersState::CONTROL | ModifiersState::SHIFT | ModifiersState::ALT, ~BindingMode::SEARCH, ~BindingMode::VI; Action::MoveDividerUp;
        Key::Named(ArrowDown), ModifiersState::CONTROL | ModifiersState::SHIFT | ModifiersState::ALT, ~BindingMode::SEARCH, ~BindingMode::VI; Action::MoveDividerDown;
        Key::Named(ArrowLeft), ModifiersState::CONTROL | ModifiersState::SHIFT | ModifiersState::ALT, ~BindingMode::SEARCH, ~BindingMode::VI; Action::MoveDividerLeft;
        Key::Named(ArrowRight), ModifiersState::CONTROL | ModifiersState::SHIFT | ModifiersState::ALT, ~BindingMode::SEARCH, ~BindingMode::VI; Action::MoveDividerRight;
    )
}
