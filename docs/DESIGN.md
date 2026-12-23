# Sabi no Nihongo — Design

**Sabi no Nihongo — 一日一語** is a Rust rewrite of Kotoba Daily (`../japanese-daily-word`): a personal journal where you log one (or a few) Japanese words every day, keep a streak, browse your vault, and review with flashcards.

Hosted on GitHub Pages, so the app must be a **static site**: Rust compiled to WebAssembly, no server required. Because the repo is owned by `achmadsyariefha` (not an account named `sabi-no-nihongo`), it is a **project site** served under a subpath: `https://achmadsyariefha.github.io/sabi-no-nihongo.github.io/`. The build works at any base path (see §9).

---

## 1. Goals

| Goal | Notes |
|---|---|
| Feature parity with the React app | Today, Vault, Calendar, Review, Backup (see §3) |
| 100% Rust app logic | Models, streaks, review, import/export written once in Rust and unit-tested natively |
| Static hosting | `trunk build --release` → `dist/` → GitHub Pages via Actions |
| Offline-first | Data lives in the browser (`localStorage`); works without network |
| Backup-compatible | Can import a JSON backup exported from the React app. Until Phase 13 the reverse worked too; full backups (§20) are a new format |
| Ready for a backend later | Same core crate can power an Axum server that replaces `japanese-daily-word-backend` |

**Not in v1:** accounts, cloud sync, dictionary lookup, native mobile app, spaced repetition. SM-2 came in Phase 4, optional sync in Phase 5, dictionary lookup in Phase 6, account controls in Phase 7, inflected-form, romaji and kanji lookup in Phase 8, quiz modes and review stats in Phase 9, example sentences in Phase 10, synced review history in Phase 11, JLPT levels in Phase 12, full backups in Phase 13, study by JLPT level in Phase 14, sentence quizzes in Phase 15, audio settings and a listening mode in Phase 16, kanji practice in Phase 17, daily reminders in Phase 18, typed Fill blank answers in Phase 19.

### 1.1 Decisions

| Topic | Decision |
|---|---|
| Name | **Sabi no Nihongo**, tagline 一日一語. `<title>`: `Sabi no Nihongo · 一日一語` |
| Day start | **Local midnight** in the browser's timezone, for streaks, daily limit, review reset and review log |
| Review in v1 | **Known / Need review** session like the React app; SM-2 added later |
| First launch | **Starts empty** — no sample words; Today shows an empty state inviting the first word |
| Backend | **Axum (Rust), last phase** — local-only until then; server reuses `core` (see §12). Go was considered and rejected because it would duplicate `core` logic |

---

## 2. Tech stack

| Concern | Choice | Why |
|---|---|---|
| UI framework | **Leptos** (CSR mode) | Fine-grained signals map closely to React hooks; mature; small WASM output |
| Build / dev server | **Trunk** | Zero-config WASM bundling, hot reload, built-in Tailwind hook |
| Styling | **Tailwind CSS** (standalone CLI) | Reuse the reference palette and classes almost 1:1; scan `*.rs` files |
| Routing | `leptos_router` | `/`, `/vault`, `/calendar`, `/review` |
| Storage | `gloo-storage` (`localStorage`) | Same model as the reference; simple and synchronous |
| Serialization | `serde` + `serde_json` | Backup format identical to the React app (camelCase) |
| Dates | `time` crate + `js_sys::Date` for local offset | Pure-Rust date math, testable outside the browser |
| IDs | `uuid` (v4, `js` feature) | Same as reference |
| Text-to-speech | `web-sys` `SpeechSynthesis` | Direct port of `speakJapanese` |
| Icons | Inline SVG components (Lucide paths) | No JS icon library needed |
| Confetti | Small JS snippet via `wasm-bindgen` | Only JS in the project; optional |
| Tests | `cargo test` (core), `wasm-bindgen-test` (web, light) | Core logic is pure Rust, so most tests run natively |

Alternatives considered: **Dioxus** (good, but heavier and more opinionated about its CLI), **Yew** (older VDOM model, slower to write). Leptos is the best fit for a React-to-Rust port.

---

## 3. Features (carried over from the reference)

1. **Today** — dashboard with streak, today's count vs. daily goal (1 / 2 / 3 / 5 / no goal; a goal, not a hard limit: "bonus" words can still be added), proverb of the day, and the entry form:
   - Japanese (required), reading, romaji, translation, notes
   - Tags: presets (Favorite, Anime & Manga, Poetic, Idiom (四字熟語), Daily Life, Emotion, Food & Nature, Slang & Casual, JLPT N5–N1) + saved custom tags
   - Favorite toggle, optional example sentence (JP / reading / translation)
   - 🔊 pronunciation button; prev/next when a day has several words
   - Logging is locked to today; past entries can be edited
2. **Vault** — searchable, filterable list of all words (text search, tag filter, favorites only, JLPT level since Phase 12), edit / delete.
3. **Calendar** — month grid marking logged days, pick a day to see its words; activity heatmaps for words added and cards reviewed.
4. **Review** — flashcards (all or favorites), "Known" / "Need review", progress autosaves and resets at the day boundary; each review is counted in the review log.
5. **Backup** — export JSON, CSV (UTF-8 BOM, Excel-friendly), Anki TSV; import JSON with validation; offer export before reset.
6. **Theme** — light / dark, follows system by default, remembered.
7. **JLPT** (Phase 14) — each level's words with meanings and progress; add a word to the journal in one tap (§21).

---

## 4. Architecture

```
┌──────────────────────────── browser ────────────────────────────┐
│                                                                 │
│  web crate (Leptos, WASM)                                       │
│  ┌─────────────┐   ┌──────────────┐   ┌──────────────────────┐  │
│  │   pages/    │──▶│  AppState    │──▶│  services/           │  │
│  │ components/ │   │  (signals)   │   │  storage · speech ·  │  │
│  └─────────────┘   └──────┬───────┘   │  clock · download    │  │
│                           │           └──────────┬───────────┘  │
│                           ▼                      ▼              │
│                    core crate (pure Rust)   localStorage        │
│         models · streak · review · srs · import · export        │
└─────────────────────────────────────────────────────────────────┘
                            ▲
                            │ same crate, later
                  server crate (Axum + SQLx + Postgres)
```

Rule: **`core` never touches the browser.** Anything that needs `window`, `localStorage`, speech, or the current time goes through a `services/` module in `web`. That keeps `core` fully testable with plain `cargo test`.

### 4.1 Workspace layout

```
sabi-no-nihongo.github.io/
├── Cargo.toml                 # [workspace] members = ["crates/*"]
├── Trunk.toml                 # dist dir, public_url = "/"
├── index.html                 # Trunk entry: fonts, tailwind link, wasm
├── tailwind.config.js         # copied from reference, content = ["crates/web/src/**/*.rs"]
├── style/input.css            # @tailwind base/components/utilities + custom
├── public/                    # icons, manifest, sw.js, dict/ word list; 404.html is generated in CI
├── .github/workflows/pages.yml
└── crates/
    ├── core/                  # sabi-core: no web deps
    │   └── src/
    │       ├── lib.rs
    │       ├── model.rs       # DailyEntry, ExampleSentence, Settings, ReviewState
    │       ├── date.rs        # DateKey (YYYY-MM-DD), day boundary, JP formatting
    │       ├── streak.rs      # StreakStats::compute
    │       ├── tags.rs        # presets, normalize ("#foo" → "foo"), Idiom migration
    │       ├── review.rs      # daily flashcard session (known / need review)
    │       ├── srs.rs         # SM-2 scheduler (Phase 4, port of backend utils/srs.ts)
    │       ├── quiz.rs        # type-the-reading and multiple-choice checks (Phase 9)
    │       ├── history.rs     # every review answer + ReviewStats (Phase 9; synced in 11)
    │       ├── import.rs      # parse any backup → (Vec<Entry>, skipped, Extras)
    │       ├── export.rs      # to_csv, to_anki_tsv (+ word-only to_json)
    │       ├── backup.rs      # full backup: to_json, extras_from, merge_* (Phase 13)
    │       ├── dict.rs        # offline word list: parse + search (Phase 6)
    │       ├── deinflect.rs   # 食べなかった → 食べる (Phase 8)
    │       ├── kanji.rs       # kanji list: strokes, grade, readings (Phase 8)
    │       ├── examples.rs    # Tatoeba sentences per word + index-line parser (Phase 10)
    │       ├── jlpt.rs        # JLPT N5–N1 list: parse, clean rows, level lookup (Phase 12)
    │       ├── romaji.rs      # kana ↔ Hepburn romaji (Phase 6, 8)
    │       └── proverbs.rs    # DAILY_PROVERBS (no sample entries)
    ├── dict-build/            # builds public/dict from jmdict-simplified, Tatoeba and JLPT lists (Phase 6, 8, 10, 12)
    └── web/                   # sabi-web: Leptos app
        └── src/
            ├── main.rs        # mount_to_body(App)
            ├── app.rs         # Router, Navbar, Footer, theme
            ├── state.rs       # AppState (signals) + persistence effects
            ├── services/
            │   ├── storage.rs # typed get/set over gloo-storage, versioned keys
            │   ├── speech.rs  # speak_japanese(text, rate)
            │   ├── clock.rs   # today() -> DateKey using local offset
            │   └── download.rs# Blob + <a download>
            ├── pages/
            │   ├── today.rs   # TodayDashboard + TodayInput
            │   ├── vault.rs
            │   ├── calendar.rs
            │   └── review.rs
            └── components/
                ├── navbar.rs  entry_card.rs  entry_form.rs  tag_picker.rs
                ├── heatmap.rs calendar_grid.rs flashcard.rs
                ├── quiz_card.rs  review_stats.rs   (Phase 9)
                ├── backup_modal.rs  modal.rs  icon.rs
```

---

## 5. Data model (`core::model`)

Field names serialize to the **same camelCase JSON** as the React app, so backups move between the two.

```rust
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyEntry {
    pub id: String,
    pub date: DateKey,                 // "YYYY-MM-DD", validated newtype
    pub japanese: String,
    pub reading: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub romaji: Option<String>,
    pub translation: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub is_favorite: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub example_sentence: Option<ExampleSentence>,
    pub created_at: i64,               // ms since epoch
    pub updated_at: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExampleSentence {
    pub japanese: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reading: Option<String>,
    pub translation: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DailyLimit { One, Two, Three, Five, Unlimited }

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DateKey { year: i32, month: u8, day: u8 }   // serde as "YYYY-MM-DD"

pub struct StreakStats {
    pub current: u32,
    pub longest: u32,
    pub total_entries: usize,
    pub favorites: usize,
    pub today_count: usize,
    pub completed: BTreeSet<DateKey>,
}

pub struct ReviewSession {
    pub date_key: DateKey,
    pub filter: ReviewFilter,          // All | Favorites
    pub level: Option<u8>,             // JLPT level, on top of the filter (Phase 12)
    pub current_index: usize,
    pub known: Vec<String>,
    pub need_review: Vec<String>,
    pub last_updated: i64,
}
```

### 5.1 Storage keys (`localStorage`)

| Key | Value |
|---|---|
| `sabi.entries.v1` | `Vec<DailyEntry>` |
| `sabi.settings.v1` | `{ dailyLimit, theme }` |
| `sabi.customTags.v1` | `Vec<String>` |
| `sabi.reviewSession.v1` | `ReviewSession` |
| `sabi.reviewLog.v1` | `BTreeMap<DateKey, u32>` |

Every value is wrapped as `{ "v": 1, "data": ... }` so later migrations can branch on `v`. On load: parse → migrate → validate (reuse `core::import`) → fall back to defaults on error, never panic. Lists (entries, custom tags) load item by item: unreadable items are skipped and the raw stored text is first copied to `<key>.backup`, so a bad item can never cause the next save to wipe the journal. A missing `sabi.entries.v1` means a fresh install: the app starts with an empty list (no seed data).

---

## 6. Core logic

| Module | Behavior | Ported from |
|---|---|---|
| `streak` | Unique dates sorted; longest run of consecutive days; current streak counts back from today, or from yesterday if today isn't logged yet | `calculateStreakStats` |
| `date` | One `today(offset)` function used everywhere; `format_ja(DateKey)` → `2026年11月11日（水）` | `getTodayDateString`, `getUtc8DateKey`, `formatJapaneseDate` |
| `import` | Skip items missing id / japanese / valid date; dedupe tags; coerce optional fields; return skipped count | `normalizeImportedEntries` |
| `export` | JSON (pretty), CSV with BOM and `""` escaping, Anki TSV (front `日本語 [reading]`, back HTML) | `exportTo*` |
| `tags` | Strip leading `#`, trim, dedupe; migrate `Idiom` → `Idiom (四字熟語)` | `loadCustomTags` |
| `review` | Build deck (all / favorites), mark known / need review, advance, reset when day changes | `ReviewModal` + flashcard state |
| `srs` *(Phase 4)* | SM-2: pass → 1d, 6d, then `interval × ease`; fail → reset, ease −0.2 (min 1.3), due in 10 min | backend `utils/srs.ts` |

**Fix along the way:** the reference uses *local* time for logging and streaks but *UTC+8* for the flashcard reset. The Rust version uses **local midnight for everything**: `services::clock::today()` reads the browser offset via `js_sys::Date::get_timezone_offset()` and passes a `DateKey` into `core`. `core` functions take "today" as an argument and never read the clock themselves, so tests can pin any date.

---

## 7. UI state (`web::state`)

```rust
#[derive(Clone, Copy)]
pub struct AppState {
    pub entries: RwSignal<Vec<DailyEntry>>,
    pub settings: RwSignal<Settings>,
    pub custom_tags: RwSignal<Vec<String>>,
    pub review_log: RwSignal<BTreeMap<DateKey, u32>>,
    pub editing: RwSignal<Option<String>>,      // id of entry being edited
    pub stats: Memo<StreakStats>,               // derived from entries + today
}
```

- Provided once via `provide_context(AppState::load())`, read with `use_context`.
- One `Effect` per signal writes it back to `localStorage` (same as the React `useEffect` persistence).
- Actions are plain methods: `save_entry`, `delete_entry`, `toggle_favorite`, `import(entries)`, `reset_all`.

---

## 8. Screens

Visual language comes straight from the reference: warm paper background `#fcfbf9`, **sakura** accent, **matcha** for success / streaks, **zen** neutrals, **dim** greys for dark mode; Noto Serif JP for the big word, Noto Sans JP + Plus Jakarta Sans for UI.

```
┌────────────────────────────────────────────────────────────┐
│ 🌸 Sabi no Nihongo  Today Vault Calendar Review  🔥12 ☾ ⤓ │  Navbar
├────────────────────────────────────────────────────────────┤
│ ┌──────────────┐ ┌──────────────┐ ┌──────────────────────┐ │
│ │ Streak  12🔥 │ │ Today  1 / 2 │ │ 継続は力なり          │ │  Dashboard
│ │ Best    30   │ │ ▓▓▓▓▓░░░░░   │ │ Continuity is power. │ │
│ └──────────────┘ └──────────────┘ └──────────────────────┘ │
│ ┌────────────────────────────────────────────────────────┐ │
│ │                     木漏れ日                    🔊  ★   │ │  Today's word
│ │                 こもれび (komorebi)                     │ │
│ │   Sunlight filtering through the leaves of trees       │ │
│ │   #Poetic #Nature              ‹ 1 / 2 ›   ✎ Edit      │ │
│ └────────────────────────────────────────────────────────┘ │
│ [ + Add another word ]   Review 8 cards due →              │
└────────────────────────────────────────────────────────────┘
```

| Screen | Main components |
|---|---|
| Today | `StatCards`, `ProverbCard`, `EntryCard` (pager), `EntryForm` + `TagPicker`, limit selector. Empty state on first launch: big 一日一語, one line ("Log your first word today"), the form open, and a link to import a backup |
| Vault | search box, tag chips, favorites toggle, grid of `EntryCard` (compact), edit / delete. Empty state: "No words yet" + link to Today |
| Calendar | `CalendarGrid` (month nav, dots on logged days), day panel, two `Heatmap`s (words, reviews) |
| Review | filter (All / ★), `Flashcard` (tap to flip, 🔊), Known / Need review, progress bar, summary + confetti. Progress resets at local midnight. Empty state when there are no words to review |
| Backup modal | Export JSON / CSV / Anki, Import JSON (shows imported / skipped), Reset with "export first" |

Mobile: navbar collapses to a bottom tab bar under `sm`; cards stack in one column; 16px side gutter.

---

## 9. Build and deploy

**Local**

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
trunk serve --open
```

**`Trunk.toml`**

```toml
[build]
target = "index.html"
dist = "dist"
public_url = "/"            # local dev; CI overrides with --public-url
```

**Base path.** GitHub serves a repo named `<owner>.github.io` at the domain root and any other repo under `/<repo>/`. The app supports both:

- `index.html` has `<base data-trunk-public-url />`; Trunk fills it with `--public-url` and prefixes every asset URL.
- `services::base::router_base()` reads the `<base>` path at runtime and passes it to `<Router base=…>`.
- Internal links use `app_href("/vault")`, because leptos_router uses absolute `<A href>` values as-is and would skip the base.

**GitHub Actions (`.github/workflows/pages.yml`)**

1. Checkout → install Rust stable + `wasm32-unknown-unknown` → cache cargo.
2. `cargo test -p sabi-core`, Clippy on the WASM target
3. Pick the public URL from the repo name: `/` for `<owner>.github.io`, otherwise `/<repo>/`
4. Install Trunk → `trunk build --release --public-url <that>`
5. `cp dist/index.html dist/404.html` (so deep links like `/vault` work on Pages)
6. `actions/upload-pages-artifact` → `actions/deploy-pages`

Size target: < 400 KB gzipped WASM (`opt-level = "z"`, `lto = true`, `codegen-units = 1`, `wasm-opt -Oz` via Trunk).

---

## 10. Testing

- **core** (native `cargo test`): streaks across month/year edges and gaps; today-vs-yesterday current streak; import with malformed items; CSV escaping of quotes/commas/newlines; SM-2 intervals; tag normalization; JSON round-trip against a fixture exported from the React app.
- **web**: a few `wasm-bindgen-test` smoke tests for storage load/save and corrupted-storage fallback; manual checklist per screen in light/dark and mobile width.

---

## 11. Roadmap

| Phase | Deliverable |
|---|---|
| **0 — Skeleton** | Workspace, Trunk + Tailwind, empty Leptos app with navbar + theme, Pages deploy working |
| **1 — Log & keep** | `core::model/date/streak/tags`, storage service, Today page (form, limit, pager, TTS), Vault |
| **2 — See progress** | Calendar, heatmaps, review log |
| **3 — Review & backup** | Flashcards with daily autosave/reset, Backup modal (JSON/CSV/Anki, import, reset) |
| **4 — Spaced repetition & polish** | `core::srs` (SM-2) with a per-card schedule in `sabi.srs.v1` and a "Due today" review mode; confetti, keyboard shortcuts, PWA manifest + service worker for offline install |
| **5 — Optional sync** | `crates/server` (Axum + SQLx + Postgres) reusing `core`, porting the Express routes; web app gains an optional "sign in to sync" (see §12) |
| **6 — Dictionary lookup** | Offline JMdict word list built by `crates/dict-build`; `core::dict` search (kanji, kana, English) and `core::romaji`; "Look up a word" in the entry form fills reading, romaji and translation (see §13) |
| **7 — Account controls** | Change password, sign out on every device, and delete the account with all its server data, from **Backup & sync → Account settings** (see §14) |
| **8 — Smarter dictionary** | Lookup finds inflected forms (`core::deinflect`), reads romaji, and shows kanji details from KANJIDIC (`core::kanji`) (see §15) |
| **9 — Learning extras** | Review can ask by typing the reading or picking the meaning (`core::quiz`); every answer is kept (`core::history`) for a "Your progress" panel: accuracy, review streak, two-week chart, schedule stages, words missed most (see §16) |
| **10 — Example sentences** | Up to 3 Tatoeba sentences per dictionary word (`core::examples`, built by `dict-build examples`), shown under lookup results and usable as the entry's example (see §17) |
| **11 — Synced review history** | Review answers travel with sync (`review_history` table, `core::sync::outgoing_history` / `apply_history`), so **Your progress**, the review streak and the reviewed-cards calendar match on every device (see §18) |
| **12 — JLPT levels** | N5–N1 badges on lookup results, saved words and review cards from an unofficial JLPT list (`core::jlpt`, built by `dict-build jlpt`); filter the Vault and Review by level (see §19) |
| **13 — Full backups** | The JSON backup also holds the SM-2 schedule, review answers, custom tags and review log (`core::backup`); importing restores them without deleting or overwriting newer data (see §20) |
| **14 — Study by JLPT level** | A **JLPT** page lists each level's words with dictionary meanings and how many are in the journal, filters to learn / in journal, and adds a word in one tap (`JlptList::at_level`, `in_journal`, `dictionary_words`, `Word::to_draft`) (see §21) |
| **15 — Sentence quizzes** | Two Review modes from the Tatoeba sentences: **Fill the blank** and **Build the sentence** (`core::sentence`) (see §22) |
| **16 — Audio & listening** | Voice and speed settings, auto-play on review cards, and a **Listen** quiz mode (see §23) |
| **17 — Kanji practice** | The JLPT tab becomes **Study**, with **JLPT words** and **Kanji**: your kanji, their details and the words using them, and a meaning/reading quiz (see §24) |
| **18 — Daily reminders** | An optional daily notification at a chosen time when today's goal isn't met or cards are due (see §25) |
| **19 — Typing in Fill blank** | Fill blank can be answered by typing; Build splits long kana stretches at particles (see §26) |
| **20 — Kanji in spaced repetition** | Each kanji gets its own SM-2 schedule; the kanji quiz asks due kanji first and shows due/learned counts (see §27) |
| **21 — Sync the kanji schedule** | Kanji cards travel with sync (`kanji_reviews` table, `core::sync::outgoing_kanji` / `apply_kanji`), newest review wins (see §28) |
| **22 — Stats page** | `/stats`: totals, words per month, accuracy by quiz mode and JLPT level, kanji progress, hardest words (`core::stats`) (see §29) |
| **23 — Hints for typed answers** | **Hint** in Type reading and typed Fill blank: first kana, then length (`quiz::hint`); a hinted right answer in Due is `Rating::Hard` (see §30) |
| **24 — Kanji in Your progress** | Kanji quiz answers go in the review history as `kanji:<kanji>` and are counted apart (`ReviewStats.kanji_*`, `LongStats.kanji`) (see §31) |
| **25 — Word lists** | Named lists kept as `list:<name>` tags (`core::lists`): pick in the word form, filter and export in the Vault, review one list (see §32) |
| **26 — Manage word lists** | Rename, merge and delete lists, add many words at once in the Vault, and file added JLPT words into a list (see §33) |
| **27 — Grammar notes** | 30 built-in beginner grammar points on the Study page, with your words linked to them (see §34) |
| **28 — Word forms** | Conjugations of your saved verbs and adjectives on the Study page, with a quiz (see §35) |
| **29 — Grammar quiz** | Fill-the-gap questions on the grammar points, with a score for each (see §36) |
| **30 — Study overview** | What needs work in each part of the Study page, the last tab remembered, grammar in Your progress (see §37) |
| **31 — More grammar points** | 30 more points at about N4, and a level choice for the list and quiz (see §38) |
| **32 — Forms progress** | Word form quiz answers are kept: a score per form, weak forms asked more often, and shown in the Overview and Your progress (see §39) |
| **33 — Listening** | Type the word you heard, or pick what a sentence you heard means, with scores in the Overview and Your progress (see §40) |
| **34 — Daily study goal** | Answers per day over reviews and quizzes against a goal, on Today, the Overview and in the reminder (see §41) |
| **35 — Numbers & counters** | Readings of numbers, dates, times and 19 counters, with a typed quiz that asks weak ones more often (see §42) |
| **36 — Furigana** | Readings above the kanji in words, examples, grammar and proverbs, with a button to turn it off (see §43) |
| **37 — Quiz rounds** | Study quizzes of 10 or 20 questions or no end, with results and a round of what was missed (see §44) |
| **38 — Verb pairs** | 39 pairs like 開く・開ける with an example each, and a quiz on which fits a sentence (see §45) |
| **39 — Sync your settings** | Furigana, round length, goals, speech speed and other learner settings follow you between devices; the latest change wins (see §46) |
| **40 — Particles** | 11 particles with 57 example sentences, and a quiz on which fills a gap (see §47) |
| **41 — Mixed practice** | One round on Today mixing grammar, word forms, numbers, verb pairs and particles, weaker ones first (see §48) |
| **42 — Word form cards** | Forms you miss in a quiz come back on the Review page as SM-2 cards until known; synced and backed up (see §49) |
| **43 — Mistakes notebook** | What you missed last time in the grammar, form, number, verb pair and particle quizzes, with a round to practise them (see §50) |
| **44 — Form cards on Today** | Word form cards due today show in Today's due banner (with **Review forms**), on the Word reviews overview card and in the reminder's count (see §49) |
| **45 — Sentence building** | Study → Sentences: the app's own grammar, particle and verb pair sentences cut into word pieces with furigana, to tap into order (see §51) |
| **46 — Weekly summary** | **This week** on the Review page: the last 7 days next to the 7 before, by quiz, and what was missed most (see §52) |
| **47 — Sentences in mixed practice** | Sentence building joins mixed practice and the mistakes notebook (see §48, §50, §51) |
| **48 — Build what you hear** | A third listening exercise: hear a sentence and tap its pieces into order, the English shown only after (see §53) |
| **49 — Group by kanji** | The Vault can group words by the kanji they share (see §54) |
| **50 — Kanji group practice** | A round on one kanji group's words: readings, then meanings (see §55) |
| **51 — Pick the counter** | A quiz on which counter a thing takes, and five more counters (see §56) |
| **52 — Similar kanji** | A quiz on kanji that look alike: fill the gap in a word (see §57) |
| **53 — Counters and similar kanji in mixed practice** | Both join mixed practice and the mistakes notebook (see §48, §50) |
| **54 — Verb pairs in context** | A quiz on which verb of a pair, with its particle, says what you mean (see §58) |
| **55 — Keigo** | A Study tab with respectful and humble verbs, and a quiz on which fits (see §59) |
| **56 — Giving and receiving** | A Study tab for あげる, くれる and もらう, with a quiz (see §60) |
| **57 — Situations in mixed practice** | Verb pair situations in mixed practice and the mistakes notebook (see §58) |
| **58 — Study groups** | The Study tabs in four groups (see §61) |

---

## 12. Backend (Phase 5)

An optional sync server that replaces `japanese-daily-word-backend` (Express + Prisma). The web app stays fully usable without it.

| Concern | Choice |
|---|---|
| HTTP | **Axum** on Tokio, `tower-http` for CORS (allow the Pages origin, `https://achmadsyariefha.github.io`), tracing, compression |
| Database | **Postgres** via **SQLx**, migrations in `crates/server/migrations`. Queries are checked by integration tests against a real database rather than at compile time, so building needs no database or extra tooling |
| Auth | `argon2` password hashes, `jsonwebtoken` access tokens |
| Validation | `core::import` rules + `serde` types shared with the web app |
| Shared code | `sabi-core` for models, streak, review, SRS, import rules and the sync merge rules (`core::sync`) |
| Hosting | Single binary in a small Docker image on Fly.io / Render / Cloud Run; Postgres on Neon or Supabase |

**Schema** is ported from the Prisma model: `users`, `daily_entries` (example sentence as nullable columns instead of a separate table), `review_sessions`, `card_reviews`, `review_logs`.

**Routes** match the Express API so the move is one-to-one:

| Route | Purpose |
|---|---|
| `POST /auth/register`, `POST /auth/login`, `GET/PATCH /auth/me` | Account, daily goal setting (passwords: 8+ characters, Argon2) |
| `GET/POST /entries`, `GET/PATCH/DELETE /entries/:id` | CRUD; `GET` supports `?since=<updatedAt>` for sync |
| `GET /stats` | Streaks and counts (computed with `core::streak`) |
| `GET /review`, `POST /review/reset`, `POST /review/mark` | Daily Known / Need review session |
| `GET /srs/due`, `POST /srs/review` | SM-2 cards (`core::srs`) |
| `POST /auth/password`, `POST /auth/logout-all`, `DELETE /auth/me` | Account controls (Phase 7, §14) |
| `POST /sync` | Two-way sync used by the web app (below) |

All routes live under `/api`, as in Express. Differences from Express: word ids are chosen by the client and unique per user (imported backups use ids like `"1"`); the daily goal never blocks a new word (it is a goal, not a limit); words take the web app's JSON shape (`exampleSentence`, ms timestamps).

**Sync model:** the browser keeps `localStorage` as the working copy and remembers what the server last confirmed (`core::sync::SyncState`: a cursor plus each word's `updatedAt` and each card's `lastReviewedAt`). A sync sends everything that differs from that (including deletions, found as ids the server has but the browser no longer does) and receives every row changed since the cursor plus the server's copy of everything sent. Both sides keep the newer version: words by `updatedAt`, SM-2 cards by `lastReviewedAt`. Deleted words stay on the server as tombstones so other devices learn about them; a word edited after its deletion comes back. Every write bumps a `change_seq` sequence, which is the cursor. The browser syncs about two seconds after a change, on start, on focus, when back online, and every five minutes. Review answers are synced too (§18). Custom tags and the daily review session stay per device; some settings sync since Phase 39 (§46). "Delete all data" signs out first, so it never empties the server.

**Workspace addition:**

```
crates/server/
├── Cargo.toml        # axum, tokio, sqlx, tower-http, argon2, jsonwebtoken, sabi-core
├── migrations/
└── src/
    ├── main.rs       # config, router, graceful shutdown
    ├── routes/       # auth.rs entries.rs stats.rs review.rs srs.rs
    ├── db.rs         # SQLx pool + queries
    ├── auth.rs       # JWT extractor
    └── error.rs      # AppError → JSON responses
```

CI: `cargo test --workspace` with a Postgres service container; deploy the server separately from GitHub Pages.

## 13. Dictionary lookup (Phase 6)

Lets you find a word and its meaning without leaving the app, and fills in the form for you. Works offline, needs no server.

| Concern | Choice |
|---|---|
| Data | **JMdict**, English, common words only (~22,700), from [jmdict-simplified](https://github.com/scriptin/jmdict-simplified). The full dictionary (~210,000 words) was left out: several MB for words a journal rarely needs |
| Licence | EDRDG licence (CC BY-SA 4.0). Credited in the footer, under the lookup box, in `README.md` and in the word list's header |
| Format | One word per line, tab-separated: spellings, readings, part-of-speech codes (`uk` = usually kana), senses (`;` between glosses, `\|` between senses). First line `# sabi-dict 1`. Up to 5 senses × 5 glosses; search-only, irregular and outdated spellings dropped. ~1.8 MB, ~0.7 MB gzipped |
| Build | `crates/dict-build` (native) converts the JSON, checks the file reads back, writes `public/dict/jmdict-eng-common-<date>.tsv`, removes older lists and updates `<meta name="sabi-dict">` in `index.html`. The output is committed, so builds and CI never download anything |
| Loading | `web::services::dictionary` fetches the file named by the meta tag the first time the lookup box is focused, parses it once (`core::dict::Dictionary`) and keeps it for the session. The service worker caches it like other build files; the dated name means a new list is fetched after an update, and the old one is pruned |
| Search | `core::dict`. Japanese: katakana and hiragana are treated alike; exact matches first (spelling as typed, then main forms), then words starting with the query, shortest first. Latin text searches English glosses (notes in parentheses ignored, leading "to" optional): whole-gloss matches, then gloss starts, then whole-word matches. JMdict has no frequency data, so ties go to earlier senses and glosses, native words over katakana loanwords, then words with more senses |
| Filling the form | **Use** (or Enter for the top result) sets reading, romaji (`core::romaji`, Hepburn without macrons: `とうきょう` → `toukyou`, `n'` before vowels) and translation (the first sense). The Japanese field keeps what was typed if it is one of the word's spellings, otherwise becomes the headword. Notes, tags and examples are untouched |
| Not covered | Nothing left from this list: inflected forms, romaji input and kanji details came in Phase 8 (§15), example sentences in Phase 10 (§17) |

---

## 14. Account controls (Phase 7)

Signed in, **Backup & sync → Account settings** offers three controls. Each one that changes something asks again: the current password, or a confirm button.

| Control | Route | What happens |
|---|---|---|
| Change password | `POST /auth/password` `{currentPassword, newPassword}` | New password (8–128 characters) stored; every other device is signed out; the asking device gets a fresh token and stays signed in |
| Sign out on all devices | `POST /auth/logout-all` → 204 | Every device is signed out, the asking one too. Words stay on each device and on the server |
| Delete account | `DELETE /auth/me` `{password}` → 204 | The `users` row is deleted; `ON DELETE CASCADE` removes its words, SM-2 cards, review sessions and logs. Words in the browser stay; the email can be used again |

**Ending sessions.** Access tokens are JWTs, which can't be recalled one by one. Instead `users.token_version` (migration `0002`) is copied into each token as `ver`, and the auth extractor compares it with the database on every request. Changing the password or signing out everywhere adds 1, which ends every older token; a deleted user has no row, so their tokens end too. Tokens from before Phase 7 have no `ver` and count as version 0, so nobody is signed out by the upgrade. The extra lookup is one indexed read per request, next to the database in the same region.

**Errors.** A wrong confirming password answers **403**, not 401, so the app can tell it from an ended session. When a sync gets 401 the app signs out on that device and says why; a sync that was already running when this device changed its password is retried with the new token instead.

## 15. Smarter dictionary (Phase 8)

Phase 6's lookup needed the dictionary form, typed in Japanese or English. Phase 8 removes both limits and adds kanji details. Everything stays offline.

| Concern | Choice |
|---|---|
| Inflected forms | `core::deinflect` undoes endings one rule at a time, Yomichan-style: `食べなかった` → (`かった` → `い`) `食べない` → (`ない` → `る`) `食べる`. Each rule says what kind of word it applies to and produces (ichidan, godan, 来る, する, i-adjective, ます form, て form, past, noun), so `ない` → `る` only applies to an adjective-like form. ~200 rules (godan rows are generated): polite, negative, past, て, ている, てしまう, たい, passive/potential, causative, imperative, volitional, ば, たら, たり, ず, すぎる, adjective forms, する nouns (`勉強した` → `勉強`), and the copula (`静かな` → `静か`). Up to 6 steps. Candidates count only if they are real words whose part of speech fits |
| Romaji | `core::romaji::from_romaji` reads Hepburn and kunrei (`shi`/`si`, `tsu`/`tu`), `nn` / `n'`, doubled consonants, `-` for `ー`, and macrons or circumflexes. Text that isn't entirely romaji (like `eat`) is left to English search |
| Matching | Keys are stored as `dict::search_key`: hiragana, `ー` written as the vowel before it (`コーヒー` = `こおひい` = `koohii`), and ぢ/づ as じ/ず |
| Ranking | Japanese: the query as a word, then dictionary forms of it as an inflected word (fewest steps first), then words starting with it. Latin text: whole English meanings, then the romaji word, then its inflections, then partial English matches, then romaji prefixes, so `go` stays 行く, not 五 |
| Kanji details | KANJIDIC2 (English) via jmdict-simplified. `crates/dict-build` keeps the kanji used by the word list plus every school kanji (~3,300), with strokes, grade, newspaper frequency rank, up to 6 on and kun readings and 6 meanings, in `public/dict/kanjidic2-en-<date>.tsv` (`# sabi-kanji 1`, ~215 KB, ~80 KB gzipped), named by `<meta name="sabi-kanji">`. Loaded together with the word list; if it fails, lookup still works without kanji |
| UI | A result found through an inflection says so (`from 食べなかった: negative → past`); a romaji query shows how it was read (`Reading "taberu" as たべる`). Each result has buttons for its kanji; one opens strokes, grade, frequency, meanings and readings, with okurigana dimmed. **Use** still fills in the dictionary form |
| Licence | KANJIDIC is EDRDG's too (CC BY-SA 4.0), credited next to JMdict in the footer, under the lookup box, in `README.md` and in the list's header |

## 16. Learning extras (Phase 9)

Flashcards rely on the learner being honest about "I remembered". Phase 9 adds two modes the app grades, and shows how reviewing is going. All on the device; no server changes.

| Concern | Choice |
|---|---|
| Modes | **Ask by**: Flashcards (as before), **Type reading**, **Pick meaning**. The choice is saved in `ReviewSession.mode` (serde default, so old sessions load as flashcards) and kept across days like the filter. Works with All, Favorites and Due: a right answer counts as "I remembered" / SM-2 pass, a wrong one as "Need review" / fail |
| Type the reading | The card shows the word only. `quiz::check_reading` accepts kana or romaji (`from_romaji`), any of several readings saved as `きれい、キレイ` or `きょう / こんにち`, katakana = hiragana, `ー` = the vowel, and either spelling of a long o/e (`ō` = おう or おお). "Don't know" counts as wrong. A word saved without a reading can still be asked if it is written in kana |
| Pick the meaning | The card shows the word and reading; `quiz::meaning_choices` picks up to 3 other meanings from the learner's own words (distinct, case-insensitive) and puts the right one at a random place. Keys 1–4 pick, Enter moves on |
| Fallback | A card that can't be asked that way (no reading for kanji; fewer than 2 words with meanings) is shown as a normal flashcard with a note saying why |
| History | Each answer is a `ReviewEvent { at, id, correct, mode }` in `sabi.reviewHistory.v1`, newest last, capped at 5,000. In backups since Phase 13 (§20). Synced since Phase 11 (§18); the SM-2 schedule, not the history, decides what's due. "Delete all data" clears it on the device (after signing out, so the server keeps its copy) |
| Stats | `history::ReviewStats::compute`: right answers over 7 and 30 days, answers in 30 days, review streak and best (from the review log, so days before Phase 9 count; a streak stays alive until the end of the day after the last review), answers per day for 14 days (right vs missed), words by schedule stage (not started, learning, learned = gap of 21+ days) and the 5 words missed most in 30 days. Shown under the card as **Your progress** |

## 17. Example sentences (Phase 10)

A word is easier to remember in a sentence. Phase 10 offers real sentences from Tatoeba next to each dictionary result. Offline, no server.

| Concern | Choice |
|---|---|
| Data | Tatoeba's Japanese index (`jpn_indices`, the former Tanaka corpus "B lines"), which lists the dictionary words in each sentence as `head(reading)[sense]{form}~`, plus the Japanese and English sentence files. Licence CC BY 2.0 FR: credited in the footer, under the lookup box and in the list's header, and every sentence links to its Tatoeba page |
| Matching | `dict-build examples` reads the current word list and matches each index word by spelling (or by reading for kana words), using the reading when the index gives one. Per word it keeps up to 3 sentences of 6–45 characters, preferring ones where the word is used in its first meaning, then ones Tatoeba marked as good examples (`~`), then lengths near 16 characters. About 14,300 of 22,700 words get sentences, ~28,000 sentences in all |
| Format | `public/dict/examples-tatoeba-<date>.tsv` (`# sabi-examples 1`): `S` lines (Tatoeba id, Japanese, English) and `W` lines (word key `spelling\|reading` → sentence numbers). ~3.5 MB, ~1.5 MB gzipped; named by `<meta name="sabi-examples">` and dated by the export, so a new export is fetched and the old file pruned like the other lists |
| Loading | Separate from the word list and only on demand: the first time *Example sentences* is opened under a result. Then kept for the session (and by the service worker for offline use). Once loaded, words without sentences show no button |
| Using one | *Use with this sentence* fills the word (as **Use** does) plus the form's example sentence and its translation; the example reading is left empty because Tatoeba has none. The form's example section opens when something fills it |

## 18. Synced review history (Phase 11)

Phase 9 kept answers on the device, so **Your progress** differed between a phone and a laptop. Phase 11 sends them through the sync server.

| Concern | Choice |
|---|---|
| Model | Answers are only added, never edited or deleted one by one. An answer is identified by its time (ms) and word id: the same answer sent twice is stored once, two devices can't produce the same one in practice |
| Protocol | `SyncRequest` and `SyncResponse` gain `history` (serde default, so older apps and servers still work). The browser sends answers newer than `SyncState.history_sent`; the server stores them, keeps the newest 5,000 per user like the browser, and returns answers added since the cursor, minus the ones just sent. `apply_history` merges them in time order and moves `history_sent` up to the newest answer confirmed, but never past an answer given while the request was in flight, so that one goes out next time. After the update, `history_sent` starts at 0 and the first sync sends every answer kept |
| Server | Migration `0003_review_history.sql`: `review_history (user_id, at, entry_id, correct, mode, change_seq)`, primary key `(user_id, at, entry_id)`, deleted with the account. Inserted in one `UNNEST` query with `ON CONFLICT DO NOTHING`; its `change_seq` counts toward the sync cursor. Answers for deleted words stay, as they do locally |
| Streak and calendar | The review streak and the **Cards reviewed** calendars use `history::review_days`: per day, this device's review log or the synced answers, whichever is higher. So a day reviewed on another device counts, and days logged before Phase 9 still count |
| Not synced | The daily review session (which card you're on), settings and custom tags stay per device. Backup files held words only until Phase 13 (§20) |

## 19. JLPT levels (Phase 12)

The JLPT publishes no official vocabulary lists, so levels come from Jonathan Waller's lists (tanos.co.uk, CC BY), as CSVs from open-anki-jlpt-decks (MIT).

| Concern | Choice |
|---|---|
| Data | `public/dict/jlpt-waller-<date>-<hash>.tsv` (hash since Phase 14), named by `<meta name="sabi-jlpt">`. One word per line: `level`, spellings, readings. `dict-build jlpt` strips notes in brackets, skips prefix/suffix rows (`～的`), and where a row matches a dictionary word (same reading, and a shared spelling or a kana-only word) writes that word's full spellings and readings, so other spellings match too. A word on several lists keeps the easiest level. About 7,600 words, 70 KB compressed |
| Lookup | `JlptList::level_of_word` for dictionary results (readings must overlap; spellings too unless either side is kana-only). `level_of(japanese, reading)` for saved words: a kana spelling matches by reading, a kanji spelling must be on the list with a matching reading |
| Loading | Fetched in the background at start-up (`AppState::jlpt`), because saved words show levels too; everything works without it, the badges and filters just don't appear. Cached offline by the service worker like the other lists |
| Storage | Nothing new on words: the level is looked up, not saved, so it follows list updates and needs no sync or server change. The Vault level filter is page state; the Review level is kept in `ReviewSession.level` (serde default) and narrows All, Favorites or Due |

## 20. Full backups (Phase 13)

The JSON backup used to be the list of words, so restoring it on a new device lost the spaced-repetition schedule and **Your progress**.

| Concern | Choice |
|---|---|
| Format | An object: `format: "sabi-no-nihongo-backup"`, `version: 2`, `exportedAt` (ms), `entries` (same word JSON as before), `srs` (word id → card, only cards of words in the file), `history` (answers), `customTags`, `reviewLog` (day → cards reviewed). `import::parse` tells it from the old list by the `entries` key; a plain list and `{v, data}` still import |
| Reading | Lenient, like words: a card, answer, tag or day that doesn't parse is left out, not the whole file |
| Restoring | Only adds. Words as before (same id → replaced). A card is taken unless the device's card was reviewed at the same time or later, and only for words now in the journal. Answers are added if their (time, word) isn't here, then capped at 5,000. Custom tags are added. Review counts keep the higher number per day. So importing the same file twice changes nothing |
| Sync | Restored cards differ from what the server confirmed, so the next sync sends them as usual. Restored answers may be older than the last one sent, so `history_sent` is moved back to just before the earliest one; the server stores each answer once, so ones it has are ignored |
| Not in backups | Settings, today's review session and the sync account stay per device |

## 21. Study by JLPT level (Phase 14)

| Concern | Choice |
|---|---|
| Page | `/jlpt`, a fifth tab (top bar labels shorten below 1024 px so five fit). Level cards with "have of total" and a bar; search (kanji, reading, meaning); **All / To learn / In journal**; 50 rows at a time with **Show more** |
| Meanings | The word list (0.8 MB) loads when the page opens. `JlptList::dictionary_words` finds each list word's dictionary word: same reading, and a shared spelling unless one side is kana-only; `best_match` prefers the exact entry the list was built from. N5–N2: 1–6% have none; N1: about 11%, words the common-word list lacks. Those rows say so and have no **Add** |
| In journal | `JlptList::in_journal(entries)` uses the same rule as the badges (`level_of`): a kana spelling matches by reading, a kanji spelling must be listed with a matching reading |
| Adding | `Word::to_draft`: headword, first reading, romaji, first sense, not starred; saved with `save_draft` like a word typed on Today (dated today, counts toward the daily goal, syncs, goes into review) |
| List fixes | `dict-build jlpt` now tries a row without a trailing する and without お/ご when not found (N4 misses 40 → 9), takes a kana row's only dictionary word of that reading (けが → 怪我), and keeps only the best match when several fit (ああ was listed twice). 7,583 words. The file name carries a hash of the contents: the service worker caches lists by name forever, so the corrected list needed a new name |

## 22. Sentence quizzes (Phase 15)

| Concern | Choice |
|---|---|
| Modes | `QuizMode::FillBlank` and `QuizMode::BuildSentence`, after Flashcards, Type reading and Pick meaning. Graded by the app and recorded in the review history like the other quiz modes (stored as `fillBlank` / `buildSentence`; an older server or app reads an unknown mode as flashcards) |
| Data | The word list and example sentences load the first time a sentence mode is picked. A saved word finds its dictionary word with `sentence::dictionary_word` (same spelling, or the same reading for a kana word, and a shared reading if one is saved), then its sentences with `ExampleList::for_word` |
| Fill the blank | `find_word` looks for the word as saved, then its readings, then shorter stems down to the kanji (食べる → 食べ), since sentences use other forms. The hidden part is a fixed-width blank; options are the word and up to three other saved words, picked with 1–4. The English is shown as a clue |
| Build the sentence | `pieces` splits a sentence (40 characters at most) into phrases: a run of kanji, katakana or other text plus the kana and punctuation after it (果物を, 食べるべきです). Sentences need 3 pieces; more than 6 are joined, shortest neighbours first. Checked by text, so identical pieces are interchangeable. **Clear** and **Don't know** as in the other modes |
| No question | A word with no usable sentence is shown as a flashcard with a note, as in the other modes |
| Not done | Typing the hidden word and splitting long kana runs came in Phase 19 (see §26); audio in Phase 16 |

## 23. Audio & listening (Phase 16)

| Concern | Choice |
|---|---|
| Settings | `Settings.voice` (a voice name, `None` = first Japanese voice), `speech_rate` (`SpeechRate`: slow 0.7, a bit slow 0.9 (default, as before), normal 1.0) and `auto_play`. Stored with the other settings, so per device: voices differ between devices anyway. Older settings load with the defaults |
| Speech | `services::speech::configure` is kept in step with the settings by an effect; `speak` uses the chosen voice if this device has it, else the first Japanese one. `japanese_voices` lists them and `voiceschanged` refreshes the list (Chrome fills it late) |
| Panel | **Audio** under **Ask by** on the Review page: voice, speed (plays a sample), auto-play, **Try it** |
| Listen mode | `QuizMode::Listen`: the word is read when the card appears (always, auto-play or not), a big button plays it again, and the meanings are picked as in Pick meaning (`picks_meaning`). The word appears once answered. Without speech support the card falls back to a flashcard |
| Auto-play | Reads each card when it appears in Flashcards and Pick meaning, not in modes where the sound tells the answer (`hides_sound`: Type reading, Fill blank) or the sentence modes; once answered, reads the word, or the full sentence in the sentence modes. Leaving the page stops speech |

## 24. Kanji practice (Phase 17)

| Concern | Choice |
|---|---|
| Page | The fifth tab is renamed **Study** (still `/jlpt`) and has two views: **JLPT words** (Phase 14) and **Kanji**. The view isn't remembered between visits |
| Your kanji | `kanji::your_kanji(entries, list)`: kanji in the saved words that the kanji list knows, each with the ids of the words using it; most used in your words first, then most common. The kanji list loads with the dictionary when the view opens |
| Details | Tap a kanji: meanings, on and kun readings, strokes, grade, frequency rank, and your words with it |
| Quiz | **Quiz me**: a random kanji of yours, alternately its meaning (`short_meaning`: first two meanings, without "radical" notes or "10**16") or its reading (`short_reading`: first on and kun, okurigana in brackets). Wrong options from your other kanji, plus the 30 most common when you have fewer than 8. Score kept for the session only; not part of SRS or the review history |
| Not done | Stroke order, writing practice. (Kanji SRS came in Phase 20, §27) |

## 25. Daily reminders (Phase 18)

| Concern | Choice |
|---|---|
| Setting | `Settings.reminder`: `enabled` and `at` (minutes after local midnight, default 19:00). Per device, like the rest of the settings; older settings load with reminders off |
| When | `reminder::is_time`: on, local time at or past `at`, and today not handled yet. The app checks on start and every minute while open. The last handled day is kept in `sabi.reminderShown.v1`. Turning it on or changing the time to one already past today starts tomorrow instead of firing at once |
| What | `reminder::message`: words left to today's goal and cards due; nothing to do means no notification (the day still counts as handled) |
| Showing | `services::notify`: through the service worker's `showNotification` when one is active (needed on phones; a click focuses or opens the app via `notificationclick` in `sw.js`), else `new Notification` from the page. Permission is read fresh from the browser each time, so one blocked in site settings shows as blocked |
| Limits | Browsers can't run a closed web page on a timer, so a closed app reminds on next open that day. Push from the sync server or Periodic Background Sync could lift this later |

## 26. Typing in Fill blank (Phase 19)

| Concern | Choice |
|---|---|
| Switch | **Pick / Type** next to **Ask by**, shown in Fill blank. `Settings.fill_blank_typed`, per device, default Pick. The mode recorded in the review history stays `fillBlank` either way |
| Typed answer | `FillBlank::check_typed`: right if it is the word as saved, the text hidden in the sentence, or one of the card's readings (kana or romaji, as in Type reading). A word hidden in kana also takes its romaji. Spaces are ignored. Keys 1–4 don't pick in Type |
| Splitting | `sentence::pieces` also splits after 、, after を, and after は が に で も へ と when that particle directly follows a kanji or katakana word and at least two more kana come next. It doesn't split before る り れ ろ ら っ (上がる, 広がって) or after で before き け る れ ろ た て (できる, 茹でる). In the shipped sentences this raises those Build can use (3–6 pieces, ≤40 characters) from 24,413 to 26,124 of 28,206 |
| Not done | Splitting all-hiragana sentences without particles; hints for typed answers |

## 27. Kanji in spaced repetition (Phase 20)

| Concern | Choice |
|---|---|
| Schedule | `kanji::KanjiSchedule`: an SM-2 `Schedule` keyed by the kanji itself, same rules as words (`SrsCard::review`). Stored in `sabi.kanjiSrs.v1`; synced since Phase 21 (§28). Kanji that drop out of your words keep their schedule, so it comes back if the word is added again |
| Quiz order | `kanji::due_kanji`: kanji due now first (reviews before new, oldest due first; new ones most used first), then ones coming back later today (a failed kanji returns in 10 minutes). The same kanji isn't asked twice in a row while another is due. Each answer passes or fails that kanji's card |
| Caught up | With nothing due, the quiz says so and offers **Practise anyway**: random kanji, labelled "Extra practice · schedule unchanged", that don't touch the schedule |
| Progress | `kanji::progress`: new, learning, learned (gap ≥ 21 days, as for words) and due today, shown above the kanji grid |
| Backup | Full backups gain `kanjiSrs`; `backup::merge_kanji_srs` keeps whichever card was reviewed later. Older files import without it. **Delete all data** clears it |
| Not done | Kanji in **Your progress** on the Review page |

## 28. Sync the kanji schedule (Phase 21)

| Concern | Choice |
|---|---|
| Protocol | `SyncRequest` / `SyncResponse` gain `kanjiSrs` (kanji → SM-2 card) and `SyncState` gains `kanjiSrs` (kanji → `lastReviewedAt` the server has). `sync::outgoing_kanji` sends cards that differ from that; `sync::apply_kanji` takes the server's card unless the local one was reviewed later, which then goes out next time. Older apps send no `kanjiSrs` and get it ignored on their side |
| Server | Migration `0004_kanji_reviews.sql`: `kanji_reviews (user_id, kanji, interval, ease, repetitions, lapses, due_at, last_reviewed_at, change_seq)`, primary key `(user_id, kanji)`, deleted with the account. Not tied to a word, so a kanji keeps its card when its words are deleted. Upsert only if the stored card wasn't reviewed later; `change_seq` counts toward the sync cursor. The response carries kanji cards changed since the cursor plus the server's copy of each one sent. Keys must be a single kanji and ease finite, else 400 |
| Web | Changes to the kanji schedule start the debounced sync like words and answers do. Restoring a backup's kanji schedule while signed in sends it on the next sync. Signing out keeps the local schedule |
| Not done | Kanji in **Your progress** |

## 29. Stats page (Phase 22)

| Concern | Choice |
|---|---|
| Page | `/stats`, linked from **All stats** above Your progress on Review and **Stats** on Calendar; not a sixth tab, since five tabs already fill mid-size screens |
| Numbers | `stats::LongStats::compute(entries, history, today, months, level_of)`: words per month for the last 12 months (by the word's date); answers and share right per quiz mode; words, answers and share right per JLPT level (N5→N1, then no level); up to 10 hardest words (at least 3 answers, some missed, lowest share right first, compared exactly); totals (words, days logged, first date, answers, right) |
| Deleted words | Their answers count in the totals and by mode, not by level or among the hardest |
| Kanji | `kanji::progress` over your kanji. The kanji list loads only for someone who has a kanji schedule (they used the quiz, so it's cached); others see a pointer to Study → Kanji |
| Limits | Answers come from the review history, which keeps the newest 5,000 |

## 30. Hints for typed answers (Phase 23)

| Concern | Choice |
|---|---|
| Where | Type reading, and Fill blank when set to Type. Not in the pick-from-four modes, where a hint would give the answer away |
| What it spells | `quiz::hint_answer`: the first saved reading as written (きれい from きれい、キレイ); a kana word with no reading is its own answer; Fill blank falls back to the word itself. No Hint button when there is nothing to spell |
| Steps | `quiz::hint(answer, level)`, at most `MAX_HINTS` = 2: the first character (た…), then its length too (た○○). A one-character answer shows ○ first |
| Scoring | Right after a hint: "Right, with a hint", recorded as right in the history. In Due it is `Rating::Hard`: intervals 1, 3, then the last one × 1.2 (at least a day longer), and ease −0.15 (not below 1.3). All, Favorites and the mark buttons are unchanged |
| Sync | `Rating` is not sent; only the resulting card, so the server needs no change |

## 31. Kanji in Your progress (Phase 24)

| Concern | Choice |
|---|---|
| Storage | Each kanji quiz answer (practice too) is a `ReviewEvent` with id `kanji:<kanji>` (`history::kanji_event_id`) and mode `choice`, plus a count in today's review log. It rides the same history: sync, backups, the 5,000 cap |
| Why not a new mode | A new `QuizMode` would break older app versions reading the synced history. With the id prefix the server needs no change; older versions see an answer for a word they don't have, which only nudges their overall share right |
| Word figures | Your progress tiles, the two-week chart, missed most, and every Stats figure except Kanji count word answers only |
| Kanji figures | Your progress: kanji answers and share right over 30 days, the 5 kanji missed most. Stats: all-time share right and up to 10 hardest kanji (at least 3 answers) |
| Streak | Days with any answer, words or kanji |

## 32. Word lists (Phase 25)

| Concern | Choice |
|---|---|
| Storage | A word's lists are tags named `list:<name>` (`core::lists`). They sync, back up, import and export with the word, so the server and older app versions need no change; older versions show them as ordinary tags and keep them when the word is edited |
| Names | Spaces collapsed, at most 40 characters (`lists::MAX_NAME`); a list exists while some word is in it |
| Tags | List tags are left out of the tag row, the tag picker, saved custom tags (`tags::new_custom_tags`) and card tag chips; cards show lists as their own chips |
| Vault | **Lists** row with word counts (`lists::counts`), `VaultFilter.list`; with a list chosen, **Review this list** and **Export list** |
| Export | `backup::to_json` of the list's words with no schedule or history, saved as `sabi-list-<name>.json` (`lists::file_slug`); importing it adds the words with their lists |
| Review | `ReviewSession.list`, kept from day to day like the level; a **List** choice beside **JLPT**; an empty deck offers **Review all words** |

## 33. Managing word lists (Phase 26)

| Concern | Choice |
|---|---|
| Rename | `lists::rename` swaps the `list:<name>` tag on every word in the list; if the new name exists the lists merge, and the Vault asks first |
| Delete | `lists::delete` takes the tag off every word; the words stay |
| Many words | **Select words** in the Vault turns each card into a checkbox; `lists::set_many` adds to a list or takes out of the chosen one. The selection survives filter changes and counts only words that still exist |
| Sync | Only words that change get a new `updated_at`, always later than the old one, so they sync like any edit and no server change is needed |
| Review | `ReviewSession.list` follows a rename and is cleared by a delete on the same device |
| Study | An optional list name; JLPT words added while it is filled in go into that list. They no longer get the default "Favorite" tag, since they aren't starred |

## 34. Grammar notes (Phase 27)

| Concern | Choice |
|---|---|
| Content | 30 points (60 since §38) in `core::grammar::POINTS`, written for this app and built into it: title, meaning, rough level, pattern, explanation and at least two examples with kana readings. A test checks ids, completeness and that readings fit their sentences |
| Links | A word's points are tags named `grammar:<id>`, like lists (§32): they sync, back up and import with the word, with no server change. Ids are permanent; links to points a version doesn't know are kept but not shown |
| Hiding | `tags::is_special` covers both list and grammar tags, which stay out of the tag row, the tag picker, saved custom tags and card tag chips. Versions before Phase 27 show them as ordinary tags |
| Study | **Grammar** view: search, **With my words**, and per point its linked words (with their example sentence) and a search to link more |
| Word form | A **Grammar** choice; cards show linked points as their own chips |

## 35. Word forms (Phase 28)

| Concern | Choice |
|---|---|
| Rules | `core::conjugate`, the opposite of `deinflect`. The class comes from the word's JMdict part of speech (first one that conjugates). Covers る- and う-verbs, する, 来る, 行く, ある, くれる, honorific 〜る (くださる), 問う, い- and な-adjectives and いい. Literary classes (愛する, 信ずる) get no forms rather than wrong ones |
| Checking | A test conjugates every covered word in the shipped dictionary and undoes each form with the separate `deinflect` rules; irregular classes have their own tests |
| Your words | Matched to the dictionary by spelling and reading, then shared meaning (帰る and 変える, or the two いる). Nothing is stored: forms are worked out when shown |
| Left out | "Want", "can", passive, causative, "let's" and command for a short list of verbs nobody does on purpose (分かる, できる, ある…). Other forms that are correct but rarely said are still shown |
| Quiz | Types a named form; basic forms (plain and polite negative, past and negative past, polite, て) or all. Accepts kana, romaji or the written form, ではない for じゃない, and 〜ありません(でした) for an adjective's 〜ないです, 〜なかったです. No change to schedules; answers were for the session only until §39 |

## 36. Grammar quiz (Phase 29)

| Concern | Choice |
|---|---|
| Questions | `core::grammar_quiz::GAPS`: a gap and three wrong choices for each example, written by hand, because a random particle is often right too (今日が寒い). A wrong choice either breaks the sentence or doesn't say what its English says. A test checks that each gap filled in is the example itself |
| Answers | Review history events with the id `grammar:<point>`, like kanji answers (§31): they sync, back up, and count toward the streak and reviews per day, with no server change. `ReviewEvent::is_word` keeps both out of word accuracy. Versions before Phase 29 count them in their word accuracy |
| Score | Worked out from the history: right answers among the last 5 per point. Under 80% is **To reread** |
| Order | Random, weighted from 6 (nothing right lately, or not tried) to 1 (five right of five); never the same point twice in a row. No schedule: so few points don't need one |

## 37. Study overview (Phase 30)

| Concern | Choice |
|---|---|
| Overview | One card per part of the Study page, plus word reviews (links to Review). Numbers are worked out from what is already saved; anything due or weak is in the accent colour. Kanji and forms wait for the dictionary, the rest shows at once |
| Last tab | `Settings::study_tab`, on this device like the other settings; first time, Overview |
| Your progress | Grammar quiz answers of the last 30 days get a tile like kanji (§31): share right and points missed most. Both come from `history::QuizStats` |

## 38. More grammar points (Phase 31)

| Concern | Choice |
|---|---|
| Content | 30 more points at about N4 (passive, causative, conditionals, giving and receiving, guesses, reasons and so on), each with two examples and their quiz gaps, held to the same tests as the first 30 |
| Level | `Settings::grammar_level`: all, N5 or N4, on this device. It narrows the list and the quiz, so new N4 points don't turn up in a beginner's quiz. The overview and Your progress count every point |
| Older versions | Links and answers for points a version doesn't know are kept but not shown, as planned in §34 |

## 39. Forms progress (Phase 32)

| Concern | Choice |
|---|---|
| Answers | Review history events with the id `form:<name>` (`Form::id`), like kanji and grammar answers (§31, §36), so they sync and back up with no server change. "Show answer" counts as wrong. Versions before Phase 32 count them in their word accuracy |
| Score | `core::score`, shared with the grammar quiz: the last 5 answers, under 80% is weak. Kept per form, not per word or verb type |
| Order | A word at random, then one of its forms, weighted as in §36. Choosing the form first would ask the same few words again and again when a form fits few of them |
| Where | **Your forms** on the Forms tab, the Word forms card on the Overview, and a tile in Your progress |

## 40. Listening (Phase 33)

| Concern | Choice |
|---|---|
| What | Two exercises the Review page's Listen mode (§23) doesn't have: type a word you heard, and pick the meaning of a sentence you heard (the grammar examples; wrong choices are other examples, of the same level if one is chosen) |
| Words | The saved reading is read, not the kanji, which voices can misread. A reading ending in は or へ that isn't a particle (母) is read in katakana, or voices may say "wa". Typed kana, romaji or the written word counts; こんにちは also as こんにちわ |
| Answers | History events with the id `listen:<word id>` or `listen:grammar:<point>`, as in §31 and §39. Kept apart from word accuracy: hearing is a separate skill. Scored with `core::score`, weak ones first |
| Voice | The browser's, as in §23, with **Play slowly** at 0.6 of the chosen speed. A note says so when the device has no Japanese voice. Nothing plays before a tap, as browsers block it |
| Older versions | Count these answers in their word accuracy, as with §39 |

## 41. Daily study goal (Phase 34)

| Concern | Choice |
|---|---|
| Goal | `Settings::study_goal`, answers per day: none (default), 10, 20, 30, 50 or 100. Off at first, so the daily reminder doesn't start asking for more on its own. Synced since Phase 39, like the word goal (§46) |
| Counting | Every answer, right or wrong: `history::answers_on`, the same figure as today in the review heatmap, so synced answers count. The streak of words logged is separate, as before |
| Where | `StudyGoalCard` on Today and the Study overview; confetti when an answer meets the goal. On phones, Streak and Collection now share a row to make room |
| Reminder | Adds "answer N more questions", less the cards due, since reviewing them counts too |

## 42. Numbers & counters (Phase 35)

| Concern | Choice |
|---|---|
| Data | `core::numbers`, written for this app: 24 counters (19, and 頭, 羽, 着, 足 and 軒 since Phase 51), each with its readings for 1–10 (hours and months to 12, days to 31, 20 for age) and for 何. Plain numbers to 99,999 are read by rule |
| Why not by rule | Counter readings have too many exceptions (四時, 二十日, 三階), so they are listed. A test checks the tables against the sound-change rules, so a slip in one shows up |
| Right answers | The usual reading comes first and is the one shown and spoken; others in use (じっぽん, はちほん, しちにん) count as right. Kana or romaji only: typing the kanji or digits isn't an answer. 一日 is ついたち, as the counter is the day of the month |
| Irregular | Marked when the reading isn't the number's and the counter's put together |
| Answers | History events with the id `number:<counter>:<n>` (`n` is 0 for 何), or `number:to100` and `number:big` for plain numbers, as in §31, §39 and §40. A question picks a set, then a number in it, both weighted with `core::score` |
| Voice | Reads the usual reading in katakana, not the kanji, which voices can misread |
| Older versions | Count these answers in their word accuracy, as with §39 |

## 43. Furigana (Phase 36)

| Concern | Choice |
|---|---|
| Placing | `core::furigana::align` matches the kana in the text against the reading; what is left between them belongs to the kanji. Neighbouring kanji share one reading (日本語, にほんご) |
| Doubt | A reading that doesn't fit, or fits in more than one way (好き嫌い), gets no furigana and is shown beside the text as before: no reading is better than a wrong one. Spaces between words in a reading help to decide. Of the 17,007 dictionary words with kanji, 6 can't be placed |
| Sentences without a reading | Tatoeba sentences have none. Only the saved word is marked, as saved or in a form that keeps some of its kana (食べました). Never from the kanji alone, which may be read another way (来る, 来ます), and not for a word with several readings |
| Quizzes | Shown before answering only where the reading was already shown (flashcards, Pick meaning) |
| Setting | `Settings::hide_furigana`, on by default; synced since Phase 39 (§46). Off brings back the reading beside the text |
| Markup | `<ruby>` with `<rp>`, left out when text is selected |

## 44. Quiz rounds (Phase 37)

| Concern | Choice |
|---|---|
| Where | The word form, grammar, listening, number, verb pair (§45) and particle (§47) quizzes, and mixed practice (§48). Reviews end on their own, when nothing is due |
| Length | `Settings::round_length`: 10 (default), 20 or no end, one choice for all of them; synced since Phase 39 (§46). Changing it on the way keeps the answers so far |
| State | `core::rounds::Round`, in memory only. Every answer is in the review history already, so leaving early loses nothing but the results |
| Missed | Each question once, in order. Going over them asks exactly those, whatever the length, with any choices in a new order; what is missed again can be gone over again. These answers count like any other |
| New round | Choosing other questions (level, forms, set, exercise) starts one |

## 45. Verb pairs (Phase 38)

| Concern | Choice |
|---|---|
| Data | `core::verb_pairs`, written for this app: 39 common pairs, each verb with its meaning and an example sentence in kana for furigana. A test checks each verb against JMdict: its spelling, reading, verb class, and that it is marked intransitive or transitive |
| Questions | An example with the verb taken out, and both verbs of the pair in the same form, built by `core::conjugate`. Each sentence has が or を before the verb, as a sentence without either could often take both (毎朝六時に起きる / 起こす) |
| Answers | History events with the id `pair:<id>`, as in §31, §39, §40 and §42, scored with `core::score`, weak pairs first. Older versions count them in their word accuracy, as with §39 |
| Where | A Verb pairs tab on the Study page, a card on the Overview, a tile in Your progress, and rounds as in §44 |

## 46. Sync your settings (Phase 39)

| Concern | Choice |
|---|---|
| What | `core::settings::SharedSettings`: daily word goal, speech speed, auto-play, typed fill-blank, grammar level, study goal, furigana and round length. The theme, the voice (voices differ between devices), the reminder and the Study tab stay with each device |
| Merge | One copy per account with the time it last changed (`Settings::shared_updated_at`). Whichever copy changed later wins, the whole copy rather than each setting: settings rarely change on two devices at once, and one time is simpler to get right. On a tie the server's stays |
| Changing | `Settings::change` stamps the time only when a shared setting changed, always later than the last stamp. Settings chosen before Phase 39 count as changed at time 1, so they reach the server but lose to any change made since |
| Server | `user_settings` table (migration 0005): the JSON as sent, its time and a `change_seq`. Sent back when it changed since the cursor or the device sent a copy. Copies over 8 KB, without a time or not an object are refused |
| Newer versions | Settings this version doesn't know are kept in the copy (`shared_newer`) and passed on, so an older device doesn't erase them. A copy this version can't read leaves its settings as they were |
| Backups | Settings aren't in the JSON backup, as before |

## 47. Particles (Phase 40)

| Concern | Choice |
|---|---|
| Data | `core::particles`, written for this app: 11 particles (は, が, を, に, で, へ, と, から, まで, も, の) with what each does, and 57 sentences in kana for furigana, each with a note on why its particle fits |
| Choices | Four, the right one and three listed with the sentence. Two particles often both fit (学校に行く, 学校へ行く; 友達に会う, 友達と会う), so the wrong ones are chosen by hand for each sentence, never drawn at random, and the note names the other one that fits |
| Answers | History events with the id `particle:<key>`, as in §31 and §45, scored per particle with `core::score`: a weak particle comes up more often, then any of its sentences, never the same one twice running. Rounds keep the sentence, so going over the missed ones asks those sentences |
| Checks | A test checks each sentence: the gap is its particle, the wrong ones are other particles, the reading lines up for furigana |
| Where | A Particles tab on the Study page, a card on the Overview, a tile in Your progress, and rounds as in §44 |

## 48. Mixed practice (Phase 41)

| Concern | Choice |
|---|---|
| What | A card on Today that runs one round with questions from grammar, word forms, numbers, verb pairs, particles and, since Phase 47, sentence building (`Kind::Sentences`, the same `BuildView` as Study → Sentences, the last 30 sentences waiting), counters (§56) and similar kanji (§57) since Phase 53, keigo (§59) since Phase 55 and giving (§60) since Phase 56, and those need no saved words. The kanji quiz and listening stay on their own: listening needs sound on, and the kanji quiz is about your saved words |
| Which kind | `core::mixed::next_kind`: each kind that can be asked weighs 1, or 2 if it has weak items (under 80% of its last 5), and never the kind just asked. Word forms count only once the dictionary is loaded and you have a verb or adjective |
| Which question | Each kind's own pick, as in its quiz: grammar at the level chosen in Study → Grammar, basic word forms, any number set, and particles not asked lately |
| Answers | The same history ids as each quiz (§31, §39, §42, §45, §47), so they count toward its scores, today's study goal and the streak; there is no separate mixed score |
| Views | Fill the gap (grammar, verb pairs, particles, counters, similar kanji, keigo, giving: `core::mixed::Choice`) or type the answer (word forms, numbers, checked as in their quizzes). Rounds as in §44; going over what was missed asks those questions again |

## 49. Word form cards (Phase 42)

| Concern | Choice |
|---|---|
| What | A form missed in the word form quiz or mixed practice (食べる, polite past) becomes a card, reviewed on the Review page under **Word forms to review** by typing the form, as in the quiz |
| Key | `"<word id>/<form id>"` (`core::form_cards::key`), in its own schedule `sabi.formSrs.v1`, apart from the words' schedule: knowing 食べる is a different thing from knowing 食べませんでした |
| Schedule | SM-2 as for words: a miss is due again in 10 minutes, then 1 day, 6 days, × ease. A card whose interval reaches 21 days is **known** and not asked again. Missing the form in a quiz starts the card over (once: a card already starting over isn't penalized twice) |
| Answers | Reviewing a card also records a `form:` answer (§39), so it counts toward that form's score, the study goal and the streak |
| Sync | `formSrs` in the sync request and response, table `form_reviews` (migration 0006), whichever card was reviewed later wins, as for kanji cards. Not tied to `daily_entries`: the app drops cards of deleted words when it loads. The server accepts only keys that read (`form_cards::parse_key`) |
| Backup | `formSrs` in full backups (cards of words in the backup only); restoring takes a card unless the one here was reviewed later |
| Today (Phase 44) | `AppState::form_due_count` (cards due before the end of today, from `form_cards::progress`). Today's due banner names words and word forms; **Review forms** opens the Review page with the form review started (`open_form_review`) and scrolled to. The Study overview's Word reviews card adds them, and the reminder counts them among its due cards, so `Todo` didn't change |

## 50. Mistakes notebook (Phase 43)

| Concern | Choice |
|---|---|
| What | A card at the top of Study → Overview listing what you got wrong, and **Practise these**. Hidden while there is nothing in it, though a round under way stays until it is closed (Phase 53; before, getting the last one right hid the answer and the results) |
| What counts | `core::mistakes::mistakes`: for each answer id of the grammar, form, number, verb pair, particle, sentence building, counter, similar kanji, keigo and giving quizzes (and mixed practice, which uses the same ids), the last answer in the last 30 days was wrong. Words, the kanji quiz and listening have their own reviews and are left out |
| Granularity | Answers are kept by topic (a point, a form, a number item or set, a pair, a particle, a counter, a kanji), not by question (§39, §45, §47), so the notebook lists topics. No new data is stored or synced: it is worked out from the answer history |
| Practice | A mixed practice round (§48) of a fresh question about each topic, the latest first, at most 20: `grammar_quiz::about`, `numbers::about`, a random example of the pair or sentence of the particle, a thing the counter is for (`counting::about`), the kanji in one of your words or its built-in one (`similar_kanji::about`), and a form for one of your words that has it (the dictionary is loaded first). **New round** builds it again from what is still in the notebook; going over what was missed works as in §44 |

## 51. Sentence building (Phase 45)

| Concern | Choice |
|---|---|
| What | Study → Sentences: the English, then the sentence's pieces shuffled; tap them into order, **Check**, and see the sentence with furigana, where it comes from and **Listen**. Runs in rounds (§44) |
| Sentences | `core::building::lines`: every grammar example, particle sentence and verb pair example (brackets removed) that cuts into 3 to 7 pieces with more than one kind of piece: 254 (118, 58, 78) |
| Pieces | Their readings are written words apart, so `building::pieces` aligns the furigana (§43) and cuts where the reading has a space or a comma; punctuation stays with the word before. A kanji run read across two words (毎朝新聞) stays whole. More than 7 pieces: the shortest neighbours are joined. Pieces with the same text are interchangeable |
| Ids | `build:` and `g-<point>-<n>`, `p-<sentence>` or `v-<pair>-<n>`; scores are kept per sentence, missed or untried ones weigh more, and the last 30 asked wait. Example numbers count from 1 in the order written, so new examples go at the end |
| Elsewhere | An overview card and a **Sentence building** tile under Your progress. Since Phase 47 also in mixed practice (§48) and the mistakes notebook (§50), where a sentence is its own topic: `Topic::Sentence`, titled by the Japanese with the English as its note, and practising it builds that sentence again. The Review page's **Build the sentence** (Phase 15) stays: it uses Tatoeba sentences of your saved words, cut by `sentence::pieces` |

## 52. Weekly summary (Phase 46)

| Concern | Choice |
|---|---|
| What | **This week** on the Review page, under the word form cards and above Your progress: answers, percent right, days studied (of 7) and new words, each against the week before; percent right for each quiz with answers in either week; the three things missed most this week. Hidden with nothing in either week |
| Weeks | The last 7 days to today and the 7 before, not calendar weeks, so it is never a half-empty week. Days are local, as for the streak |
| Answers | `core::weekly::weekly` sorts answers as the Review page's figures do (`Quiz::of`): words (reviews and word quizzes), kanji, grammar, forms, listening, numbers, verb pairs, particles and sentence building. Answers this version doesn't know are left out |
| Missed most | This week's answers by quiz and topic with a miss, most misses first, then the worst share; named as the figures name them. Nothing new is stored or synced |

## 53. Build what you hear (Phase 48)

| Concern | Choice |
|---|---|
| What | A third exercise on Study → Listening, **Build what you hear**: one of sentence building's 254 sentences (§51) is read aloud and you tap its pieces into order. The English is hidden until you check, then shown with the sentence. **Play again** and **Play slowly** as in the other exercises; rounds and practising what you missed as everywhere |
| View | The same `BuildView` as Study → Sentences and mixed practice, with `heard` to hide the English |
| Answers | Listening answers, `listen:build:<line id>` (`core::listening::line_key`), so they count in the Listening figures and the weekly summary, not in sentence building's. Weighted with `core::score` like the rest: missed or not heard yet first, the last 30 kept from coming back soon (`listening::next_line`). Not in the mistakes notebook, which leaves listening out (§50) |

## 54. Group by kanji (Phase 49)

| Concern | Choice |
|---|---|
| What | **Group by kanji** in the Vault: a group for each kanji in two or more of the words shown, with its meaning and the words in a line; tap it for their cards. Study → Kanji (§24) shows one kanji's words at a time; this shows them all side by side |
| Groups | `core::vault::by_kanji`: most words first; a word is in the group of every kanji it shares. Then *No shared kanji* and *Without kanji*, so every word is somewhere. Groups are made from the filtered words, so search, tags, levels, lists and selecting work as in the plain view |
| Kanji list | Grouping needs only the words. Meanings come from the dictionary's kanji list when it has loaded |
| Setting | `vault_by_kanji`, kept with the device and not synced |

## 55. Kanji group practice (Phase 50)

| Concern | Choice |
|---|---|
| What | **Practise** on each kanji group (§54), on the words shown there: type every reading, then pick every meaning. It takes the place of the groups until **Back to groups**, or until you start selecting. Not offered for *No shared kanji* and *Without kanji*, whose words have nothing in common |
| Questions | `core::group_practice::round`: up to 8 words, lowest `core::score` first (unanswered words count as lowest). Readings come first because a meaning question shows the reading. A word with no reading saved is asked only its meaning |
| Wrong meanings | From the group's other words first, then all your words (`quiz::meaning_choices_near`) |
| View | The Review page's `QuizCard` with hints and keys 1 to 4, and the study quizzes' rounds (§44); the round's length is the group's, not the one chosen for the study quizzes |
| Answers | Ordinary word answers in the history, by word id and mode, so nothing new is stored or synced. They count toward the goal, streak and figures but don't touch the word's SM-2 schedule, as with Review's own practice |

## 56. Pick the counter (Phase 51)

| Concern | Choice |
|---|---|
| What | A second quiz on Study → Numbers: a thing and how many (2 to 10) in English and Japanese, and the same number with four counters. §42's quiz asks how a count is read; this asks which counter to use |
| Data | `core::counting::THINGS`, written for this app: 125 things over 13 counters, at least 6 for each. つ is left out, as it would do for most things |
| Fair choices | A thing lists other counters people use for it (匹 for うさぎ, 着 for シャツ), and those are never offered. One wrong counter is a similar one if it can be (匹, 頭, 羽; 枚, 着, 足) |
| Answers | `number:pick:<counter>`, so they count in the Numbers figures and the weekly summary. Scored per counter and weighted with `core::score`, apart from the reading quiz's scores; the last 30 things wait. In mixed practice and the mistakes notebook since Phase 53 |
| Older versions | Count these answers as Numbers and leave them out of what was missed most |

## 57. Similar kanji (Phase 52)

| Concern | Choice |
|---|---|
| What | A second quiz on Study → Kanji: a word with one kanji left out, its reading and meaning, and up to four look-alikes. After answering, the options side by side with their meanings (kanji list) and a word each. Works with no saved words |
| Data | `core::similar_kanji::SETS`, written for this app: 212 kanji in 55 sets of 3 to 6, each kanji in one set, with a word each. The words and readings were checked against the shipped JMdict list, including that no look-alike in the gap makes another word with the same reading. A test checks that no word contains another kanji of its set |
| Your words | Half the questions are about a kanji in your words, with one of those words, while any is left that wasn't asked lately. A plain weight would hardly show them to someone with few words. Words holding two kanji of the set, or whose meaning or reading shows the kanji, aren't used |
| Answers | `kanji:similar:<kanji>`. `ReviewEvent::kanji` reads both forms, so they count in the Kanji figures, statistics and weekly summary, but scores for picking are kept apart and `kanji_srs` doesn't change. In mixed practice and the mistakes notebook since Phase 53 |
| Older versions | Know these as kanji answers (by the prefix) but not which kanji, so they leave them out of the Kanji figures |

## 58. Verb pairs in context (Phase 54)

| Concern | Choice |
|---|---|
| What | A second quiz on Study → Verb pairs, **In context**: a situation in English, and the same noun with each verb of the pair (ドアが開きました / ドアを開けました). The first quiz (§45) gives the particle away; here what you mean decides |
| Data | `core::pair_scenes::SCENES`, written for this app: for each of the 39 pairs one noun both verbs can take, with a situation for each verb. The Japanese is built with `core::conjugate`: 〜ました, or 〜ています for how things are |
| Only two choices | A wrong particle with the right verb isn't offered: it is often good Japanese for something else (ドアを開きました with ひらく, or パンが焼けました as "could bake") |
| Answers | `pair:<id>`, the same as §45, so both quizzes share a pair's score, the mistakes notebook and the weekly summary, and older versions understand them |
| Mixed practice and the notebook | Since Phase 57 a verb pair question there is a §45 sentence or a situation, by chance (`Ask::pair`). It stays one kind (`Kind::Pairs`), so verb pairs come up as often as before. An answer is kept by pair, not by quiz, so a pair missed in one may come back as the other. Both places and the Study quiz show a situation with the same `SceneView` |

## 59. Keigo (Phase 55)

| Concern | Choice |
|---|---|
| Data | `core::keigo`, written for this app: 16 everyday verbs, each with its respectful and humble verb, and 64 sentences, two for each side. A sentence keeps only the ending in its gap (ます, ました) and the verb's stem is put in, so all four choices have the same ending. A test checks the stems of the verbs JMdict has against `core::conjugate` |
| One answer | Choices are the word's two verbs and another word's two. Words that come too close are never offered together (`CLOSE`): 伺う can also mean go, いただく is both eat and receive, and a letter can be 拝見 or 拝読 |
| Who | The sentence or its English says who does it. Some are about the speaker's family or staff, told to an outsider, where the humble verb is right |
| Left out | Forms made by rule for any verb (お + stem + になる / する) appear only where a word has no verb of its own, such as 待つ. 丁重語 isn't told apart from 謙譲語: 参る, おる, 申す and いたす are listed as humble, as most textbooks do |
| Answers | History events with the id `keigo:<word id>`, as in §47. Older versions count them in their word accuracy, as with §39 |
| Where | A Keigo tab, a card on the Overview, a tile in Your progress, the weekly summary, mixed practice (§48) and the mistakes notebook (§50). The quiz uses mixed practice's `ChoiceView` and `mixed::Choice` |

## 60. Giving and receiving (Phase 56)

| Concern | Choice |
|---|---|
| Data | `core::giving`, written for this app: あげる, くれる and もらう, and the same three after a て-form, each with a pattern, a rule and six sentences. As in §59 a sentence keeps only its ending in the gap. A test checks the forms against `core::conjugate` |
| One answer | The choices are always the three verbs. 私は友達に本を＿＿ takes both あげました and もらいました, so the English, shown with the question, says which way it goes |
| After answering | Who gives and who gets ("From your friend to you."), then the rule |
| Polite verbs | 差し上げる, くださる and いただく are in Keigo (§59), not here |
| Answers | History events with the id `giving:<verb id>`, as in §47. Older versions count them in their word accuracy, as with §39 |
| Where | A Giving tab, a card on the Overview, a tile in Your progress, the weekly summary, mixed practice (§48) and the mistakes notebook (§50) |

## 61. Study groups (Phase 58)

| Concern | Choice |
|---|---|
| Why | Twelve tabs filled three rows on a phone, in the order they were added |
| Groups | Overview, Words (JLPT, Kanji, Verb pairs, Numbers), Grammar (Notes, Forms, Particles, Giving, Keigo, Sentences) and Listening, in one row; the parts of the group you are in are in a second row (`components::study_tabs`). Overview and Listening have one part, so no second row. Sentence building is with Grammar, whose sentences it uses |
| Opening a group | On its first part, so the way to a part is always the same. Tapping the group you are in keeps your place |
| Saved tab | `Settings::study_tab` still holds the part (§37), and the group follows from it, so nothing saved changes |
| Overview | The same cards under the same headings. Word reviews are with Words though they open Review |

## 62. Open questions

None blocking. Decisions are recorded in §1.1.
