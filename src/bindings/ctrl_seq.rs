use terminal_window::keyboard::{Key, ModifiersState};

/// Legacy (non-kitty) C0 byte for a ctrl+character combo.
pub fn ctrl_seq(key: &Key, text: &str, mods: ModifiersState) -> Option<u8> {
    if !mods.control_key() {
        return None;
    }

    let mut c = resolve_ctrl_char(key, text)?;
    let mut rest = mods & !(ModifiersState::CONTROL | ModifiersState::ALT);
    if rest.shift_key() && !c.is_ascii_uppercase() && c != '@' {
        rest &= !ModifiersState::SHIFT;
    }
    if c.is_ascii_uppercase() && !rest.shift_key() {
        c = c.to_ascii_lowercase();
    }
    if !rest.is_empty() {
        return None;
    }

    map_ctrl_byte(c)
}

fn resolve_ctrl_char(key: &Key, text: &str) -> Option<char> {
    if let Some(c) = single_ascii_char(text) {
        return Some(c);
    }
    let Key::Character(ch) = key else {
        return None;
    };
    single_ascii_char(ch)
}

fn single_ascii_char(s: &str) -> Option<char> {
    let mut it = s.chars();
    match (it.next(), it.next()) {
        (Some(c), None) if c.is_ascii() => Some(c),
        _ => None,
    }
}

fn map_ctrl_byte(c: char) -> Option<u8> {
    Some(match c {
        ' ' | '2' | '@' => 0x00,
        '3' => 0x1b,
        '4' | '\\' => 0x1c,
        '5' | ']' => 0x1d,
        '6' | '^' | '~' => 0x1e,
        '7' | '/' | '_' => 0x1f,
        '8' | '?' => 0x7f,
        '0' => b'0',
        '1' => b'1',
        '9' => b'9',
        'i' | 'm' => return None,
        c @ 'a'..='z' => (c as u8) - b'a' + 1,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use terminal_window::keyboard::NamedKey;

    #[test]
    fn ctrl_seq_map() {
        let ctrl = ModifiersState::CONTROL;
        let shift = ModifiersState::SHIFT;
        let alt = ModifiersState::ALT;
        let key = |s: &str| Key::Character(s.into());

        assert_eq!(ctrl_seq(&key("6"), "6", ctrl), Some(0x1e));
        assert_eq!(ctrl_seq(&key("/"), "/", ctrl), Some(0x1f));
        assert_eq!(ctrl_seq(&key("6"), "", ctrl), Some(0x1e));
        assert_eq!(ctrl_seq(&key("^"), "^", ctrl | shift), Some(0x1e));
        assert_eq!(ctrl_seq(&key("6"), "6", ctrl | alt), Some(0x1e));
        assert_eq!(ctrl_seq(&key("q"), "q", ctrl), Some(0x11));
        assert_eq!(ctrl_seq(&key("i"), "i", ctrl), None);
        assert_eq!(ctrl_seq(&key("m"), "m", ctrl), None);
        assert_eq!(ctrl_seq(&key("A"), "A", ctrl | shift), None);
        assert_eq!(ctrl_seq(&key("1"), "1", ctrl), Some(b'1'));
        assert_eq!(ctrl_seq(&key("6"), "6", ctrl | ModifiersState::SUPER), None);
        assert_eq!(ctrl_seq(&key("6"), "6", ModifiersState::empty()), None);
        assert_eq!(ctrl_seq(&Key::Named(NamedKey::Enter), "", ctrl), None);
    }
}
