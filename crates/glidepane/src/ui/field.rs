//! Editing of a `field`: one line of text with a caret and a selection
//! anchor, both char indices that the caret moves between by grapheme
//! clusters (`stops`). Pure functions; mod.rs applies them to the
//! field's bound text and runs `on change` / `on submit`.

/// The editable state of a field.
#[derive(Clone, Debug, PartialEq)]
pub struct Edit {
    pub text: String,
    pub caret: usize,
    pub anchor: usize,
    /// Char indices the caret may stop at (grapheme edges), sorted; empty:
    /// every char.
    pub stops: Vec<usize>,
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
        Edit { text, caret: caret.min(n), anchor: anchor.min(n), stops: vec![] }
    }

    /// The same edit moving by `stops` (see [`Edit::stops`]).
    pub fn with_stops(mut self, stops: Vec<usize>) -> Edit {
        self.stops = stops;
        self
    }

    /// The stop before `i` (or 0).
    fn prev(&self, i: usize) -> usize {
        if self.stops.is_empty() {
            return i.saturating_sub(1);
        }
        self.stops.iter().rev().copied().find(|&s| s < i).unwrap_or(0)
    }

    /// The stop after `i` (or `n`).
    fn next(&self, i: usize, n: usize) -> usize {
        if self.stops.is_empty() {
            return (i + 1).min(n);
        }
        self.stops.iter().copied().find(|&s| s > i).unwrap_or(n).min(n)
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
                self.anchor = self.prev(a);
                self.insert("");
            }
            "Delete" if a == b && b < n => {
                self.anchor = self.next(b, n);
                self.insert("");
            }
            "Backspace" | "Delete" => self.insert(""),
            "ArrowLeft" => {
                let p = self.prev(self.caret);
                to(self, p, a)
            }
            "ArrowRight" => {
                let p = self.next(self.caret, n);
                to(self, p, b)
            }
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
            // a character, or text from an input method (key names are ASCII)
            k if !shift && !k.starts_with("Ctrl+") && (k.chars().count() == 1 || !k.is_ascii()) => self.insert(k),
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

/// The caret stop nearest to `x` among `(char index, x)` stops.
pub fn caret_at(stops: &[(usize, f32)], x: f64) -> usize {
    let mut best = (0, f64::INFINITY);
    for &(i, sx) in stops {
        let d = (sx as f64 - x).abs();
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
        let stops: Vec<(usize, f32)> = (0..=4).map(|i| (i, i as f32 * 10.0)).collect();
        assert_eq!(caret_at(&stops, 13.0), 1);
        assert_eq!(caret_at(&stops, 16.0), 2);
        assert_eq!(caret_at(&stops, 99.0), 4);
    }

    #[test]
    fn graphemes_move_and_delete_whole() {
        // "e" + combining acute, then a thumbs-up with a skin tone: 2 + 2 chars
        let text = "ae\u{301}\u{1f44d}\u{1f3fd}b";
        let stops = vec![0, 1, 3, 5, 6];
        let mut clip = String::new();
        let mut e = Edit::new(text.into(), 5, 5).with_stops(stops.clone());
        e.key("Backspace", &mut clip);
        assert_eq!(e.text, "ae\u{301}b", "the emoji goes as one");
        let mut e = Edit::new(text.into(), 1, 1).with_stops(stops.clone());
        e.key("ArrowRight", &mut clip);
        assert_eq!(e.caret, 3);
        e.key("Delete", &mut clip);
        assert_eq!(e.text, "ae\u{301}b");
        let mut e = Edit::new(String::new(), 0, 0);
        e.key("\u{1f44d}\u{1f3fd}", &mut clip);
        assert_eq!(e.text, "\u{1f44d}\u{1f3fd}", "text from an input method is typed");
        e.key("Ctrl+\u{e9}", &mut clip);
        assert_eq!(e.text.chars().count(), 2);
    }
}
