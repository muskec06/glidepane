//! Editing of a `field`: one line of text with a caret and a selection
//! anchor, both char indices. Pure functions; mod.rs applies them to the
//! field's bound text and runs `on change` / `on submit`.

/// The editable state of a field.
#[derive(Clone, Debug, PartialEq)]
pub struct Edit {
    pub text: String,
    pub caret: usize,
    pub anchor: usize,
}

/// What a key did.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    /// Not an editing key.
    Ignored,
    /// Caret or selection moved (or a copy).
    Moved,
    /// The text changed.
    Changed,
    /// Enter.
    Submit,
}

/// Longest text a field takes (paste and typing stop there).
pub const MAX_CHARS: usize = 4096;

impl Edit {
    pub fn new(text: String, caret: usize, anchor: usize) -> Edit {
        let n = text.chars().count();
        Edit { text, caret: caret.min(n), anchor: anchor.min(n) }
    }

    fn range(&self) -> (usize, usize) {
        (self.caret.min(self.anchor), self.caret.max(self.anchor))
    }

    /// The selected text.
    pub fn selected(&self) -> String {
        let (a, b) = self.range();
        self.text.chars().skip(a).take(b - a).collect()
    }

    /// Replaces the selection with `s` (control characters dropped).
    fn insert(&mut self, s: &str) {
        let (a, b) = self.range();
        let mut chars: Vec<char> = self.text.chars().collect();
        let room = MAX_CHARS.saturating_sub(chars.len() - (b - a));
        let new: Vec<char> = s.chars().filter(|c| !c.is_control()).take(room).collect();
        let n = new.len();
        chars.splice(a..b, new);
        self.text = chars.into_iter().collect();
        self.caret = a + n;
        self.anchor = self.caret;
    }

    /// Applies a key (names as in `Ui::key`); `clipboard` is read by
    /// `Ctrl+v` and written by `Ctrl+c` and `Ctrl+x`.
    pub fn key(&mut self, key: &str, clipboard: &mut String) -> Outcome {
        let before = self.clone();
        let n = self.text.chars().count();
        let (a, b) = self.range();
        let (shift, name) = match key.strip_prefix("Shift+") {
            Some(k) => (true, k),
            None => (false, key),
        };
        let to = |e: &mut Edit, pos: usize, collapse: usize| {
            e.caret = if shift || a == b { pos } else { collapse };
            if !shift {
                e.anchor = e.caret;
            }
        };
        match name {
            "Enter" => return Outcome::Submit,
            "Space" => self.insert(" "),
            "Backspace" if a == b && a > 0 => {
                self.anchor = a - 1;
                self.insert("");
            }
            "Delete" if a == b && b < n => {
                self.anchor = b + 1;
                self.insert("");
            }
            "Backspace" | "Delete" => self.insert(""),
            "ArrowLeft" => to(self, self.caret.saturating_sub(1), a),
            "ArrowRight" => to(self, (self.caret + 1).min(n), b),
            "Home" | "ArrowUp" => to(self, 0, 0),
            "End" | "ArrowDown" => to(self, n, n),
            "Ctrl+a" => {
                self.anchor = 0;
                self.caret = n;
            }
            "Ctrl+c" | "Ctrl+x" => {
                if a == b {
                    return Outcome::Ignored;
                }
                *clipboard = self.selected();
                if name == "Ctrl+x" {
                    self.insert("");
                } else {
                    return Outcome::Moved;
                }
            }
            "Ctrl+v" => self.insert(&clipboard.clone()),
            k if !shift && k.chars().count() == 1 => self.insert(k),
            _ => return Outcome::Ignored,
        }
        if self.text != before.text {
            Outcome::Changed
        } else if *self != before {
            Outcome::Moved
        } else {
            Outcome::Ignored
        }
    }
}

/// The char index whose boundary is nearest to `x`; `advance(i)` is the
/// width of the first `i` chars.
pub fn caret_at(n: usize, x: f64, mut advance: impl FnMut(usize) -> f64) -> usize {
    let mut best = (0, f64::INFINITY);
    for i in 0..=n {
        let d = (advance(i) - x).abs();
        if d < best.1 {
            best = (i, d);
        }
    }
    best.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(text: &str, caret: usize, keys: &[&str]) -> Edit {
        let mut e = Edit::new(text.into(), caret, caret);
        let mut clip = String::new();
        for k in keys {
            e.key(k, &mut clip);
        }
        e
    }

    #[test]
    fn typing_and_deleting() {
        let e = run("", 0, &["h", "i", "Space", "ü", "Backspace", "!"]);
        assert_eq!((e.text.as_str(), e.caret), ("hi !", 4));
        let e = run("abc", 1, &["Delete", "ArrowRight", "Delete", "Home", "Backspace"]);
        assert_eq!((e.text.as_str(), e.caret), ("ac", 0), "Delete at the end and Backspace at the start do nothing");
        let e = run("abc", 3, &["\u{7}", "Shift+x", "Escape"]);
        assert_eq!(e.text, "abc", "control chars, shifted names and other keys do nothing");
    }

    #[test]
    fn selection_copy_cut_paste() {
        let e = run("hello world", 0, &["Shift+End", "x"]);
        assert_eq!(e.text, "x");
        let e = run("hello world", 5, &["Shift+Home", "Ctrl+x", "End", "Ctrl+v", "Ctrl+v"]);
        assert_eq!((e.text.as_str(), e.caret), (" worldhellohello", 16));
        let e = run("abcd", 1, &["Shift+ArrowRight", "Shift+ArrowRight", "ArrowLeft"]);
        assert_eq!((e.caret, e.anchor), (1, 1), "an arrow collapses the selection to its side");
        let mut e = Edit::new("abc".into(), 0, 0);
        assert_eq!(e.key("Ctrl+a", &mut String::new()), Outcome::Moved);
        assert_eq!(e.selected(), "abc");
        assert_eq!(e.key("Enter", &mut String::new()), Outcome::Submit);
    }

    #[test]
    fn length_limit_and_caret_at() {
        let mut clip = "y".repeat(MAX_CHARS + 10);
        let mut e = Edit::new("x".into(), 1, 1);
        e.key("Ctrl+v", &mut clip);
        assert_eq!(e.text.chars().count(), MAX_CHARS);
        assert_eq!(caret_at(4, 13.0, |i| i as f64 * 10.0), 1);
        assert_eq!(caret_at(4, 16.0, |i| i as f64 * 10.0), 2);
        assert_eq!(caret_at(4, 99.0, |i| i as f64 * 10.0), 4);
    }
}
