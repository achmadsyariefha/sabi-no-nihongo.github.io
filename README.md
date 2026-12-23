# Sabi no Nihongo · 一日一語

A daily Japanese word journal, written in Rust (Leptos + WebAssembly) and hosted on GitHub Pages.
Design: [docs/DESIGN.md](docs/DESIGN.md).

## Run locally

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
trunk serve --open
```

## Test

```bash
cargo test -p sabi-core -p sabi-web
cargo clippy -p sabi-core -p sabi-web --target wasm32-unknown-unknown -- -D warnings
```

Server tests need an empty Postgres database (they skip without one):

```bash
SABI_TEST_DATABASE_URL=postgres://user:pass@localhost:5432/sabi_test cargo test -p sabi-server
```

## Deploy

Pushing to `main` runs `.github/workflows/pages.yml`, which tests, builds with `trunk build --release` and publishes `dist/` to GitHub Pages.
In the repo settings, set **Pages → Source** to **GitHub Actions** once.

The site is served at <https://achmadsyariefha.github.io/sabi-no-nihongo.github.io/>. CI picks the base path from the repo name, so it also works at the domain root if the repo is moved to an account named `sabi-no-nihongo`.

To try a subpath build locally: `trunk build --public-url /sabi-no-nihongo.github.io/` (in Git Bash, prefix with `MSYS_NO_PATHCONV=1`).

## Dictionary

The add/edit form has a **Look up a word** box. It searches an offline word list (about 22,700 common words from [JMdict](https://www.edrdg.org/wiki/index.php/JMdict-EDICT_Dictionary_Project)) and fills in the reading, romaji and translation. You can type:

- kanji or kana: `食べる`, `たべる`, `コーヒー`
- an inflected form: `食べなかった`, `飲みました`, `勉強した` find `食べる`, `飲む`, `勉強`, with a note on what was undone (negative → past)
- romaji: `taberu`, `tabeta`, `koohii`, `tōkyō`
- English: `eat`, `coffee`

Each result also shows its kanji; tap one for its stroke count, school grade, readings and meanings (from [KANJIDIC](https://www.edrdg.org/wiki/index.php/KANJIDIC_Project), about 3,300 kanji). Both lists (`public/dict/*.tsv`, about 0.8 MB compressed together) are downloaded the first time someone looks a word up, then kept for offline use.

About 14,300 of the words have **example sentences** (up to three each, about 28,000 sentences from [Tatoeba](https://tatoeba.org)): open *Example sentences* under a result, then *Use with this sentence* to fill in the word and the form's example fields. That list (about 1.5 MB compressed) is downloaded the first time someone opens a word's examples.

Words on the JLPT lists show their level (**N5**–**N1**) in lookup results, on saved words in the Vault, on Today and on review cards. The Vault can be filtered by level, and the Review page has a **JLPT** choice that narrows any deck (All, Favorites or Due) to one level. A word on more than one list gets the easiest level. The levels list (about 7,600 words, 70 KB compressed) loads in the background when the app starts.

**Word lists** group words under a name, such as "Restaurant" or "Lesson 3". In the word form, pick lists under **Lists** or type a new name and press **Add**; a word can be in several lists. The Vault has a **Lists** row to show one list, with **Review this list** (opens Review with that list chosen) and **Export list** (saves just its words as a backup file someone else can bring in with **Backup & sync → Import**). The Review page has a **List** choice that narrows any deck, like the JLPT choice. A word's lists are kept in its tags as `list:<name>`, so they sync and back up with the word; an older version of the app shows them as ordinary tags.

To manage a list, choose it in the Vault: **Rename** changes its name on every word (using the name of another list merges the two, after asking), and **Delete list** removes the list but keeps its words. **Select words** lets you tap several words, or **Select all** that match the filters, and add them to a list or take them out of the chosen one. On the Study page, **Put added words in a list** files each JLPT word you add.

**Grammar notes** (Study → Grammar) are 60 points, 22 at about N5 and 38 at about N4, from は and 〜て to 〜てしまう and 〜ようになる, each with how to build it, a short explanation and example sentences you can listen to. Open a point to link words from your journal that show it, or pick points under **Grammar** in the word form; **With my words** shows only points you have linked. Pick **N5** or **N4** to list, and be quizzed on, just that level; the app remembers it. Linked points appear on the word's card. The notes are written for this app and work offline; the N5/N4 labels are a rough guide. Links are kept in the word's tags as `grammar:<point>`, so they sync and back up with it.

**Quiz me** on the Grammar view asks you to fill the gap in an example sentence, four choices each, then shows the note behind it. Each point shows how many of its last five answers were right; points you haven't tried or got wrong lately come up more often, and **To reread** lists the ones under 80%. Answers count toward your review streak and today's reviews, and sync and back up with your other answers, but stay out of the accuracy figures for words.

**Word forms** (Study → Grammar → Forms) lists your saved verbs and adjectives; tap one for its forms, from polite and negative to passive and "let's", each with a **Listen** button. **Quiz me** names a form and you type it in kana or romaji, with just the basic forms (polite and casual: now, past, negative, plus て) or all of them. Forms you miss or haven't tried come up more often, and **Your forms** shows how your last 5 answers for each went. Answers count toward your streak and show under **Your progress**, but don't change your words' review schedule. A form you miss becomes a **word form card**: it comes back under **Word forms to review** on the Review page, where you type it again, and then less often each time you get it right (a day, 6 days, then further). Once you get it right 3 weeks or more after the last time, it counts as known; miss it in a quiz again and it starts over. Word form cards sync and go into full backups. Cards due today also show on Today, next to the words due, with a **Review forms** button that opens their review, on the **Word reviews** card of the Study overview, and in the daily reminder's count of due cards. Missed forms in mixed practice make cards too. Forms are built by rule from the word's type in the dictionary, so the word has to be in it and saved in its dictionary form (食べる, not 食べます); 勉強 and 勉強する both work.

**Listening** (Study → Listening) plays Japanese without showing it. *Type the word* reads one of your words for you to type in kana or romaji; *Understand a sentence* reads a grammar example for you to pick its meaning, at N5, N4 or both; *Build what you hear* reads one of the sentence building sentences, without its English, for you to tap its pieces into order. **Play slowly** helps you catch every sound, and anything you miss comes up more often. It uses the Japanese voice installed on your device; without one it can't be relied on. To hear a word and pick its meaning, use **Listen** on the Review page.

**Similar kanji** (Study → Words → Kanji) is for kanji that look alike, such as 待, 持, 特 and 侍. It shows a word with a kanji missing (＿つ, まつ, to wait) and you pick the right one from its look-alikes; then you see them side by side with their meanings and a word each. There are 212 kanji in 55 sets. Half the questions use your saved words, while there are any with such kanji left to ask; the rest use built-in ones, so it works before you have saved anything. Answers count in your kanji accuracy and leave the kanji's review dates alone.

**Numbers** (Study → Words → Numbers) covers numbers to 99,999, days of the month, months, hours, minutes and the everyday counters (つ, 人, 本, 匹, 枚 and more). Tap one for its readings, each with a **Listen** button; those that change sound (三本, さんぼん) or are words of their own (八日, ようか) are pink. **Quiz me** shows one and you type how it's read, in kana or romaji, from everything or just one counter. Other readings people use, such as じっぽん for 十本, count as right. What you miss or haven't tried comes up more often, and answers count toward your streak and show under **Your progress**. It all works offline.

**Pick the counter** (also on Study → Words → Numbers) shows something to count, such as 3 pencils, and four counts to choose from: 三本, 三枚, 三冊 or 三個. There are 125 things and 13 counters, including 頭 for cows, 羽 for birds, 着 for suits, 足 for shoes and 軒 for shops. Where people use more than one counter for a thing, only one is offered. After each answer you see what the counter is for and can hear the whole phrase.

**Verb pairs** (Study → Words → Verb pairs) sets 39 pairs such as 開く and 開ける side by side: one for what happens by itself, with が, and one for what someone does to something, with を. Tap a pair for an example of each, with a **Listen** button. **Quiz me** shows a sentence with a gap and asks which verb fits; the particle before it is the clue. **In context** gives no such clue: it describes a situation, such as a door swinging open by itself or you opening it for the cat, and you choose between ドアが開きました and ドアを開けました. There are two situations for each pair, and both quizzes count toward the same score. Mixed practice and the mistakes notebook ask both kinds of question.

**Particles** (Study → Grammar → Particles) lists 11 particles (は, が, を, に, で, へ, と, から, まで, も, の), each with what it does and five or six example sentences. **Quiz me** shows a sentence with a gap and four particles to choose from, then says why the right one fits. Where two particles both fit, as in 学校に行く and 学校へ行く, the note says so and the other one isn't among the choices.

**Giving and receiving** (Study → Grammar → Giving) sets out あげる, くれる and もらう, on their own and after a て-form (手伝ってくれる), each with its pattern, when it fits and six example sentences. **Quiz me** shows a sentence with a gap and the three verbs to choose from, then says who gives and who gets.

**Keigo** (Study → Grammar → Keigo) sets out 16 verbs that change in polite speech, such as 食べる: 召し上がる for what someone you look up to does (respectful), and いただく for what you or your own side does (humble). Tap one for four example sentences with a **Listen** button. **Quiz me** shows a sentence with a gap and four verbs to choose from; who the sentence is about decides, including your own family when you talk to someone else about them.

**Sentence building** (Study → Grammar → Sentences) shows the English of a sentence and its Japanese cut into word pieces, with furigana; tap them into the right order and press **Check**. Tap a placed piece to take it back. The 254 sentences come from the grammar notes, particles and verb pairs, and each answer says which one it practises, with a **Listen** button. Sentences you get wrong come back sooner, and it runs in rounds like the other quizzes. This is separate from **Build the sentence** on the Review page, which uses example sentences of your saved words.

**Mistakes notebook** (top of Study → Overview) lists what you got wrong the last time you were asked about it, in the last 30 days: grammar points, word forms, numbers, counters, verb pairs, particles, similar kanji, keigo, giving and receiving, and sentences to build, the latest first, with how often you missed each. **Practise these** runs a round with a fresh question about each (up to 20); get one right and it leaves the notebook. It appears once you have missed something.

**Mixed practice** on Today runs one round with questions from grammar, word forms, numbers, counters, verb pairs, particles, similar kanji, keigo, giving and receiving, and sentence building, so you don't have to pick a quiz. Kinds you miss more often come up more often, and within each kind the questions you miss come first, as in that quiz. Answers count toward each quiz's scores. Word forms join in once you have saved a verb or adjective.

The word form, grammar, listening, number, verb pair, particle, keigo and giving quizzes, and mixed practice, run in **rounds** of 10 or 20 questions, or with no end; choose at the top of the quiz. A round ends with your score, what you missed, and a button to practise just those.

**Group by kanji** in the Vault puts words that share a kanji together, such as 食べる, 食べ物 and 朝食 under 食, the kanji in most of your words first. A word with two shared kanji is under both; words that share none, and words without kanji, come last. Tap a group for its words' cards. Search, filters and **Select words** work as usual, and the Vault stays grouped on that device until you turn it off.

**Practise** on a kanji's group asks its words: type each reading, then pick each meaning, so 食 is たべる in one word and ちょうしょく in the next. The wrong meanings come from the same group first. A round has up to 8 words, those you miss most or haven't answered first, and ends with what you missed, to go over again. The answers count toward your study goal, streak and accuracy like any other, and don't change when a word is next due for review.

**Furigana** puts readings in small kana above the kanji in your words and their examples, grammar sentences and the daily proverb. The **Furigana** button on Today, the Vault, Review and Study → Grammar turns it off, which shows readings beside the text instead; with sync, the choice follows you to your other devices. It is made from the readings you saved: an example sentence without its own reading gets furigana only on the word it was saved for. Where the app can't tell which kana belong to which kanji, it shows the reading beside the text. **Type reading** questions never show it.

**Study today** (on Today, and on the Study tab's Overview) counts your answers for the day, in reviews and in every quiz, right or wrong. Pick a goal of 10 to 100 a day and it fills a bar, with confetti when you get there. There is no goal until you set one. The goal follows you to your other devices when you sign in to sync, and answers from them count too.

**Daily reminder** (at the bottom of Today): turn it on and pick a time, and the app sends a notification if today's word goal or study goal isn't met, or cards are due ("Open Sabi no Nihongo to log today's word and review 5 due cards."). The browser asks for permission the first time; **Send a test** shows one right away. It works while the app is open in a tab or installed as an app (browsers can't wake a closed web page); if the app was closed at that time, the reminder shows when you next open it that day. At most one a day, and the setting is kept per device.

The **Study** tab has four groups: **Overview**, **Words** (JLPT, Kanji, Verb pairs, Numbers), **Grammar** (Notes, Forms, Particles, Giving, Keigo, Sentences) and **Listening**. The first time it opens on the Overview, which shows what needs work: words and kanji due today, grammar to reread, the verbs and adjectives you can practise, what to hear again, and how much of each JLPT level is in your journal. Tap a card to go there; next time the tab opens where you left it. **Kanji** (Study → Words → Kanji) shows every kanji in your saved words (with how many words use each): tap one for its meanings, on and kun readings, strokes, school grade and frequency, and your words that use it. **Quiz me** asks the meaning or the reading of your kanji in turn, four choices each. Each kanji has its own spaced-repetition schedule, like your words: the quiz asks the kanji that are due first, a right answer pushes that kanji further out and a wrong one brings it back in 10 minutes. Above the grid you see how many are due today and how many are learned. When none are due you can still **Practise anyway**, which doesn't change the schedule. When you're signed in to sync, the kanji schedule syncs too, so a kanji you answer on your phone shows up as reviewed on your laptop; it's also part of JSON backups. The kanji details come from the kanji list that downloads with the dictionary.

**JLPT words** lists every word of a level (N5 to N1) with its meaning, shows how many you already have (*3 of 667*), and filters to **To learn** or **In journal**. **Add** puts a word in your journal, dated today, with its reading, romaji and meaning, and it goes into review like any other. A few words (about 1–6%, more at N1) aren't in the offline dictionary; they're listed with a note and can be added from Today with your own meaning. The JLPT itself publishes no official word lists, so these levels come from Jonathan Waller's widely used lists and are a guide, not a guarantee.

To update them, download `jmdict-eng-common-*.json.zip` and `kanjidic2-en-*.json.zip` from [jmdict-simplified releases](https://github.com/scriptin/jmdict-simplified/releases), unzip them, and run from the repo root:

```bash
cargo run --release -p sabi-dict-build -- path/to/jmdict-eng-common-<version>.json path/to/kanjidic2-en-<version>.json
```

Either file can be given alone. It writes new `public/dict/jmdict-eng-common-<date>.tsv` and `public/dict/kanjidic2-en-<date>.tsv`, removes the old ones and updates the `sabi-dict` and `sabi-kanji` tags in `index.html`. Commit them all.

To update the example sentences (after the word list, since they're matched to it), download `jpn_indices.tar.bz2`, `per_language/jpn/jpn_sentences.tsv.bz2` and `per_language/eng/eng_sentences.tsv.bz2` from [Tatoeba's exports](https://downloads.tatoeba.org/exports/), unpack them, and run:

```bash
cargo run --release -p sabi-dict-build -- examples path/to/jpn_indices.csv path/to/jpn_sentences.tsv path/to/eng_sentences.tsv
```

It writes `public/dict/examples-tatoeba-<date>.tsv` (named after the export date) and updates the `sabi-examples` tag.

To update the JLPT levels (also after the word list), download `n5.csv` … `n1.csv` from [open-anki-jlpt-decks](https://github.com/jamsinclair/open-anki-jlpt-decks/tree/main/src) and run:

```bash
cargo run --release -p sabi-dict-build -- jlpt path/to/n5.csv path/to/n4.csv path/to/n3.csv path/to/n2.csv path/to/n1.csv
```

The level is taken from each file's name. It writes `public/dict/jlpt-waller-<date>-<hash>.tsv` (the hash changes whenever the contents do, since the app caches lists by name) and updates the `sabi-jlpt` tag. Rows for prefixes and suffixes (`～的`) are skipped; a row not found as it is in the word list is tried without a trailing する (`案内` / `あんないする`) and without a polite お or ご.

JMdict and KANJIDIC are the property of the [Electronic Dictionary Research and Development Group](https://www.edrdg.org/), used in conformance with the Group's [licence](https://www.edrdg.org/edrdg/licence.html) (CC BY-SA 4.0). The word and kanji lists in `public/dict` are under the same licence. The example sentences are from the [Tatoeba](https://tatoeba.org) corpus, under [CC BY 2.0 FR](https://creativecommons.org/licenses/by/2.0/fr/); each links to its page on Tatoeba. The JLPT levels are from [Jonathan Waller's JLPT lists](http://www.tanos.co.uk/jlpt/) (CC BY), as packaged by [open-anki-jlpt-decks](https://github.com/jamsinclair/open-anki-jlpt-decks) (MIT). The app credits all of them in the footer and under the lookup box.

## Review

The **Review** page goes through your words as flashcards, or as quizzes the app grades for you (**Ask by**: *Type reading*, kana or romaji; *Pick meaning*, out of four; *Listen*, hear the word and pick its meaning; *Fill blank*, pick which of your words goes in a real sentence; *Build*, tap a sentence's pieces into order from its English).

**Audio** (under **Ask by**) picks the Japanese voice and speed used everywhere words are read aloud, and can turn on auto-play: each card is read when it appears, and the word or sentence again once you answer. Before answering, *Type reading* and *Fill blank* stay silent, since the sound would give the answer away. Voices come from your device (Windows, macOS, Android and iOS include Japanese ones; some Linux browsers have none), so the list differs between devices and the choice is kept per device; *Listen* needs one.

The two sentence modes use the Tatoeba example sentences (they download the first time you pick one, about 1.5 MB, then work offline). A word with no suitable sentence (none contains the word, or none is short enough to build) is shown as a flashcard instead, with a note. *Fill blank* hides the word as it appears in the sentence, which may be another form (水が＿＿みたい for 飲む), and needs at least two saved words to offer choices. Next to **Ask by**, **Pick / Type** chooses how to answer it: pick from four, or type the word (as saved like 飲む, as hidden in the sentence, or its reading in kana or romaji like のむ or nomu); the choice is kept per device. When you type an answer (*Type reading*, or *Fill blank* set to Type), **Hint** shows the first kana of the reading, and a second press shows how long it is (た…, then た○○). A right answer after a hint shows as "Right, with a hint" and still counts as right; in **Due** it moves the word on a shorter step than a plain right answer. *Build* splits long kana stretches too (after 、, を, and a particle that follows a word, like ポケットベルは｜あなたのものですか), so more sentences can be built. Use **All**, **Favorites**, or **Due** for spaced repetition. **Your progress** under the card shows how often you answered right over 7 and 30 days, your review streak, the last two weeks, how many words are learned, and the words you miss most. Above it, **This week** compares the last 7 days with the 7 before: answers, how many were right, days studied and new words, how you did in each quiz, and the three things you missed most this week. If you sync, those answers are synced too, so every device shows the same progress.

**Stats** (the **All stats** link above Your progress, or **Stats** on the Calendar page) shows the long run: total words, days logged and answers with your overall share right; words logged per month over the last year; how well you do in each quiz mode and at each JLPT level; how far along your kanji are; and the words you find hardest (answered at least 3 times, lowest share right first). Kanji quiz answers (Study → Words → Kanji) are kept apart from word answers: **Your progress** shows a *Kanji quiz* line with your share right over 30 days and the kanji you miss most, the Stats page shows your kanji accuracy and hardest kanji, and the review streak counts a day with only kanji answers. They sync and are backed up with your other answers.

**Backup & sync → JSON backup** saves everything needed to pick up where you left off: your words, the spaced-repetition schedule, your review answers, custom tags, the cards-reviewed calendar and the kanji schedule. Importing a backup only adds: new words are added, a word with the same id is replaced, and for the schedule and answers whatever is newer on the device is kept, so importing the same file twice changes nothing. Older word-only backups, and backups from the React app (Kotoba Daily), still import. The React app can't read the new format; CSV and Anki exports are unchanged.

## Sync server (optional)

The app works fully offline. `crates/server` is an optional Axum + Postgres server that lets several devices share one journal: open **Backup & sync** (the ⤓ button), enter the server address, and sign in or create an account.

Signed in, your words, reviews, answers and kanji schedule sync, and so do settings that belong to you rather than the device: furigana, the round length, the study goal, the daily word goal, the speech speed, auto-play, typed fill-blank answers and the grammar level. Whichever device changed them last wins. The theme, the voice, reminders and the Study tab you were on stay with each device.

Run it locally:

```bash
cp crates/server/.env.example .env   # then edit it
export $(grep -v '^#' .env | xargs)
cargo run -p sabi-server
```

| Variable | Meaning |
|---|---|
| `DATABASE_URL` | Postgres connection string. Tables are created on start. |
| `JWT_SECRET` | At least 32 random characters, e.g. `openssl rand -hex 32`. |
| `PORT` | Defaults to `5000`. |
| `ALLOWED_ORIGINS` | Sites allowed to call the server, comma-separated. Defaults to the GitHub Pages site and `http://localhost:8080`. |

Docker: `docker build -f crates/server/Dockerfile -t sabi-server .` (from the repo root). The image listens on `PORT` (8080 by default) and works on Fly.io, Render or Cloud Run with a hosted Postgres such as Neon or Supabase.

### Free hosting: Vercel + Neon

No credit card needed. The server runs on Vercel's Container Runtime (Hobby plan) from [`Dockerfile.vercel`](Dockerfile.vercel); the database is a free Neon Postgres.

1. **Neon** (database): create a project (region: Singapore), click **Connect**, turn **connection pooling off**, and copy the connection string (`postgresql://…neon.tech/neondb?sslmode=require`).
2. **Vercel** (server): **Add New → Project**, import this repo, keep the root directory, and add these environment variables before deploying:
   `DATABASE_URL` (the Neon string), `JWT_SECRET` (`openssl rand -hex 32`), `ALLOWED_ORIGINS=https://achmadsyariefha.github.io`, `PORT=8080`.
3. Open `https://<project>.vercel.app/api/health`; it should say `{"status":"ok"}`.
4. The Pages build fills in the sign-in form with `https://sabi-no-nihongo-sync.vercel.app`. To use another server, add a repository variable `SABI_API_URL` (**Settings → Secrets and variables → Actions → Variables**).

[`vercel.json`](vercel.json) runs the server in Singapore (`sin1`), next to the Neon database; if you pick another Neon region, change it to match. Vercel scales the server to zero after 5 idle minutes; the next request starts it again in a few seconds. [`vercel.json`](vercel.json) builds the server only on `main`, and only when the server, the core crate or the build files changed since the last successful deploy; CI tests the server on pull requests. This matters because the Hobby plan stores at most [50 images](https://vercel.com/docs/container-registry/limits-and-pricing) and every build adds one. If a build fails with "maximum allowed number of images", delete old images under the project's **Images**, but keep the one in use.

The API matches the old Express backend under `/api` (`/auth`, `/entries`, `/stats`, `/review`, `/srs`), plus `POST /api/sync`, which the web app uses.

Signed in, **Backup & sync → Account settings** lets you change your password (other devices are signed out), sign out on every device, or delete the account and everything stored for it on the server. Words in the browser are never touched. See [docs/DESIGN.md §14](docs/DESIGN.md#14-account-controls-phase-7).

## Layout

- `crates/core` — pure-Rust logic (dates, streaks, review, quizzes and stats, SM-2, import/export, sync rules); shared by the web app and the server
- `crates/web` — Leptos UI, browser services (storage, clock, theme, sync)
- `crates/server` — optional sync server (Axum, SQLx, Postgres)
- `crates/dict-build` — turns a JMdict file into the app's offline word list (`public/dict`)
