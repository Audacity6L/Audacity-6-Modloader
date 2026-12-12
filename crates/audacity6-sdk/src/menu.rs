//! A reusable list menu: title, rows, selection with wrap-around, drawn with [`Ui`](crate::easy::Ui).
//!
//! Input is passed in, so each mod picks its keys. Avoid the arrow keys: in GTA VI the up arrow opens the phone.
//! [`ListMenu::poll_numpad`] reads Numpad 8 / 2 / 5.

use crate::easy::{Key, Ui, is_key_just_pressed};

/// Colors and placement of a [`ListMenu`] (screen fractions, RGBA).
#[derive(Clone, Copy, Debug)]
pub struct MenuStyle {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub row: f32,
    pub panel: u32,
    pub accent: u32,
    pub text: u32,
}

impl Default for MenuStyle {
    fn default() -> Self {
        MenuStyle {
            x: 0.40,
            y: 0.35,
            width: 0.20,
            row: 0.035,
            panel: 0x141419F2,
            accent: 0x2A9CFFFF,
            text: 0xFFFFFFFF,
        }
    }
}

/// What a frame of input did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuInput {
    None,
    Moved,
    Chosen(usize),
}

/// A list menu that is either open or closed.
#[derive(Clone, Debug, Default)]
pub struct ListMenu {
    pub title: String,
    pub rows: Vec<String>,
    pub selected: usize,
    pub open: bool,
    pub style: MenuStyle,
}

impl ListMenu {
    pub fn new(title: &str, rows: Vec<String>) -> ListMenu {
        ListMenu {
            title: title.to_owned(),
            rows,
            ..ListMenu::default()
        }
    }

    pub fn toggle(&mut self) {
        self.open = !self.open;
        self.clamp();
    }

    /// Replaces the rows, keeping the selection in range.
    pub fn set_rows(&mut self, rows: Vec<String>) {
        self.rows = rows;
        self.clamp();
    }

    fn clamp(&mut self) {
        self.selected = self.selected.min(self.rows.len().saturating_sub(1));
    }

    /// Applies one frame of input; nothing happens while closed or empty.
    pub fn input(&mut self, up: bool, down: bool, select: bool) -> MenuInput {
        let n = self.rows.len();
        if !self.open || n == 0 {
            return MenuInput::None;
        }
        if select {
            return MenuInput::Chosen(self.selected);
        }
        if down {
            self.selected = (self.selected + 1) % n;
            return MenuInput::Moved;
        }
        if up {
            self.selected = (self.selected + n - 1) % n;
            return MenuInput::Moved;
        }
        MenuInput::None
    }

    /// [`ListMenu::input`] with Numpad 8 (up), Numpad 2 (down), Numpad 5 (select).
    pub fn poll_numpad(&mut self) -> MenuInput {
        let (up, down, select) = (
            is_key_just_pressed(Key::Num8),
            is_key_just_pressed(Key::Num2),
            is_key_just_pressed(Key::Num5),
        );
        self.input(up, down, select)
    }

    /// Draws the menu if open (call every tick).
    pub fn draw(&self) {
        if !self.open {
            return;
        }
        let s = self.style;
        Ui::draw_box(
            s.x,
            s.y,
            s.width,
            s.row * (self.rows.len() as f32 + 1.0),
            s.panel,
        );
        Ui::draw_box(s.x, s.y, s.width, 0.003, s.accent);
        Ui::draw_text(
            &self.title,
            s.x + s.width / 2.0,
            s.y + 0.008,
            0.016,
            s.accent,
            1,
        );
        for (i, r) in self.rows.iter().enumerate() {
            let ry = s.y + s.row * (i as f32 + 1.0);
            if i == self.selected {
                Ui::draw_box(
                    s.x + 0.005,
                    ry,
                    s.width - 0.01,
                    s.row - 0.005,
                    s.accent & 0xFFFF_FF55,
                );
            }
            Ui::draw_text(r, s.x + s.width / 2.0, ry + 0.007, 0.014, s.text, 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn menu() -> ListMenu {
        let mut m = ListMenu::new("t", vec!["a".into(), "b".into(), "c".into()]);
        m.open = true;
        m
    }

    #[test]
    fn navigation_wraps_both_ways() {
        let mut m = menu();
        assert_eq!(m.input(true, false, false), MenuInput::Moved);
        assert_eq!(m.selected, 2);
        m.input(false, true, false);
        assert_eq!(m.selected, 0);
        assert_eq!(m.input(false, false, true), MenuInput::Chosen(0));
    }

    #[test]
    fn closed_or_empty_menus_ignore_input() {
        let mut m = menu();
        m.toggle();
        assert_eq!(m.input(false, true, true), MenuInput::None);
        let mut e = ListMenu::new("e", vec![]);
        e.open = true;
        assert_eq!(e.input(false, true, true), MenuInput::None);
    }

    #[test]
    fn fewer_rows_keep_the_selection_in_range() {
        let mut m = menu();
        m.selected = 2;
        m.set_rows(vec!["x".into()]);
        assert_eq!(m.selected, 0);
    }
}
