//! Cloud sync: the categories and store listings go to a Git repository the user owns (see `appforge_storage::sync`).

use super::*;
use appforge_storage::{PortableData, SyncRepo};
use std::time::{SystemTime, UNIX_EPOCH};

/// "2026-12-07 13:45 UTC" for `seconds` since the Unix epoch.
pub(super) fn timestamp(seconds: u64) -> String {
  let days = (seconds / 86_400) as i64;
  let minutes = seconds % 86_400 / 60;
  // Days since 1970-01-01 to a civil date (Howard Hinnant's algorithm).
  let z = days + 719_468;
  let era = z.div_euclid(146_097);
  let day_of_era = z.rem_euclid(146_097);
  let year_of_era = (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
  let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
  let month_part = (5 * day_of_year + 2) / 153;
  let day = day_of_year - (153 * month_part + 2) / 5 + 1;
  let month = if month_part < 10 { month_part + 3 } else { month_part - 9 };
  let year = year_of_era + era * 400 + i64::from(month <= 2);
  format!("{year:04}-{month:02}-{day:02} {:02}:{:02} UTC", minutes / 60, minutes % 60)
}

impl Workspace {
  /// Saves the repository address and runs the first sync.
  pub fn connect_sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    let url = read_input(&self.sync_url, cx);
    if url.is_empty() {
      Self::error(window, cx, tr(self.settings.language, "enterTheRepositoryAddress"));
      return;
    }
    self.settings.sync.repo_url = url;
    self.save_settings(window, cx);
    self.sync_now(window, cx);
  }

  /// Forgets the repository. The clone and the repository itself are left as they are.
  pub fn disconnect_sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    self.settings.sync.repo_url.clear();
    self.settings.sync.last_synced = None;
    self.save_settings(window, cx);
    cx.notify();
  }

  /// Pulls, merges, commits and pushes on a background task, then applies the merged categories.
  pub fn sync_now(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    let l = self.settings.language;
    if self.syncing || self.settings.sync.repo_url.is_empty() {
      return;
    }
    if self.settings_locked {
      Self::error(window, cx, tr(l, "theSettingsFileCould"));
      return;
    }
    // What is typed but not saved yet goes along instead of being overwritten by the merge.
    if self.selected_category.is_some() {
      for platform in [Platform::Ios, Platform::Android] {
        self.commit_listing_fields(platform, window, cx);
      }
    }
    let local = PortableData::from_settings(&self.settings);
    let repo = SyncRepo::new(SyncRepo::default_dir(&self.data_dir), &self.settings.sync.repo_url);
    self.syncing = true;
    self.tasks.sync = Some(cx.spawn_in(window, async move |this, cx| {
      let result = cx.background_spawn(async move { repo.sync(&local).map_err(|error| error.to_string()) }).await;
      this
        .update_in(cx, |this, window, cx| {
          this.syncing = false;
          match result {
            Ok(report) => {
              report.merged.apply_to(&mut this.settings);
              let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
              this.settings.sync.last_synced = Some(timestamp(now));
              this.save_settings(window, cx);
              this.fill_listing(window, cx);
              if report.conflicts > 0 {
                Self::error(window, cx, trf(l, "syncedWithConflicts", &[&report.conflicts.to_string()]));
              } else {
                Self::success(window, cx, tr(l, if report.committed { "syncedAndPushed" } else { "syncedNothingNew" }));
              }
            }
            Err(error) => Self::error(window, cx, trf(l, "syncFailed", &[&error])),
          }
          cx.notify();
        })
        .ok();
    }));
    cx.notify();
  }
}
