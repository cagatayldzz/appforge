//! The Sync page of Settings: the Git repository the categories and store texts are synced with.

use crate::{
  i18n::{tr, trf},
  theme::{colors, FONT_SIZE_SM},
  widgets::{card, text_field},
  workspace::Workspace,
};
use gpui_kit::{
  component::{
    button::{Button, ButtonVariants as _},
    h_flex, v_flex, Icon, IconName, Sizable as _,
  },
  *,
};

/// The refresh icon of the Lucide set that ships with GPUI Kit.
pub(crate) const SYNC_ICON: &str = "icons/refresh-cw.svg";

impl Workspace {
  pub(crate) fn sync_body(&mut self, cx: &mut Context<Self>) -> AnyElement {
    let l = self.settings.language;
    let c = colors(cx);
    let note = |text: SharedString| div().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(text);
    let url = self.settings.sync.repo_url.clone();
    if url.is_empty() {
      let body = v_flex()
        .gap_3()
        .child(text_field(tr(l, "repositoryAddress"), &self.sync_url, None, cx))
        .child(note(tr(l, "syncRepositoryHint")))
        .child(note(tr(l, "syncWhatIsShared")))
        .child(
          h_flex().child(
            Button::new("connect-sync")
              .icon(Icon::empty().path(SYNC_ICON))
              .label(tr(l, "connectAndSync"))
              .primary()
              .loading(self.syncing)
              .on_click(cx.listener(|this, _, window, cx| this.connect_sync(window, cx))),
          ),
        );
      return card(tr(l, "gitRepository"), Some(tr(l, "syncNotConnected")), None, body, &c).into_any_element();
    }
    let last = self.settings.sync.last_synced.clone().map_or_else(|| tr(l, "neverSynced"), |when| trf(l, "lastSynced", &[&when]));
    let actions = h_flex()
      .gap_2()
      .child(
        Button::new("sync-now")
          .icon(Icon::empty().path(SYNC_ICON))
          .label(tr(l, "syncNow"))
          .primary()
          .loading(self.syncing)
          .on_click(cx.listener(|this, _, window, cx| this.sync_now(window, cx))),
      )
      .child(
        Button::new("disconnect-sync")
          .icon(Icon::new(IconName::Close))
          .label(tr(l, "disconnect"))
          .outline()
          .on_click(cx.listener(|this, _, window, cx| this.disconnect_sync(window, cx))),
      );
    let body = v_flex().gap_3().child(note(url.into())).child(note(tr(l, "syncWhatIsShared"))).child(actions);
    card(tr(l, "gitRepository"), Some(last), None, body, &c).into_any_element()
  }

  /// The button in the title bar that syncs, shown once a repository is connected.
  pub(crate) fn sync_toggle(&mut self, cx: &mut Context<Self>) -> Option<Button> {
    if self.settings.sync.repo_url.is_empty() {
      return None;
    }
    let l = self.settings.language;
    Some(
      Button::new("sync-titlebar")
        .icon(Icon::empty().path(SYNC_ICON))
        .ghost()
        .small()
        .loading(self.syncing)
        .tooltip(tr(l, "syncNow"))
        .on_click(cx.listener(|this, _, window, cx| this.sync_now(window, cx))),
    )
  }
}
