use super::SequenceTerminator;
use terminal_window::keyboard::{KeyLocation, NamedKey};

const NUMPAD_CHARS: &[(&str, &str)] = &[
    ("0", "57399"),
    ("1", "57400"),
    ("2", "57401"),
    ("3", "57402"),
    ("4", "57403"),
    ("5", "57404"),
    ("6", "57405"),
    ("7", "57406"),
    ("8", "57407"),
    ("9", "57408"),
    (".", "57409"),
    ("/", "57410"),
    ("*", "57411"),
    ("-", "57412"),
    ("+", "57413"),
    ("=", "57415"),
];

const NUMPAD_NAMED: &[(NamedKey, &str)] = &[
    (NamedKey::Enter, "57414"),
    (NamedKey::ArrowLeft, "57417"),
    (NamedKey::ArrowRight, "57418"),
    (NamedKey::ArrowUp, "57419"),
    (NamedKey::ArrowDown, "57420"),
    (NamedKey::PageUp, "57421"),
    (NamedKey::PageDown, "57422"),
    (NamedKey::Home, "57423"),
    (NamedKey::End, "57424"),
    (NamedKey::Insert, "57425"),
    (NamedKey::Delete, "57426"),
];

const NAMED_KITTY_CODES: &[(NamedKey, &str)] = &[
    (NamedKey::F13, "57376"),
    (NamedKey::F14, "57377"),
    (NamedKey::F15, "57378"),
    (NamedKey::F16, "57379"),
    (NamedKey::F17, "57380"),
    (NamedKey::F18, "57381"),
    (NamedKey::F19, "57382"),
    (NamedKey::F20, "57383"),
    (NamedKey::F21, "57384"),
    (NamedKey::F22, "57385"),
    (NamedKey::F23, "57386"),
    (NamedKey::F24, "57387"),
    (NamedKey::F25, "57388"),
    (NamedKey::F26, "57389"),
    (NamedKey::F27, "57390"),
    (NamedKey::F28, "57391"),
    (NamedKey::F29, "57392"),
    (NamedKey::F30, "57393"),
    (NamedKey::F31, "57394"),
    (NamedKey::F32, "57395"),
    (NamedKey::F33, "57396"),
    (NamedKey::F34, "57397"),
    (NamedKey::F35, "57398"),
    (NamedKey::ScrollLock, "57359"),
    (NamedKey::PrintScreen, "57361"),
    (NamedKey::Pause, "57362"),
    (NamedKey::ContextMenu, "57363"),
    (NamedKey::MediaPlay, "57428"),
    (NamedKey::MediaPause, "57429"),
    (NamedKey::MediaPlayPause, "57430"),
    (NamedKey::MediaStop, "57432"),
    (NamedKey::MediaFastForward, "57433"),
    (NamedKey::MediaRewind, "57434"),
    (NamedKey::MediaTrackNext, "57435"),
    (NamedKey::MediaTrackPrevious, "57436"),
    (NamedKey::MediaRecord, "57437"),
    (NamedKey::AudioVolumeDown, "57438"),
    (NamedKey::AudioVolumeUp, "57439"),
    (NamedKey::AudioVolumeMute, "57440"),
];

const NAMED_TILDE_CODES: &[(NamedKey, &str)] = &[
    (NamedKey::PageUp, "5"),
    (NamedKey::PageDown, "6"),
    (NamedKey::Insert, "2"),
    (NamedKey::Delete, "3"),
    (NamedKey::F5, "15"),
    (NamedKey::F6, "17"),
    (NamedKey::F7, "18"),
    (NamedKey::F8, "19"),
    (NamedKey::F9, "20"),
    (NamedKey::F10, "21"),
    (NamedKey::F11, "23"),
    (NamedKey::F12, "24"),
    (NamedKey::F13, "25"),
    (NamedKey::F14, "26"),
    (NamedKey::F15, "28"),
    (NamedKey::F16, "29"),
    (NamedKey::F17, "31"),
    (NamedKey::F18, "32"),
    (NamedKey::F19, "33"),
    (NamedKey::F20, "34"),
];

const NAMED_ONE_BASED: &[(NamedKey, char)] = &[
    (NamedKey::Home, 'H'),
    (NamedKey::End, 'F'),
    (NamedKey::ArrowLeft, 'D'),
    (NamedKey::ArrowRight, 'C'),
    (NamedKey::ArrowUp, 'A'),
    (NamedKey::ArrowDown, 'B'),
    (NamedKey::F1, 'P'),
    (NamedKey::F2, 'Q'),
    (NamedKey::F3, 'R'),
    (NamedKey::F4, 'S'),
];

pub(super) fn lookup_numpad_char(ch: &str) -> Option<&'static str> {
    NUMPAD_CHARS.iter().find(|(k, _)| *k == ch).map(|(_, v)| *v)
}

pub(super) fn lookup_numpad_named(named: NamedKey) -> Option<&'static str> {
    NUMPAD_NAMED.iter().find(|(k, _)| *k == named).map(|(_, v)| *v)
}

pub(super) fn lookup_named_kitty(named: NamedKey) -> Option<(&'static str, SequenceTerminator)> {
    if named == NamedKey::F3 {
        return Some(("13", SequenceTerminator::Normal('~')));
    }
    NAMED_KITTY_CODES
        .iter()
        .find(|(k, _)| *k == named)
        .map(|(_, v)| (*v, SequenceTerminator::Kitty))
}

pub(super) fn lookup_named_normal(
    named: NamedKey,
    one_based: &'static str,
) -> Option<(&'static str, SequenceTerminator)> {
    if let Some((_, ch)) = NAMED_ONE_BASED.iter().find(|(k, _)| *k == named) {
        return Some((one_based, SequenceTerminator::Normal(*ch)));
    }
    NAMED_TILDE_CODES
        .iter()
        .find(|(k, _)| *k == named)
        .map(|(_, v)| (*v, SequenceTerminator::Normal('~')))
}

pub(super) fn lookup_control_key(named: NamedKey) -> Option<&'static str> {
    match named {
        NamedKey::Tab => Some("9"),
        NamedKey::Enter => Some("13"),
        NamedKey::Escape => Some("27"),
        NamedKey::Space => Some("32"),
        NamedKey::Backspace => Some("127"),
        _ => None,
    }
}

pub(super) fn lookup_modifier_key(named: NamedKey, location: KeyLocation) -> Option<&'static str> {
    match (named, location) {
        (NamedKey::Shift, KeyLocation::Left) => Some("57441"),
        (NamedKey::Control, KeyLocation::Left) => Some("57442"),
        (NamedKey::Alt, KeyLocation::Left) => Some("57443"),
        (NamedKey::Super, KeyLocation::Left) => Some("57444"),
        (NamedKey::Hyper, KeyLocation::Left) => Some("57445"),
        (NamedKey::Meta, KeyLocation::Left) => Some("57446"),
        (NamedKey::Shift, _) => Some("57447"),
        (NamedKey::Control, _) => Some("57448"),
        (NamedKey::Alt, _) => Some("57449"),
        (NamedKey::Super, _) => Some("57450"),
        (NamedKey::Hyper, _) => Some("57451"),
        (NamedKey::Meta, _) => Some("57452"),
        (NamedKey::CapsLock, _) => Some("57358"),
        (NamedKey::NumLock, _) => Some("57360"),
        _ => None,
    }
}
