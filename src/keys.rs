//! Keyboard bindings: one table that both the key handler and the key hint in the footer read,
//! so the hint cannot name a key that does nothing or leave out one that does something.
//!
//! The bindings are fixed. They work in both windows, but not while a text field has focus.

use winit::keyboard::{Key, NamedKey};

use crate::command::Command;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trigger {
    Named(NamedKey),
    /// A printable key, upper or lower case.
    Char(char),
}

impl Trigger {
    fn matches(self, key: &Key) -> bool {
        match (self, key) {
            (Self::Named(n), Key::Named(k)) => n == *k,
            (Self::Char(c), Key::Character(s)) => {
                let mut chars = s.chars();
                chars.next().is_some_and(|k| k.eq_ignore_ascii_case(&c)) && chars.next().is_none()
            }
            _ => false,
        }
    }
}

pub struct Binding {
    /// The keys, each with the name the hint shows for it.
    pub keys: &'static [(Trigger, &'static str)],
    /// What the keys do, in the words of the user interface.
    pub action: &'static str,
    command: fn() -> Command,
}

impl Binding {
    /// The key names as the hint shows them, e.g. "U O".
    pub fn key_names(&self) -> String {
        let names: Vec<&str> = self.keys.iter().map(|(_, name)| *name).collect();
        names.join(" ")
    }
}

use Trigger::{Char, Named};

pub const BINDINGS: &[Binding] = &[
    Binding {
        keys: &[
            (Named(NamedKey::ArrowRight), "→"),
            (Named(NamedKey::ArrowDown), "↓"),
            (Named(NamedKey::PageDown), "Bild↓"),
            (Named(NamedKey::Space), "Leertaste"),
            (Named(NamedKey::Enter), "Enter"),
        ],
        action: "nächste Seite",
        command: || Command::NextPage,
    },
    Binding {
        keys: &[
            (Named(NamedKey::ArrowLeft), "←"),
            (Named(NamedKey::ArrowUp), "↑"),
            (Named(NamedKey::PageUp), "Bild↑"),
            (Named(NamedKey::Backspace), "Rücktaste"),
        ],
        action: "vorherige Seite",
        command: || Command::PrevPage,
    },
    Binding {
        keys: &[(Named(NamedKey::Home), "Pos1")],
        action: "erste Seite",
        command: || Command::FirstPage,
    },
    Binding {
        keys: &[(Named(NamedKey::End), "Ende")],
        action: "letzte Seite",
        command: || Command::LastPage,
    },
    Binding {
        keys: &[(Named(NamedKey::F5), "F5")],
        action: "Ausgabe starten",
        command: || Command::SetOutput(true),
    },
    // Esc ends the output and does nothing else (family decision 4: Esc keeps its meaning per
    // program, and the hint names it).
    Binding {
        keys: &[(Named(NamedKey::Escape), "Esc")],
        action: "Ausgabe beenden",
        command: || Command::SetOutput(false),
    },
    Binding {
        keys: &[(Char('f'), "F")],
        action: "Ausgabe umschalten",
        command: || Command::ToggleOutput,
    },
    Binding {
        keys: &[(Char('u'), "U"), (Char('o'), "O")],
        action: "Einzelseite / Übersicht",
        command: || Command::ToggleMode,
    },
    // Presenter remotes send "b" or "." for their black-screen button.
    Binding {
        keys: &[(Char('b'), "B"), (Char('.'), ".")],
        action: "Schwarz",
        command: || Command::ToggleBlack,
    },
    Binding {
        keys: &[(Char(']'), "]")],
        action: "nächste Datei",
        command: || Command::NextFile,
    },
    Binding {
        keys: &[(Char('['), "[")],
        action: "vorherige Datei",
        command: || Command::PrevFile,
    },
];

/// The command a pressed key stands for.
pub fn command(key: &Key) -> Option<Command> {
    BINDINGS
        .iter()
        .find(|b| b.keys.iter().any(|(trigger, _)| trigger.matches(key)))
        .map(|b| (b.command)())
}

/// All bindings in one line, e.g. "… · Esc Ausgabe beenden · …".
#[cfg(test)]
fn hint() -> String {
    let parts: Vec<String> = BINDINGS
        .iter()
        .map(|b| format!("{} {}", b.key_names(), b.action))
        .collect();
    parts.join(" · ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key_for(trigger: Trigger) -> Key {
        match trigger {
            Named(n) => Key::Named(n),
            Char(c) => Key::Character(c.to_string().into()),
        }
    }

    #[test]
    fn every_key_in_the_hint_triggers_the_command_named_beside_it() {
        for binding in BINDINGS {
            let expected = format!("{:?}", (binding.command)());
            for (trigger, name) in binding.keys {
                let got = command(&key_for(*trigger)).map(|c| format!("{c:?}"));
                assert_eq!(got.as_deref(), Some(expected.as_str()), "{name}");
            }
        }
    }

    #[test]
    fn no_key_is_bound_twice_and_no_name_is_used_twice() {
        let all: Vec<_> = BINDINGS.iter().flat_map(|b| b.keys.iter()).collect();
        for (i, (trigger, name)) in all.iter().enumerate() {
            for (other, other_name) in &all[i + 1..] {
                assert_ne!(trigger, other, "{name}");
                assert_ne!(name, other_name);
            }
        }
    }

    #[test]
    fn hint_names_every_key_including_the_ones_it_used_to_leave_out() {
        let hint = hint();
        for binding in BINDINGS {
            assert!(hint.contains(binding.action), "{}", binding.action);
            for (_, name) in binding.keys {
                assert!(hint.contains(name), "{name}");
            }
        }
        for part in [
            "→ ↓ Bild↓ Leertaste Enter nächste Seite",
            "Pos1 erste Seite",
            "Ende letzte Seite",
            "Esc Ausgabe beenden",
            "F Ausgabe umschalten",
            "U O Einzelseite / Übersicht",
            "B . Schwarz",
        ] {
            assert!(hint.contains(part), "{part} missing in: {hint}");
        }
    }

    #[test]
    fn letters_work_in_both_cases_and_other_keys_do_nothing() {
        let key = |s: &str| Key::Character(s.into());
        assert!(matches!(command(&key("B")), Some(Command::ToggleBlack)));
        assert!(matches!(command(&key("b")), Some(Command::ToggleBlack)));
        assert!(matches!(command(&key("U")), Some(Command::ToggleMode)));
        assert!(command(&key("x")).is_none());
        assert!(command(&key("bb")).is_none());
        assert!(command(&Key::Named(NamedKey::Tab)).is_none());
    }
}
