use leptos::prelude::*;

#[component]
pub fn Footer() -> impl IntoView {
    view! {
        <footer class="hidden md:block border-t border-zinc-200/80 dark:border-dim-800 py-6 text-center text-xs text-zinc-400">
            <p class="font-jp">"一日一語 (Sabi no Nihongo) — Daily Japanese Word & Translation Journal"</p>
            <p class="text-[11px] text-zinc-500 mt-1">
                "Built with Rust + Leptos • Your words stay in this browser"
            </p>
            <p class="text-[11px] text-zinc-500 mt-1">
                "Dictionary lookup uses "
                <a
                    href="https://www.edrdg.org/wiki/index.php/JMdict-EDICT_Dictionary_Project"
                    target="_blank"
                    rel="noopener"
                    class="underline hover:text-zinc-700 dark:hover:text-dim-300"
                >
                    "JMdict"
                </a>
                " and "
                <a
                    href="https://www.edrdg.org/wiki/index.php/KANJIDIC_Project"
                    target="_blank"
                    rel="noopener"
                    class="underline hover:text-zinc-700 dark:hover:text-dim-300"
                >
                    "KANJIDIC"
                </a>
                ", the property of the "
                <a
                    href="https://www.edrdg.org/edrdg/licence.html"
                    target="_blank"
                    rel="noopener"
                    class="underline hover:text-zinc-700 dark:hover:text-dim-300"
                >
                    "Electronic Dictionary Research and Development Group"
                </a>
                ", used under its licence (CC BY-SA 4.0). Example sentences from "
                <a
                    href="https://tatoeba.org"
                    target="_blank"
                    rel="noopener"
                    class="underline hover:text-zinc-700 dark:hover:text-dim-300"
                >
                    "Tatoeba"
                </a>
                " (CC BY 2.0 FR). JLPT levels from Jonathan Waller's lists (CC BY) via "
                <a
                    href="https://github.com/jamsinclair/open-anki-jlpt-decks"
                    target="_blank"
                    rel="noopener"
                    class="underline hover:text-zinc-700 dark:hover:text-dim-300"
                >
                    "open-anki-jlpt-decks"
                </a>
                " (MIT); unofficial, as the JLPT publishes no word lists."
            </p>
        </footer>
    }
}
