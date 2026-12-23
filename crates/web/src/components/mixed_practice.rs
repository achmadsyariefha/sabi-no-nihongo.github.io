//! Mixed practice on Today (Phase 41): one round with questions from
//! grammar, word forms, numbers, verb pairs, particles, sentence building,
//! counters, similar kanji, keigo and giving, weaker ones first, so there's no quiz to pick (see `sabi_core::mixed`).

use leptos::prelude::*;
use leptos::task::spawn_local;
use sabi_core::conjugate::{self, Form, YourWord};
use sabi_core::mixed::{self, Choice, Kind};
use sabi_core::numbers::{self, Item};
use sabi_core::{building, counting, giving, grammar, grammar_quiz, keigo, pair_scenes, particles, similar_kanji, verb_pairs};

use crate::components::furigana::{RubySentence, sentence_reading_beside};
use crate::components::icon::{Icon, IconName};
use crate::components::pair_scenes::{SceneView, missed as pair_scenes_missed};
use crate::components::rounds::{Missed, RoundResults, RoundStatus, Rounds, focus_soon};
use crate::components::sentences_study::BuildView;
use crate::services::random::random_below;
use crate::services::{dictionary, speech};
use crate::state::use_app_state;

const OPTION: &str = "w-full px-3 py-3 rounded-xl border text-center font-jp text-base font-medium transition-colors";
const INPUT: &str = "w-full rounded-xl px-4 py-3 border border-zinc-200 dark:border-dim-700 bg-white dark:bg-dim-900 text-center font-jp text-base focus:outline-none focus:ring-2 focus:ring-sakura-300 dark:focus:ring-sakura-800";
const NEXT: &str = "px-5 py-2.5 rounded-xl bg-zinc-900 dark:bg-white text-white dark:text-dim-900 text-xs font-bold";
const PLAIN: &str = "px-3 py-2.5 rounded-xl border border-zinc-200 dark:border-dim-700 text-xs font-semibold text-zinc-600 dark:text-dim-300 hover:bg-zinc-50 dark:hover:bg-dim-800 disabled:opacity-40";

/// A question of the round, enough to ask it again.
#[derive(Clone, PartialEq)]
pub(crate) enum Ask {
    /// A point's id and which of its examples.
    Grammar(&'static str, usize),
    Form(YourWord, Form),
    Number(Item),
    /// A pair's id, and whether it was the transitive verb's example.
    Pair(&'static str, bool),
    /// The same, for a situation to put into words (Phase 57).
    Scene(&'static str, bool),
    /// A sentence's id.
    Particle(&'static str),
    /// A sentence to build, by its id (Phase 47).
    Sentence(&'static str),
    /// The whole question: its count and your word are part of it (Phase 53).
    Counter(counting::Question),
    Similar(similar_kanji::Question),
    Keigo(keigo::Question),
    Giving(giving::Question),
}

impl Ask {
    /// About a verb pair, by its id: a gap to fill or a situation, in turn
    /// by chance. They share the pair's score.
    pub(crate) fn pair(id: &'static str, transitive: bool) -> Ask {
        if random_below(2) == 0 { Ask::Pair(id, transitive) } else { Ask::Scene(id, transitive) }
    }

    /// What the question asks for, shown above it.
    fn label(&self) -> &'static str {
        match self {
            Ask::Scene(..) => "Verb pair: what do you say?",
            _ => self.kind().label(),
        }
    }

    /// The situation of a verb pair, its phrases in a new order.
    fn scene(&self) -> Option<pair_scenes::Question> {
        match *self {
            Ask::Scene(id, transitive) => pair_scenes::ask(verb_pairs::pair_by_id(id)?, transitive, random_below),
            _ => None,
        }
    }

    fn kind(&self) -> Kind {
        match self {
            Ask::Grammar(..) => Kind::Grammar,
            Ask::Form(..) => Kind::Forms,
            Ask::Number(_) => Kind::Numbers,
            Ask::Pair(..) | Ask::Scene(..) => Kind::Pairs,
            Ask::Particle(_) => Kind::Particles,
            Ask::Sentence(_) => Kind::Sentences,
            Ask::Counter(_) => Kind::Counters,
            Ask::Similar(_) => Kind::SimilarKanji,
            Ask::Keigo(_) => Kind::Keigo,
            Ask::Giving(_) => Kind::Giving,
        }
    }

    /// The choices for a fill-the-gap question, in a new order.
    fn choice(&self) -> Option<Choice> {
        match *self {
            Ask::Counter(ref q) => Some(Choice::counter(q.clone())),
            Ask::Similar(ref q) => Some(Choice::similar(q.clone())),
            Ask::Keigo(ref q) => Some(Choice::keigo(q.clone())),
            Ask::Giving(ref q) => Some(Choice::giving(q.clone())),
            Ask::Grammar(id, example) => grammar_quiz::again(grammar::point(id)?, example, random_below).and_then(Choice::grammar),
            Ask::Pair(id, transitive) => verb_pairs::ask(verb_pairs::pair_by_id(id)?, transitive, random_below).map(Choice::pair),
            Ask::Particle(id) => particles::ask(particles::sentence_by_id(id)?, random_below).map(Choice::particle),
            Ask::Form(..) | Ask::Number(_) | Ask::Sentence(_) | Ask::Scene(..) => None,
        }
    }

    /// The pieces of a sentence to build, in a new order.
    fn build(&self) -> Option<building::Question> {
        match *self {
            Ask::Sentence(id) => building::line_by_id(id).map(|l| building::ask(l, random_below)),
            _ => None,
        }
    }
}

/// What to type, and the answer.
#[derive(Clone)]
struct Typed {
    shown: String,
    reading: Option<String>,
    meaning: Option<String>,
    /// What to give, such as "Polite past".
    task: &'static str,
    answer: String,
    answer_reading: Option<String>,
    also: Option<String>,
    spoken: String,
}

fn typed_of(ask: &Ask) -> Option<Typed> {
    match ask {
        Ask::Form(w, form) => {
            let (written, kana) = (w.word.written(), w.word.kana());
            let f = w.word.form(*form)?;
            Some(Typed {
                reading: (kana != written).then_some(kana),
                shown: written,
                meaning: Some(w.meaning.clone()),
                task: form.label(),
                answer_reading: (f.kana != f.written).then(|| f.kana.clone()),
                spoken: f.written.clone(),
                answer: f.written,
                also: None,
            })
        }
        Ask::Number(item) => {
            let readings = item.readings();
            Some(Typed {
                shown: item.written(),
                reading: None,
                meaning: (!item.is_plain()).then(|| item.meaning()),
                task: "Read it",
                answer: readings.first()?.clone(),
                answer_reading: None,
                also: (readings.len() > 1).then(|| format!("also {}", readings[1..].join("、"))),
                spoken: item.spoken(),
            })
        }
        _ => None,
    }
}

/// Whether `typed` is right; `None` if it isn't kana or romaji.
fn check(ask: &Ask, typed: &str) -> Option<bool> {
    match ask {
        Ask::Form(w, form) => w.word.check(*form, typed),
        Ask::Number(item) => item.check(typed),
        _ => None,
    }
}

#[component]
pub fn MixedPractice() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <section class="rounded-2xl border border-zinc-200/80 dark:border-dim-800 bg-white dark:bg-dim-900 p-4 sm:p-5 space-y-4" aria-label="Mixed practice">
            <div class="flex items-center justify-between gap-3">
                <div class="min-w-0">
                    <h2 class="text-sm font-bold text-zinc-900 dark:text-white">"Mixed practice"</h2>
                    <p class="text-xs text-zinc-600 dark:text-dim-300">
                        "Grammar, word forms, numbers, counters, verb pairs, particles, similar kanji, keigo, giving and receiving, and sentence building in one round, the ones you miss more often."
                    </p>
                </div>
                <button
                    type="button"
                    class=move || {
                        format!(
                            "shrink-0 px-4 py-2 rounded-full text-xs font-bold {}",
                            if open.get() {
                                "bg-zinc-200 dark:bg-dim-800 text-zinc-700 dark:text-dim-200"
                            } else {
                                "bg-sakura-500 hover:bg-sakura-600 text-white"
                            },
                        )
                    }
                    on:click=move |_| open.update(|o| *o = !*o)
                >
                    {move || if open.get() { "Stop" } else { "Start" }}
                </button>
            </div>
            <Show when=move || open.get()>
                <MixedQuiz plan=None />
            </Show>
        </section>
    }
}

/// A mixed round: of questions picked as it goes, or, with `plan`, of the
/// questions it gives (the mistakes notebook), asked again for a new round.
#[component]
pub(crate) fn MixedQuiz(plan: Option<Callback<(), Vec<Ask>>>) -> impl IntoView {
    let state = use_app_state();
    let grammar_scores = Memo::new(move |_| state.history.with(|h| grammar_quiz::scores(h)));
    let form_scores = Memo::new(move |_| state.history.with(|h| conjugate::scores(h)));
    let number_scores = Memo::new(move |_| state.history.with(|h| numbers::scores(h)));
    let pair_scores = Memo::new(move |_| state.history.with(|h| verb_pairs::scores(h)));
    let particle_scores = Memo::new(move |_| state.history.with(|h| particles::scores(h)));
    let build_scores = Memo::new(move |_| state.history.with(|h| building::scores(h)));
    let counter_scores = Memo::new(move |_| state.history.with(|h| counting::scores(h)));
    let similar_scores = Memo::new(move |_| state.history.with(|h| similar_kanji::scores(h)));
    let keigo_scores = Memo::new(move |_| state.history.with(|h| keigo::scores(h)));
    let giving_scores = Memo::new(move |_| state.history.with(|h| giving::scores(h)));

    // Your verbs and adjectives, once the dictionary is in; until then
    // there are no word form questions.
    let dict_ready = RwSignal::new(dictionary::loaded().is_some());
    if !dict_ready.get_untracked() {
        spawn_local(async move {
            if dictionary::load().await.is_ok() {
                dict_ready.set(true);
            }
        });
    }
    let words = Memo::new(move |_| {
        if !dict_ready.get() {
            return Vec::new();
        }
        let Some(dict) = dictionary::loaded() else { return Vec::new() };
        state.entries.with(|e| conjugate::your_words(e, &dict))
    });

    let rounds = Rounds::<Ask>::new();
    let asked = RwSignal::new(None::<Ask>);
    let choice = RwSignal::new(None::<Choice>);
    let picked = RwSignal::new(None::<usize>);
    let typed = RwSignal::new(String::new());
    let result = RwSignal::new(None::<bool>);
    let unreadable = RwSignal::new(false);
    // Particle sentences asked lately, so they don't come back too soon.
    let recent = StoredValue::new(Vec::<&'static str>::new());
    // The same for sentences to build.
    let recent_built = StoredValue::new(Vec::<&'static str>::new());
    // Things counted, and similar kanji.
    let recent_things = StoredValue::new(Vec::<&'static str>::new());
    let recent_kanji = StoredValue::new(Vec::<char>::new());
    let recent_keigo = StoredValue::new(Vec::<&'static str>::new());
    let recent_giving = StoredValue::new(Vec::<&'static str>::new());
    let built = RwSignal::new(None::<building::Question>);
    let scene = RwSignal::new(None::<pair_scenes::Question>);
    let last_place = StoredValue::new(None::<usize>);

    let pick_new = move || -> Option<Ask> {
        let last = asked.with_untracked(|a| a.as_ref().map(Ask::kind));
        let has_words = words.with_untracked(|w| !w.is_empty());
        let weak = |k: Kind| match k {
            Kind::Grammar => grammar_scores.with_untracked(|s| grammar_quiz::tally(s).weak > 0),
            Kind::Forms => form_scores.with_untracked(|s| s.values().any(|v| v.is_weak())),
            Kind::Numbers => number_scores.with_untracked(|s| s.sets.values().any(|v| v.is_weak())),
            Kind::Pairs => pair_scores.with_untracked(|s| verb_pairs::tally(s).0 > 0),
            Kind::Particles => particle_scores.with_untracked(|s| particles::tally(s).0 > 0),
            Kind::Sentences => build_scores.with_untracked(|s| building::tally(s).0 > 0),
            Kind::Counters => counter_scores.with_untracked(|s| s.values().any(|v| v.is_weak())),
            Kind::SimilarKanji => similar_scores.with_untracked(|s| s.values().any(|v| v.is_weak())),
            Kind::Keigo => keigo_scores.with_untracked(|s| keigo::tally(s).0 > 0),
            Kind::Giving => giving_scores.with_untracked(|s| giving::tally(s).0 > 0),
        };
        let kinds: Vec<(Kind, bool)> = Kind::ALL.iter().filter(|&&k| k != Kind::Forms || has_words).map(|&k| (k, weak(k))).collect();
        match mixed::next_kind(&kinds, last, random_below)? {
            Kind::Grammar => grammar_scores
                .with_untracked(|s| grammar_quiz::question(s, None, state.grammar_level(), random_below))
                .map(|q| Ask::Grammar(q.point.id, q.example)),
            Kind::Forms => words.with_untracked(|ws| {
                let (place, form) =
                    form_scores.with_untracked(|s| conjugate::question(ws, s, true, last_place.get_value(), random_below))?;
                last_place.set_value(Some(place));
                Some(Ask::Form(ws[place].clone(), form))
            }),
            Kind::Numbers => number_scores.with_untracked(|s| numbers::question(None, s, None, random_below)).map(Ask::Number),
            Kind::Pairs => pair_scores.with_untracked(|s| verb_pairs::question(s, None, random_below)).map(|q| Ask::pair(q.pair.id, q.transitive)),
            Kind::Particles => {
                let q = recent.with_value(|r| particle_scores.with_untracked(|s| particles::question(s, r, random_below)))?;
                recent.update_value(|r| {
                    r.push(q.sentence.id);
                    if r.len() > 20 {
                        r.remove(0);
                    }
                });
                Some(Ask::Particle(q.sentence.id))
            }
            Kind::Sentences => {
                let q = recent_built.with_value(|r| build_scores.with_untracked(|s| building::question(s, r, random_below)))?;
                let id = q.line.id.as_str();
                recent_built.update_value(|r| {
                    r.push(id);
                    if r.len() > 30 {
                        r.remove(0);
                    }
                });
                Some(Ask::Sentence(id))
            }
            Kind::Counters => {
                let q = recent_things.with_value(|r| counter_scores.with_untracked(|s| counting::question(s, r, random_below)))?;
                recent_things.update_value(|r| {
                    r.push(q.thing.written);
                    if r.len() > 30 {
                        r.remove(0);
                    }
                });
                Some(Ask::Counter(q))
            }
            Kind::SimilarKanji => {
                let q = recent_kanji.with_value(|r| {
                    state.entries.with_untracked(|e| similar_scores.with_untracked(|s| similar_kanji::question(e, s, r, random_below)))
                })?;
                recent_kanji.update_value(|r| {
                    r.push(q.kanji);
                    if r.len() > 40 {
                        r.remove(0);
                    }
                });
                Some(Ask::Similar(q))
            }
            Kind::Keigo => {
                let q = recent_keigo.with_value(|r| keigo_scores.with_untracked(|s| keigo::question(s, r, random_below)))?;
                recent_keigo.update_value(|r| {
                    r.push(q.line.key());
                    if r.len() > 20 {
                        r.remove(0);
                    }
                });
                Some(Ask::Keigo(q))
            }
            Kind::Giving => {
                let q = recent_giving.with_value(|r| giving_scores.with_untracked(|s| giving::question(s, r, random_below)))?;
                recent_giving.update_value(|r| {
                    r.push(q.line.key());
                    if r.len() > 20 {
                        r.remove(0);
                    }
                });
                Some(Ask::Giving(q))
            }
        }
    };
    let next = move || {
        let ask = rounds.planned().or_else(pick_new);
        choice.set(ask.as_ref().and_then(Ask::choice));
        built.set(ask.as_ref().and_then(Ask::build));
        scene.set(ask.as_ref().and_then(Ask::scene));
        picked.set(None);
        typed.set(String::new());
        result.set(None);
        unreadable.set(false);
        asked.set(ask);
    };
    if let Some(plan) = plan {
        rounds.play(plan.run(()));
    }
    next();
    let start = move |missed: bool| {
        match plan {
            Some(plan) if !missed => rounds.play(plan.run(())),
            _ => rounds.restart(missed),
        }
        next();
    };
    let go_on = move || {
        if !rounds.finish() {
            next();
        }
    };

    let record = move |ask: &Ask, right: bool| {
        rounds.answer(ask.clone(), right);
        match ask {
            Ask::Form(w, form) => state.record_word_form_answer(&w.id, *form, right),
            Ask::Number(item) => state.record_number_answer(*item, right),
            Ask::Scene(id, _) => {
                if let Some(pair) = verb_pairs::pair_by_id(id) {
                    state.record_pair_answer(pair, right);
                }
            }
            Ask::Sentence(id) => {
                if let Some(line) = building::line_by_id(id) {
                    state.record_build_answer(line, right);
                }
            }
            _ => {
                if let Some(c) = choice.get_untracked() {
                    state.record_quiz_event(c.event_id, right);
                }
            }
        }
    };
    let pick = Callback::new(move |i: usize| {
        if picked.get_untracked().is_some() {
            return;
        }
        let answer = choice.with_untracked(|c| c.as_ref().map(|c| c.answer)).or_else(|| scene.with_untracked(|s| s.as_ref().map(|s| s.answer)));
        let (Some(ask), Some(answer)) = (asked.get_untracked(), answer) else { return };
        picked.set(Some(i));
        record(&ask, i == answer);
    });
    let finish_typed = Callback::new(move |right: bool| {
        let Some(ask) = asked.get_untracked() else { return };
        result.set(Some(right));
        unreadable.set(false);
        record(&ask, right);
    });
    let submit = Callback::new(move |()| {
        if result.get_untracked().is_some() {
            go_on();
            return;
        }
        let Some(ask) = asked.get_untracked() else { return };
        match check(&ask, &typed.get_untracked()) {
            Some(right) => finish_typed.run(right),
            None => unreadable.set(typed.with_untracked(|t| !t.trim().is_empty())),
        }
    });
    let next_cb = Callback::new(move |()| go_on());
    let on_built = Callback::new(move |right: bool| {
        if let Some(ask) = asked.get_untracked() {
            record(&ask, right);
        }
    });
    let next_label = Signal::derive(move || rounds.next_label());

    view! {
        <div class="space-y-4">
            <RoundStatus rounds />
            {move || {
                if !rounds.is_playing() {
                    return view! { <RoundResults rounds missed on_start=start /> }.into_any();
                }
                let Some(ask) = asked.get() else {
                    return view! { <p class="text-sm text-zinc-500 dark:text-dim-400">"Nothing to ask yet."</p> }.into_any();
                };
                let label = ask.label();
                let body = match (choice.get(), typed_of(&ask)) {
                    _ if built.with(Option::is_some) => {
                        let question = built.get().expect("checked");
                        view! { <BuildView question on_check=on_built next=next_cb next_label /> }.into_any()
                    }
                    _ if scene.with(Option::is_some) => {
                        let question = scene.get().expect("checked");
                        view! { <SceneView question picked pick next=next_cb next_label /> }.into_any()
                    }
                    (Some(c), _) => view! { <ChoiceView choice=c picked pick next=next_cb next_label /> }.into_any(),
                    (None, Some(t)) => {
                        view! { <TypedView typed_q=t typed result unreadable submit give_up=finish_typed rounds /> }.into_any()
                    }
                    (None, None) => view! { <p class="text-sm text-zinc-500 dark:text-dim-400">"This question is gone; go on to the next."</p> }.into_any(),
                };
                view! {
                    <p class="text-center">
                        <span class="inline-block px-2.5 py-0.5 rounded-full bg-indigoPaper-50 dark:bg-dim-800 text-[11px] font-semibold uppercase tracking-wider text-zinc-500 dark:text-dim-400">
                            {label}
                        </span>
                    </p>
                    {body}
                }
                    .into_any()
            }}
        </div>
    }
}

/// A gap and what might fill it. Also the keigo (Phase 55)
/// and giving (Phase 56) quizzes.
#[component]
pub(crate) fn ChoiceView(
    choice: Choice,
    picked: RwSignal<Option<usize>>,
    pick: Callback<usize>,
    next: Callback<()>,
    next_label: Signal<&'static str>,
) -> impl IntoView {
    let Choice { kind, before, after, hint, english, options, answer, text, reading, said, notes, .. } = choice;
    // One kanji is missing, and look-alikes have to be big enough to tell apart.
    let one_kanji = kind == Kind::SimilarKanji;
    let right = options[answer].0.clone();
    let gap = move || if picked.get().is_some() { right.clone() } else if one_kanji { "＿".to_owned() } else { "＿＿".to_owned() };
    // Side by side while they, and any kana under them, fit on a phone.
    let short = options.iter().all(|(o, kana)| o.chars().count() <= 2 && kana.chars().count() <= 4);
    let grid = match options.len() {
        4 if short => "grid-cols-4",
        3 if short => "grid-cols-3",
        3 => "grid-cols-1",
        _ => "grid-cols-2",
    };
    let beside = {
        let (text, reading) = (text.clone(), reading.clone());
        move || sentence_reading_beside(&text, &reading).map(|r| view! { <p class="font-jp text-xs text-zinc-500 dark:text-dim-400" lang="ja">{r}</p> })
    };
    let no_speech = !speech::is_supported();
    view! {
        <div class="text-center space-y-1">
            <p class="font-jp text-2xl text-zinc-900 dark:text-white" lang="ja">
                {before}
                <span class="px-1 font-bold text-sakura-600 dark:text-sakura-400">{gap}</span>
                {after}
            </p>
            {(!hint.is_empty()).then(|| view! { <p class="font-jp text-base text-sakura-600 dark:text-sakura-400" lang="ja">{hint}</p> })}
            <p class="text-sm italic text-zinc-600 dark:text-dim-300">{english}</p>
        </div>
        <ol class=format!("max-w-md mx-auto grid {grid} gap-2") aria-label="What fits the gap?">
            {options
                .into_iter()
                .enumerate()
                .map(|(i, (written, kana))| {
                    let class = move || {
                        let look = match picked.get() {
                            None => "border-zinc-200 dark:border-dim-700 text-zinc-800 dark:text-dim-100 hover:bg-zinc-50 dark:hover:bg-dim-800",
                            Some(_) if i == answer => "border-matcha-400 bg-matcha-50 dark:bg-matcha-900/40 text-matcha-800 dark:text-matcha-200",
                            Some(p) if p == i => "border-rose-300 bg-rose-50 dark:bg-rose-950/40 text-rose-800 dark:text-rose-200",
                            _ => "border-zinc-200 dark:border-dim-800 text-zinc-400 dark:text-dim-500",
                        };
                        format!("{OPTION} {look}")
                    };
                    view! {
                        <li>
                            <button type="button" lang="ja" class=class disabled=move || picked.get().is_some() on:click=move |_| pick.run(i)>
                                <span class=if one_kanji { "block text-3xl" } else { "block" }>{written}</span>
                                {(!kana.is_empty()).then(|| view! { <span class="block text-[11px] font-normal opacity-70">{kana}</span> })}
                            </button>
                        </li>
                    }
                })
                .collect_view()}
        </ol>
        <div aria-live="polite">
            <Show when=move || picked.get().is_some()>
                <div class="space-y-3">
                    <div class="rounded-xl bg-paper dark:bg-dim-800/60 px-4 py-3 space-y-2">
                        <p class="text-sm font-semibold text-zinc-900 dark:text-white">
                            {move || if picked.get() == Some(answer) { "Right." } else { "Not quite." }}
                        </p>
                        <p class="font-jp text-base text-zinc-900 dark:text-white" lang="ja">
                            <RubySentence text=text.clone() reading=reading.clone() />
                        </p>
                        {beside.clone()}
                        {notes.iter().map(|n| view! { <p class="text-sm text-zinc-700 dark:text-dim-200">{n.clone()}</p> }).collect_view()}
                    </div>
                    <div class="flex justify-center gap-2">
                        <button type="button" class=NEXT on:click=move |_| next.run(())>
                            {next_label}
                        </button>
                        <button
                            type="button"
                            class=PLAIN
                            aria-label="Listen to the sentence"
                            disabled=no_speech
                            on:click={
                                let said = said.clone();
                                move |_| speech::speak(&said, || ())
                            }
                        >
                            <Icon name=IconName::Volume />
                        </button>
                    </div>
                </div>
            </Show>
        </div>
    }
}

#[component]
fn TypedView(
    typed_q: Typed,
    typed: RwSignal<String>,
    result: RwSignal<Option<bool>>,
    unreadable: RwSignal<bool>,
    submit: Callback<()>,
    give_up: Callback<bool>,
    rounds: Rounds<Ask>,
) -> impl IntoView {
    let input = NodeRef::<leptos::html::Input>::new();
    focus_soon(input);
    let answered = move || result.with(Option::is_some);
    let Typed { shown, reading, meaning, task, answer, answer_reading, also, spoken } = typed_q;
    let no_speech = !speech::is_supported();
    let verdict = move || {
        if unreadable.get() {
            return Some(view! { <p class="text-zinc-500 dark:text-dim-400">"Type it in kana or romaji."</p> }.into_any());
        }
        let right = result.get()?;
        let (look, verdict) =
            if right { ("text-matcha-800 dark:text-matcha-200", "Right: ") } else { ("text-rose-700 dark:text-rose-300", "It's ") };
        let spoken = spoken.clone();
        Some(
            view! {
                <p class=look>
                    {verdict}
                    <span class="font-jp font-bold text-lg" lang="ja">{answer.clone()}</span>
                    {answer_reading.clone().map(|r| view! { <span class="font-jp ml-2 text-xs" lang="ja">{r}</span> })}
                    <button
                        type="button"
                        class="ml-1 p-1.5 align-middle rounded-full hover:bg-zinc-100 dark:hover:bg-dim-800 disabled:opacity-40"
                        aria-label="Listen"
                        disabled=no_speech
                        on:click=move |_| speech::speak(&spoken, || ())
                    >
                        <Icon name=IconName::Volume class="w-3.5 h-3.5" />
                    </button>
                </p>
                {also.clone().map(|a| view! { <p class="text-xs text-zinc-500 dark:text-dim-400 font-jp" lang="ja">{a}</p> })}
            }
                .into_any(),
        )
    };
    view! {
        <div class="text-center space-y-1">
            <p class="font-jp text-4xl text-zinc-900 dark:text-white" lang="ja">{shown}</p>
            {reading.map(|r| view! { <p class="font-jp text-sm text-zinc-500 dark:text-dim-400" lang="ja">{r}</p> })}
            {meaning.map(|m| view! { <p class="text-sm text-zinc-600 dark:text-dim-300">{m}</p> })}
            <p class="pt-2 text-base font-bold text-sakura-600 dark:text-sakura-400">{task}</p>
        </div>
        <form
            class="max-w-md mx-auto space-y-3"
            on:submit=move |ev| {
                ev.prevent_default();
                submit.run(());
            }
        >
            <input
                node_ref=input
                type="text"
                class=INPUT
                placeholder="Type it in kana or romaji"
                aria-label="Your answer"
                autocomplete="off"
                autocapitalize="none"
                spellcheck="false"
                prop:value=move || typed.get()
                prop:readOnly=answered
                on:input=move |ev| {
                    typed.set(event_target_value(&ev));
                    unreadable.set(false);
                }
            />
            <div class="text-center text-sm space-y-1" aria-live="polite">
                {verdict}
            </div>
            <div class="flex justify-center gap-2">
                <button type="submit" class=NEXT>
                    {move || if answered() { rounds.next_label() } else { "Check" }}
                </button>
                <Show when=move || !answered()>
                    <button type="button" class=PLAIN on:click=move |_| give_up.run(false)>
                        "Show answer"
                    </button>
                </Show>
            </div>
        </form>
    }
}

fn missed(ask: &Ask) -> Missed {
    match ask {
        Ask::Grammar(id, example) => {
            let Some(point) = grammar::point(id) else { return Missed::default() };
            let Some(ex) = point.examples.get(*example) else { return Missed::default() };
            let right = grammar_quiz::again(point, *example, |_| 0).map(|q| q.options[q.answer].to_owned()).unwrap_or_default();
            Missed {
                text: ex.japanese.to_owned(),
                reading: ex.reading.to_owned(),
                about: format!("{} · {}", ex.english, point.title),
                answer: right,
                answer_reading: String::new(),
            }
        }
        Ask::Sentence(id) => {
            let Some(line) = building::line_by_id(id) else { return Missed::default() };
            Missed {
                text: line.japanese.clone(),
                reading: line.reading.clone(),
                about: line.english.clone(),
                answer: String::new(),
                answer_reading: String::new(),
            }
        }
        Ask::Scene(id, transitive) => pair_scenes_missed(&(*id, *transitive)),
        Ask::Pair(..) | Ask::Particle(_) | Ask::Counter(_) | Ask::Similar(_) | Ask::Keigo(_) | Ask::Giving(_) => {
            let Some(c) = ask.choice() else { return Missed::default() };
            let (answer, answer_reading) = c.options[c.answer].clone();
            Missed { text: c.text, reading: c.reading, about: c.english, answer, answer_reading }
        }
        Ask::Form(..) | Ask::Number(_) => {
            let Some(t) = typed_of(ask) else { return Missed::default() };
            Missed {
                text: t.shown,
                reading: t.reading.unwrap_or_default(),
                about: match t.meaning {
                    Some(m) => format!("{} · {}", m, t.task),
                    None => t.task.to_owned(),
                },
                answer: t.answer,
                answer_reading: t.answer_reading.unwrap_or_default(),
            }
        }
    }
}
