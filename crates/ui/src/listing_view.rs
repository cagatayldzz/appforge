//! The store listing screen: the listing of each store (all stacked, or one), what differs between them, and the sidebar buttons.

use crate::{
  i18n::{tr, trf},
  theme::{colors, FONT_SIZE_SM},
  workspace::{ListingTab, Platform, Workspace},
};
use gpui_kit::{
  component::{
    button::{Button, ButtonVariants as _},
    h_flex,
    input::{Input, Textarea},
    scroll::ScrollableElement as _,
    tab::{Tab, TabBar},
    v_flex, Disableable as _, Icon, IconName, Sizable as _,
  },
  *,
};

/// The most each store allows in the name and the full description.
pub(crate) const NAME_LIMIT: usize = 30;
pub(crate) const DESCRIPTION_LIMIT: usize = 4000;
/// The short description is the subtitle on the App Store (30 characters) and the short description on Google Play (80).
pub(crate) fn short_description_limit(platform: Platform) -> usize {
  match platform {
    Platform::Ios => 30,
    Platform::Android => 80,
  }
}

/// The store logo of a platform.
pub(crate) fn platform_logo(platform: Platform) -> Icon {
  Icon::empty().path(match platform {
    Platform::Ios => crate::APPLE_ICON,
    Platform::Android => crate::ANDROID_ICON,
  })
}

/// The fields of the listing form; each has its own All / iOS / Android tab.
#[derive(Clone, Copy)]
pub(crate) enum ListingField {
  Name,
  Short,
  Description,
  Image,
}

impl ListingField {
  fn index(self) -> usize {
    self as usize
  }

  fn id(self) -> &'static str {
    match self {
      Self::Name => "name",
      Self::Short => "short",
      Self::Description => "description",
      Self::Image => "image",
    }
  }
}

impl Workspace {
  /// The listing form: each field once, with its own tab to show the iOS and the Android value stacked or one of them.
  pub(crate) fn render_listing(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
    let body = v_flex()
      .w_full()
      .py_6()
      .gap_6()
      .child(self.text_field_row(ListingField::Name, cx))
      .child(self.text_field_row(ListingField::Short, cx))
      .child(self.text_field_row(ListingField::Description, cx))
      .child(self.image_field_row(cx));
    let history = self.render_history(cx);
    // The form on the left; the timeline of versions in the free space on the right (below the form on a narrow window).
    v_flex().id("listing").flex_1().min_h_0().overflow_y_scrollbar().child(
      h_flex()
        .w_full()
        .px_6()
        .gap_6()
        .flex_wrap()
        .items_start()
        .child(div().flex_1().flex_basis(rems(28.)).max_w(rems(44.)).child(body))
        .child(div().w(rems(22.)).flex_none().py_6().child(history)),
    )
  }

  /// The values of a field: stacked inside one border when both stores show, plain when there is one.
  fn grouped(values: Vec<AnyElement>, c: &crate::theme::Colors) -> AnyElement {
    if values.len() > 1 {
      v_flex().w_full().gap_3().p_3().rounded_lg().border_1().border_color(c.border).children(values).into_any_element()
    } else {
      v_flex().w_full().gap_2().children(values).into_any_element()
    }
  }

  /// The platforms a field shows.
  fn shown(&self, field: ListingField) -> Vec<Platform> {
    match self.field_tabs[field.index()] {
      ListingTab::All => vec![Platform::Ios, Platform::Android],
      ListingTab::Ios => vec![Platform::Ios],
      ListingTab::Android => vec![Platform::Android],
    }
  }

  /// The mini tab of a field.
  fn field_tab(&self, field: ListingField, cx: &mut Context<Self>) -> impl IntoElement {
    let l = self.settings.language;
    let workspace = cx.entity();
    TabBar::new(SharedString::from(format!("field-tab-{}", field.id())))
      .segmented()
      .small()
      .selected_index(match self.field_tabs[field.index()] {
        ListingTab::All => 0,
        ListingTab::Ios => 1,
        ListingTab::Android => 2,
      })
      .child(Tab::new().label(tr(l, "filterAll")))
      .child(Tab::new().child(h_flex().gap_1p5().items_center().child(platform_logo(Platform::Ios).size_4()).child(Platform::Ios.label())))
      .child(Tab::new().child(h_flex().gap_1p5().items_center().child(platform_logo(Platform::Android).size_4()).child(Platform::Android.label())))
      .on_click(move |index, window, cx| {
        let tab = [ListingTab::All, ListingTab::Ios, ListingTab::Android][(*index).min(2)];
        workspace.update(cx, |this, cx| {
          this.field_tabs[field.index()] = tab;
          this.settings.listing_tabs = this.field_tabs;
          this.save_settings(window, cx);
          cx.notify();
        });
      })
  }

  /// The header of a field: its label, the warning button when the stores differ, and the tab at the right.
  fn field_header(&mut self, field: ListingField, title: SharedString, warning: Option<bool>, cx: &mut Context<Self>) -> AnyElement {
    let c = colors(cx);
    let button = warning.map(|exceeded| self.difference_button(SharedString::from(field.id()), exceeded, cx));
    h_flex()
      .w_full()
      .gap_2()
      .items_center()
      .justify_between()
      .child(h_flex().gap_1().items_center().child(div().child(title)).child(div().text_color(c.danger).child("*")).children(button))
      .child(self.field_tab(field, cx))
      .into_any_element()
  }

  /// A platform's logo above its value: colored when the value is filled in, muted when it is empty. The counter is at the right.
  fn value_line(platform: Platform, filled: bool, count: Option<(usize, usize)>, c: &crate::theme::Colors) -> impl IntoElement {
    h_flex()
      .w_full()
      .justify_between()
      .items_center()
      .child(div().text_color(if filled { c.success } else { c.text_secondary }).child(platform_logo(platform).size_4()))
      .children(count.map(|(length, limit)| {
        div().text_xs().text_color(if length > limit { c.danger } else { c.text_secondary }).child(format!("{length}/{limit}"))
      }))
  }

  /// A one-line or multi-line text field: the name, the short description or the full description.
  fn text_field_row(&mut self, field: ListingField, cx: &mut Context<Self>) -> AnyElement {
    let l = self.settings.language;
    let c = colors(cx);
    let shown = self.shown(field);
    let (title, limit_of): (SharedString, fn(Platform) -> usize) = match field {
      ListingField::Name => (tr(l, "appName"), |_| NAME_LIMIT),
      ListingField::Short => (tr(l, "shortDescription"), short_description_limit),
      _ => (tr(l, "fullDescription"), |_| DESCRIPTION_LIMIT),
    };
    let values: Vec<AnyElement> = shown
      .iter()
      .map(|platform| {
        let form = self.listings.of(*platform);
        let (length, input): (usize, AnyElement) = match field {
          ListingField::Name => (form.name.read(cx).value().chars().count(), Input::new(&form.name).into_any_element()),
          ListingField::Short => (form.short_description.read(cx).value().chars().count(), Input::new(&form.short_description).into_any_element()),
          _ => (form.description.read(cx).value().chars().count(), Textarea::new(&form.description).into_any_element()),
        };
        v_flex()
          .w_full()
          .gap_1()
          .child(Self::value_line(*platform, length > 0, Some((length, limit_of(*platform))), &c))
          .child(input)
          .into_any_element()
      })
      .collect();
    let exceeded = matches!(field, ListingField::Short)
      && shown
        .iter()
        .any(|platform| self.listings.of(*platform).short_description.read(cx).value().chars().count() > short_description_limit(*platform));
    let warning = matches!(field, ListingField::Short).then_some(exceeded);
    let notes: Vec<SharedString> =
      shown.iter().map(|platform| tr(l, if *platform == Platform::Ios { "noteShortIos" } else { "noteShortAndroid" })).collect();
    let header = self.field_header(field, title, warning, cx);
    let note = matches!(field, ListingField::Short).then(|| self.difference_note(field.id(), notes, &c)).flatten();
    v_flex().w_full().gap_2().child(header).children(note).child(Self::grouped(values, &c)).into_any_element()
  }

  /// The header image: a preview and the buttons for each shown store.
  fn image_field_row(&mut self, cx: &mut Context<Self>) -> AnyElement {
    let l = self.settings.language;
    let c = colors(cx);
    let shown = self.shown(ListingField::Image);
    let notes: Vec<SharedString> =
      shown.iter().map(|platform| tr(l, if *platform == Platform::Ios { "headerImageHintIos" } else { "headerImageHintAndroid" })).collect();
    let header = self.field_header(ListingField::Image, tr(l, "headerImage"), Some(false), cx);
    let note = self.difference_note(ListingField::Image.id(), notes, &c);
    let values: Vec<AnyElement> = shown
      .into_iter()
      .map(|platform| {
        let label = platform.label();
        let image = self.listing_of(platform).and_then(|listing| listing.header_image.clone());
        let preview = image.as_ref().map(|path| {
          div()
            .w_full()
            .h_40()
            .rounded_md()
            .overflow_hidden()
            .border_1()
            .border_color(c.border)
            .child(img(path.clone()).size_full().object_fit(ObjectFit::Contain))
            .into_any_element()
        });
        let actions = h_flex()
          .gap_2()
          .items_center()
          .child(
            Button::new(SharedString::from(format!("choose-header-image-{label}")))
              .icon(Icon::new(IconName::Plus))
              .label(tr(l, if image.is_some() { "chooseAnotherImage" } else { "chooseImage" }))
              .outline()
              .small()
              .on_click(cx.listener(move |this, _, window, cx| this.choose_header_image(platform, window, cx))),
          )
          .children(image.is_some().then(|| {
            Button::new(SharedString::from(format!("clear-header-image-{label}")))
              .label(tr(l, "remove"))
              .ghost()
              .small()
              .on_click(cx.listener(move |this, _, window, cx| this.clear_header_image(platform, window, cx)))
          }))
          .children(image.is_none().then(|| div().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(tr(l, "noImageChosen"))));
        v_flex().w_full().gap_2().child(Self::value_line(platform, image.is_some(), None, &c)).children(preview).child(actions).into_any_element()
      })
      .collect();
    v_flex().w_full().gap_2().child(header).children(note).child(Self::grouped(values, &c)).into_any_element()
  }

  /// The warning button of a field that differs between the stores; it opens the explanation under the field.
  fn difference_button(&mut self, key: SharedString, exceeded: bool, cx: &mut Context<Self>) -> impl IntoElement {
    let l = self.settings.language;
    let c = colors(cx);
    Button::new(SharedString::from(format!("note-button-{key}")))
      .icon(Icon::empty().path("icons/triangle-alert.svg").text_color(if exceeded { c.danger } else { c.text_secondary }))
      .ghost()
      .xsmall()
      .tooltip(tr(l, "whatDiffers"))
      .on_click(cx.listener(move |this, _, _, cx| this.toggle_note(key.clone(), cx)))
  }

  /// The explanation under a field, one line per shown store, when its warning button was clicked.
  fn difference_note(&self, key: &str, lines: Vec<SharedString>, c: &crate::theme::Colors) -> Option<AnyElement> {
    self.open_notes.iter().any(|open| open.as_ref() == key).then(|| {
      v_flex()
        .w_full()
        .p_2()
        .gap_1()
        .rounded_md()
        .bg(c.surface)
        .border_1()
        .border_color(c.border)
        .text_size(FONT_SIZE_SM)
        .text_color(c.text_secondary)
        .children(lines.into_iter().map(|line| div().child(line)))
        .into_any_element()
    })
  }

  /// The buttons at the bottom of the category sidebar: Save, and one button per store.
  pub(crate) fn listing_buttons(&mut self, cx: &mut Context<Self>) -> AnyElement {
    let l = self.settings.language;
    let unsaved = self.has_unsaved_changes(cx);
    v_flex()
      .w_full()
      .flex_none()
      .gap_2()
      .p_3()
      .child(
        Button::new("save-listing")
          .label(tr(l, "save"))
          .primary()
          .w_full()
          .disabled(!self.has_unsaved_changes(cx))
          .on_click(cx.listener(|this, _, window, cx| this.confirm_save_listing(window, cx))),
      )
      .children([(Platform::Ios, "App Store"), (Platform::Android, "Google Play")].map(|(platform, store)| {
        Button::new(SharedString::from(format!("update-store-{}", platform.label())))
          .icon(Icon::new(IconName::ArrowUp))
          .label(trf(l, "updateStoreOf", &[store]))
          .outline()
          .w_full()
          // Only a saved listing that differs from what the store has can be sent.
          .disabled(unsaved || !self.differs_from_store(platform))
          .loading(self.store_loading[platform.index()])
          .on_click(cx.listener(move |this, _, window, cx| this.confirm_update_store(platform, window, cx)))
      }))
      .into_any_element()
  }

  /// The blocks that read the listings from the stores: the bundle id or package name, and Load.
  pub(crate) fn store_sources(&mut self, cx: &mut Context<Self>) -> AnyElement {
    let l = self.settings.language;
    let c = colors(cx);
    let blocks = [Platform::Ios, Platform::Android].map(|platform| {
      let (id_label, id_hint) = match platform {
        Platform::Ios => ("bundleId", "bundleIdHint"),
        Platform::Android => ("packageName", "packageNameHint"),
      };
      let label = platform.label();
      v_flex()
        .w_full()
        .gap_1p5()
        .p_2()
        .rounded_lg()
        .border_1()
        .border_color(c.border)
        .child(
          h_flex()
            .gap_2()
            .items_center()
            .text_color(c.text)
            .child(platform_logo(platform).size_4())
            .child(div().font_weight(FontWeight::MEDIUM).child(label)),
        )
        .child(div().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(tr(l, id_label)))
        .child(Input::new(&self.listings.of(platform).app_id).small())
        .child(div().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(tr(l, id_hint)))
    });
    v_flex()
      .w_full()
      .gap_2()
      .pt_3()
      .child(div().px_1().text_size(FONT_SIZE_SM).font_weight(FontWeight::MEDIUM).text_color(c.text_secondary).child(tr(l, "fromTheStore")))
      .children(blocks)
      .into_any_element()
  }
}
