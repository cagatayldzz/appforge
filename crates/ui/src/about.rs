//! The About page of Settings: the running version and app updates.

use crate::{
  i18n::{tr, trf},
  theme::{colors, FONT_SIZE_SM},
  widgets::card,
  workspace::Workspace,
};
use gpui_kit::{
  component::{h_flex, v_flex},
  *,
};

impl Workspace {
  /// A card for each topic, stacked in one column: the version and the updates.
  pub(crate) fn about_body(&mut self, cx: &mut Context<Self>) -> AnyElement {
    let l = self.settings.language;
    let c = colors(cx);
    let version = h_flex().w_full().gap_3().items_center().child(div().font_weight(FontWeight::SEMIBOLD).text_lg().child("AppForge")).child(
      div().px_2().py_0p5().rounded_full().border_1().border_color(c.border).text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(trf(
        l,
        "versionNumber",
        &[env!("CARGO_PKG_VERSION")],
      )),
    );
    let boxed = |child: Div| v_flex().w_full().p_4().rounded_lg().border_1().border_color(c.border).child(child);
    let updates = self.render_updates(cx);
    v_flex().gap_4().child(boxed(version)).child(card(tr(l, "appUpdates"), None, None, updates, &c)).into_any_element()
  }
}
