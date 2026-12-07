//! Helpers to read and fill the text fields of the screens.

use gpui_kit::{
  component::input::{InputState, TextareaState},
  *,
};

pub fn set_input(input: &Entity<InputState>, value: &str, window: &mut Window, cx: &mut App) {
  input.update(cx, |input, cx| input.set_value(value.to_owned(), window, cx));
}

pub fn set_area(area: &Entity<TextareaState>, value: &str, window: &mut Window, cx: &mut App) {
  area.update(cx, |area, cx| area.set_value(value.to_owned(), window, cx));
}

pub fn read_input(input: &Entity<InputState>, cx: &App) -> String {
  input.read(cx).value().trim().to_owned()
}

pub fn read_area(area: &Entity<TextareaState>, cx: &App) -> String {
  area.read(cx).value().trim().to_owned()
}
