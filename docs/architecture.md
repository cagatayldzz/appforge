# Architecture

AppForge is a Rust Cargo workspace. The executable in `apps/appforge` calls `appforge-app`, which initializes GPUI Kit and opens an `appforge-ui` workspace. GPUI Kit uses the `gpui-fast` backend.

```
apps/appforge → app → ui → ai
                         → appstore
                         → storage
                         → updater
```

`ai`, `appstore`, `storage` and `updater` never depend on the interface and are tested without a window. Their calls are blocking, so the interface runs them on a background task and never waits for them on its own thread.

## Crates

| Crate | Responsibility |
| --- | --- |
| `ai` | Blocking OpenAI and Claude client (API key): `chat` sends a conversation and returns plain text; the provider and model list live here. |
| `appstore` | Blocking App Store Connect API client (also `PlayClient`, which reads a Google Play listing with a service account in a throwaway edit, and `listing_by_bundle_id`, which reads an app's listing from App Store Connect): ES256 token from the API key, key validation and the `verify` call the Connections page uses. The rest of the client (apps, listings, distribution, pricing, reviews) is kept for the store features that come back later. |
| `storage` | The data directory (and `sync`, the Git sync of categories that runs the `git` program): `settings.json` (language, App Store Connect ids, the Google Play service account email, the categories with their store listings, the window as it was left) and the secrets (`SecretStore`: the Keychain, or a private file in development builds). |
| `ui` | The window: the categories, their store listings and Settings (General, Connections, AI, Sync, About). |
| `updater` | Checks GitHub releases, verifies and stages macOS app bundles, and replaces the installed bundle on restart. The UI runs its blocking calls on background tasks. |
| `app` | Startup: the window (opened the way it was left), key bindings and the menu. |

## Code map (`crates/ui/src`)

For all crates in one list, run `scripts/code-map.sh`: every source file with its line count and the first line of its `//!` header. Keep that header true when a file's job changes; a file without one shows as a gap.

| File | Owns |
| --- | --- |
| `workspace/mod.rs` | `Workspace`, the one state of the window (fields, `Tasks`, the forms) and `new`. Behavior lives in the sibling files below, all `impl Workspace`. |
| `workspace/categories.rs` | The categories: open, create, edit, delete, the listing fields and the header image of each platform. |
| `workspace/history.rs`, `history_view.rs` | The version history of the listing: recording versions, the timeline, Restore. |
| `workspace/chats.rs`, `workspace/chat_context.rs`, `chat_edits.rs` | The AI chat history (new, open, delete, save), the description of the open screen that each message carries, and the listing values the assistant proposes (Apply). |
| `workspace/session.rs`, `workspace/google.rs` | Connecting to and disconnecting from App Store Connect (the `.p8` file) and Google Play (the service account JSON). |
| `workspace/settings.rs`, `workspace/updates.rs` | Saving settings and the window place; background update checks. |
| `view.rs` | `Render for Workspace`: the title band and which screen shows. |
| `category_view.rs` | The home grid of categories, the listing screen (name, short description, full description, header image) and the edit page. |
| `connections_view.rs` | The Connections page of Settings. |
| `sidebar.rs` | The activity bar (home, categories, add, Settings) and the sidebar with the pages of Settings. |
| `settings_view.rs`, `about.rs` | The pages of Settings. |
| `widgets.rs`, `theme.rs` | Shared pieces (fields, cards, rows, avatars) and the palettes. |
| `window_state.rs` | Opening the window the way it was left. |
| `i18n.rs`, `../locales/en.json`, `../locales/tr.json` | `tr` and `trf`. The texts are flat `"key": "text"` JSON files embedded at build time. |

## Window layout

A title band (drag area, the rail color, 40 px, with the window buttons centered in it and no title text) sits above the content. There is no first-run wizard: the window opens on the home page.

- The **activity bar** (56 px): the Home button, one avatar button per category (its first letter; a logo is chosen later), the Add category button, and Settings at the bottom.
- The **home page** has tabs (All, Active, Removed). Deleting a category only marks it removed (`removed` in `settings.json`): it leaves the activity bar and the Active tab, and a right click on it in the Removed tab restores it (`RestoreCategory`). The grid: a grid of category cards. A card shows the Apple and Android logos, each with a check when that platform is active (it has a project folder) and a cross when it is not. A card opens the category; a right click on a card or on its avatar in the activity bar offers Delete (the `DeleteCategory` action), which always asks in a dialog first.
- A new category first shows its **setup screen**: the sidebar holds its avatar, name and a line of help, and the main area has a switch for one folder shared by both apps (off by default), the project folder of iOS and of Android (or the one shared folder), and a Complete button. Complete opens the listing.
- A **category**: the compact sidebar (240 px) holds its name and the active platforms with an edit button, and the Store details row. The main area is the listing form. Each field (app name, short description, full description, header image) appears once and has its own mini tab (All, iOS, Android): All stacks the iOS and the Android value under the field, a tab shows one; both values sit in one bordered group. The tab of each field is kept in `settings.json` (`listing_tabs`) and restored on the next launch. The limits are the app name (30 characters), the short description (30 on the App Store, where it is the subtitle; 80 on Google Play), the full description (4,000); the header image has a preview. A store logo above each value is colored when it has a value; a warning icon on the fields that differ between the stores (short description, header image) opens the explanation under the field. To the right of the form (below it on a narrow window) a timeline lists the versions of the fields, newest first and grouped by day: a version is recorded when a value is saved, read from a store or sent to a store (a value equal to the latest of its store and field is not a new version), and Restore puts an old value back into the field, unsaved (`history_view.rs`, `workspace/history.rs`; `HistoryStore` in `storage`, kept per product in `<data dir>/history/<id>.json`, up to 500 versions, not part of the Git sync). Save, Update App Store and Update Google Play are buttons at the bottom of the sidebar. An Update button is enabled only when the form is saved (nothing unsaved) and the saved text of that store differs from what the store is known to have (`StoreListing.published`, set when the text is read from or sent to the store). Save stays disabled while the form equals the saved listing; pressing it opens a dialog that lists each changed field of each store (old value in red, new in green), and the text of both listings is written to `settings.json` only after the user confirms (`workspace/save_changes.rs`). A separate Update App Store / Update Google Play button (after a confirmation dialog) writes the name, short and full description to the store: `Client::update_listing_by_bundle_id` (the version in preparation; a live-only version is refused) and `PlayClient::update_listing` (an edit that is committed, or deleted when anything fails). The bundle id (App Store) or package name (Google Play) is saved per platform, and a new bundle id or package name is read from the store by itself, as soon as the field is left or Enter is pressed (and when the edit page is saved), and fills the fields with what the app already has: it reads the name, short description and full description the app already has (App Store Connect key or Google Play service account from Settings › Connections) and fills the fields. The header image is not loaded. The edit page (the gear) renames the category, changes the project folders, holds the "From the store" block per platform (bundle id or package name) or deletes it.
- **Sync** (Settings › Sync): the categories and their store texts (name, short and full description, bundle id / package name, removed and setup flags) are kept in `appforge.json` in a Git clone at `<data dir>/sync`, in a repository the user owns. The Sync now button (also in the title bar once connected) runs the user's own `git` on a background task: pull, a per-category three-way merge against the last synced version (a category changed on both sides keeps the local version and the other stays in the Git history), commit, push. Project folders, header images, accounts, the window and all secrets stay on the machine. Nothing is synced without that button.
- The **AI chat** is a panel on the right (360 px) that the robot button at the right of the title bar opens and closes. It sends the conversation to the provider chosen in Settings › AI, on a background task. Every message carries a plain-text description of the window (`chat_context.rs`): the screen that is open (home, Settings page, setup, edit page or the store details form), the product with its project folders, bundle id and package name, which stores are connected, and the text of both listings as it is typed right now, marked when it has unsaved edits. Keys and secrets are never included. When the user asks for a value, the assistant answers with an `<appforge-edit platform="ios|android|both" field="name|short|description">` tag (`chat_edits.rs`); the chat shows it as a card with an Apply button, and only that button puts the text into the form fields, where it stays unsaved until the user saves. API keys (one per provider) are in the Keychain; `settings.json` keeps only the provider, the models and which providers have a key. Every conversation is saved as it grows, one JSON file each in `<data dir>/chats` (`ChatStore` in `storage`, written on a background task); the plus button starts a new one, the history button lists the saved ones (latest first) to open or delete. The chats are not part of the Git sync.
- **Settings** has the sidebar (General, Connections, AI, Sync, About). General holds the language and the theme (System, Light or Dark; System follows macOS and is the default, `Settings.theme`). Connections holds the App Store Connect key for iOS (Issuer ID, Key ID, `.p8`) and the Google Play service account JSON for Android.

## Interface rules

- GPUI Kit components are preferred (`Select`, `Dialog`, `Notification`, `Input`, `Button`, `Empty`); a hand-built element is fine when it is clearly better, kept in one shared component.
- The font is Geist (`crates/ui/assets/fonts`, SIL Open Font License), installed at startup by `install_fonts`. Text is 14 px (`FONT_SIZE`); the Kit's own parts (icons) are sized in `rem`, so the theme's `font_size` stays at 16 px.
- `theme.rs` holds the light and dark palettes (GitHub Primer colors), applied to the Kit theme, following the system appearance unless Settings › General sets Light or Dark.
- Every screen is built to be verified by running it (`bun run dev`).

## Languages

The interface language (English or Türkçe) is `Settings.language`. Texts live in `crates/ui/locales/en.json` and `tr.json`, flat `"camelCaseKey": "text"` objects with the same keys; a test fails on a key used in code but missing in Turkish.

## Data directory

`~/Library/Application Support/AppForge` (override with `APPFORGE_DATA_DIR`):

| Path | Holds |
| --- | --- |
| `settings.json` | Language, the categories (name, the store listing and the project folder of each platform, whether the setup was completed), Issuer ID and Key ID, the Google Play service account email, the window. A file that cannot be read is never overwritten. |
| `history/<id>.json` | The version history of one product's listing: time, store, field, value and where it came from. |
| `chats/<id>.json` | One AI conversation each: title, times and messages. A file that cannot be read is skipped, never deleted. |
| `dev-secrets.json` | Development builds only: the secrets, mode 0600. |

Secrets (the `.p8` key and the Google Play service account JSON) are only in the macOS Keychain, service `AppForge`, in release builds. Development builds (`bun run dev`) keep them in `dev-secrets.json` (`FileSecrets`), because an ad-hoc signed build is new every time and the Keychain would ask for its password after each build. Connect again once in a development build.

## Window state

The window opens the way it was left: size, place, and maximized or full screen (`Settings.window`). `Workspace::remember_window` writes it half a second after the last change, and quitting writes it at once.

## App Store Connect API schema

`crates/appstore/schema/openapi.oas.json` contains the complete OpenAPI document from [Apple’s specification archive](https://developer.apple.com/sample-code/app-store-connect/app-store-connect-openapi-specification.zip). The checked-in baseline is API 4.6.1. The application uses the existing App Store Connect client at runtime.

- `bun run appstore:schema` downloads the latest archive and reports added, removed, changed, and newly deprecated operations and changed reusable components.
- `bun run appstore:schema --write` shows the same report and replaces the checked-in baseline with the validated Apple document.
- `bun run appstore:schema /path/to/openapi.oas.json` compares a local download. An Apple ZIP can be passed in the same way, with optional `--write`.

Compare before updating the baseline and review the resulting Git diff for exact field changes.
