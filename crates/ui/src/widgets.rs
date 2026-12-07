//! Small pieces shared by several screens.

use std::path::PathBuf;

use crate::theme::{avatar_color, colors, Colors, FONT_SIZE, FONT_SIZE_SM};
use gpui_kit::{
  component::{
    h_flex,
    input::{Input, InputState, Textarea, TextareaState},
    label::Label,
    tooltip::Tooltip,
    v_flex, ActiveTheme, Icon, IconName,
  },
  prelude::FluentBuilder as _,
  *,
};

/// Width of the app list on the left.
pub const SIDEBAR_WIDTH: f32 = 240.;
/// Width of the activity bar, the strip of icon buttons on the far left.
pub const ACTIVITY_BAR_WIDTH: f32 = 56.;

fn counter(length: usize, limit: Option<usize>, cx: &App) -> Option<impl IntoElement> {
  let limit = limit?;
  let theme = cx.theme();
  let color = if length > limit { theme.danger } else { theme.muted_foreground };
  Some(div().text_xs().text_color(color).child(format!("{length}/{limit}")))
}

pub(crate) struct FieldLabel {
  text: SharedString,
  required: bool,
}

impl From<SharedString> for FieldLabel {
  fn from(text: SharedString) -> Self {
    Self { text, required: false }
  }
}

pub(crate) fn required(text: SharedString) -> FieldLabel {
  FieldLabel { text, required: true }
}

pub(crate) fn required_mark(cx: &App) -> impl IntoElement {
  div().text_color(colors(cx).danger).child("*")
}

fn labelled(id: EntityId, label: FieldLabel, counter: Option<impl IntoElement>, input: impl IntoElement, cx: &App) -> impl IntoElement {
  let title = h_flex().gap_1().child(Label::new(label.text).id(("field-label", id))).children(label.required.then(|| required_mark(cx)));
  v_flex().gap_1().child(h_flex().justify_between().child(title).children(counter)).child(input)
}

/// A one-line field. `limit` shows a live character counter.
pub fn text_field(label: impl Into<FieldLabel>, input: &Entity<InputState>, limit: Option<usize>, cx: &App) -> impl IntoElement {
  let length = input.read(cx).value().chars().count();
  labelled(input.entity_id(), label.into(), counter(length, limit, cx), Input::new(input), cx)
}

/// A multi-line field.
pub fn area_field(label: impl Into<FieldLabel>, input: &Entity<TextareaState>, limit: Option<usize>, cx: &App) -> impl IntoElement {
  let length = input.read(cx).value().chars().count();
  labelled(input.entity_id(), label.into(), counter(length, limit, cx), Textarea::new(input), cx)
}

pub(crate) fn centered_with_width(child: impl IntoElement, width: impl Into<Length>) -> Div {
  h_flex().w_full().justify_center().child(div().w_full().min_w_0().max_w(width.into()).px_6().child(child))
}

/// A bordered group: a title with an optional hint on the left and an optional action on the right, then the body.
pub fn card(title: impl Into<SharedString>, hint: Option<SharedString>, action: Option<AnyElement>, body: impl IntoElement, c: &Colors) -> Div {
  v_flex()
    .w_full()
    .gap_2()
    .p_4()
    .rounded_lg()
    .border_1()
    .border_color(c.border)
    .child(
      h_flex()
        .w_full()
        .gap_3()
        .flex_wrap()
        .items_center()
        .child(
          v_flex()
            .flex_1()
            .flex_basis(rems(10.))
            .min_w_0()
            .child(div().font_weight(FontWeight::SEMIBOLD).child(title.into()))
            .children(hint.map(|hint| div().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(hint))),
        )
        .children(action),
    )
    .child(body)
}

/// A settings row: the name and what it does on the left, the control on the right, a line under it.
pub fn setting_row(title: impl Into<SharedString>, description: Option<SharedString>, control: impl IntoElement, cx: &App) -> Div {
  let c = colors(cx);
  h_flex()
    .w_full()
    .gap_3()
    .flex_wrap()
    .py_3()
    .items_center()
    .justify_between()
    .border_b_1()
    .border_color(c.border)
    .child(
      v_flex()
        .flex_1()
        .flex_basis(rems(12.))
        .min_w_0()
        .gap_0p5()
        .child(div().font_weight(FontWeight::MEDIUM).child(title.into()))
        .children(description.map(|text| div().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(text))),
    )
    .child(div().max_w_full().child(control))
}

/// A square icon button of the activity bar. The Kit's `Button` fixes its icon at a small size, so this draws the icon itself.
pub fn rail_button(
  id: &'static str,
  icon: IconName,
  tooltip: SharedString,
  selected: bool,
  cx: &App,
  on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
  let c = colors(cx);
  let hover = c.rail_hover;
  div()
    .id(id)
    .size_10()
    .flex()
    .flex_none()
    .items_center()
    .justify_center()
    .rounded_md()
    .cursor_pointer()
    .text_color(if selected { c.text } else { c.rail_text })
    .when(selected, |button| button.bg(hover))
    .hover(move |button| button.bg(hover))
    .child(Icon::new(icon).size_5())
    .tooltip(move |window, cx| Tooltip::new(tooltip.clone()).build(window, cx))
    .on_click(on_click)
}

/// An app's avatar: its icon when it is known, else its first letter on a tinted square in a color that is always the same
/// for the same app. The chosen app has a ring around its icon (when `ring`) or a filled square for its letter.
pub fn app_avatar(id: &str, name: &str, selected: bool, ring: bool, icon: Option<&PathBuf>, cx: &App) -> Div {
  let color = avatar_color(id);
  let accent = colors(cx).accent;
  let base = div().size_8().flex().flex_none().items_center().justify_center().rounded_lg();
  match icon {
    Some(path) => base
      .border_2()
      .border_color(if selected && ring { accent } else { gpui_kit::transparent_black() })
      .overflow_hidden()
      .child(img(path.clone()).size_full().rounded_md().object_fit(ObjectFit::Cover)),
    None => {
      let letter: String = name.chars().take(1).flat_map(char::to_uppercase).collect();
      base
        .text_size(FONT_SIZE)
        .font_weight(FontWeight::SEMIBOLD)
        .when(ring, |avatar| avatar.border_2().border_color(if selected { accent } else { gpui_kit::transparent_black() }))
        .when(selected, |avatar| avatar.bg(color).text_color(white()))
        .when(!selected, |avatar| avatar.bg(color.opacity(0.2)).text_color(color))
        .child(letter)
    }
  }
}

/// One row of a sidebar list: chosen rows are tinted, others light up when hovered.
pub fn list_row(id: impl Into<ElementId>, selected: bool, cx: &App) -> Stateful<Div> {
  let c = colors(cx);
  h_flex()
    .id(id)
    .w_full()
    .px_2()
    .gap_3()
    .items_center()
    .rounded_md()
    .cursor_pointer()
    .text_size(FONT_SIZE)
    .when(selected, |row| row.bg(c.selected))
    .when(!selected, |row| row.hover(move |row| row.bg(c.hover)))
}
