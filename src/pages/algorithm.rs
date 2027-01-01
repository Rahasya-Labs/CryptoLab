//! The page for one algorithm.

use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::{components::A, hooks::use_params_map};

use crate::{
    app::page,
    components::{
        badge::Badge,
        callout::Callout,
        demos::{
            DemoView,
            moving_letters::{column_layout, rail_layout},
        },
        facts_table::FactsTable,
        key_fields::{KeyFields, key_numbers, key_parts},
        letter_grid::LetterGrid,
        letter_pairs::{LetterPairs, LetterStacks},
        panel::{Panel, ResultField, TextField},
        step_player::StepPlayer,
    },
    lessons::{
        self,
        body::{Block, headings, parse_body},
    },
    library::{ALGORITHMS, ALPHABET, Algorithm, Picture, find, find_concept},
    pages::{lesson::scroll_to_part, not_found::NotFoundPage},
};

#[component]
pub fn AlgorithmPage() -> impl IntoView {
    let params = use_params_map();
    // `/algorithms` has no name in it, and shows the first algorithm.
    move || match params
        .read()
        .get_str("name")
        .map_or(Some(&ALGORITHMS[0]), find)
    {
        Some(algorithm) => view! { <AlgorithmView algorithm /> }.into_any(),
        None => view! { <NotFoundPage /> }.into_any(),
    }
}

#[component]
fn AlgorithmView(algorithm: &'static Algorithm) -> impl IntoView {
    let message = RwSignal::new("Meet me at the ghat".to_string());
    let decrypt = RwSignal::new(false);
    let parts = key_parts(algorithm);
    let numbers = key_numbers(parts.clone());
    let controls = (!algorithm.keys.is_empty()).then(|| {
        view! {
            <KeyFields algorithm parts />
            <label class="check">
                <input
                    type="checkbox"
                    prop:checked=decrypt
                    on:change:target=move |ev| decrypt.set(ev.target().checked())
                />
                "Decrypt instead"
            </label>
        }
    });
    let result =
        Signal::derive(move || algorithm.run(&numbers.read(), &message.read(), decrypt.get()));
    let problem = move || algorithm.problem(&numbers.read(), &message.read(), decrypt.get());
    let working = move || algorithm.working(&numbers.read(), &message.read(), decrypt.get());
    let title = match algorithm.picture {
        Picture::Alphabet | Picture::KeyLetters => Some("The first letter, worked out"),
        Picture::Pairs => Some("The first pair, worked out"),
        Picture::Rails | Picture::Columns | Picture::Story => None,
    };
    let worked = title.map(|title| {
        let words = move || match working() {
            Some(words) => words,
            None if problem().is_some() => {
                "There is no sum to show until that is put right.".to_string()
            }
            None => "Type a letter from A to Z to see its sum.".to_string(),
        };
        view! {
            <h3>{title}</h3>
            <p class="maths-words">{words}</p>
        }
    });
    // Without a key, encrypting twice brings the message back, so there is nothing to choose.
    let note = controls
        .is_none()
        .then_some("Run the result through again and your message comes back.");
    let maths = algorithm
        .maths
        .iter()
        .filter_map(|slug| find_concept(slug))
        .map(|concept| {
            view! {
                <li>
                    <A href=page(&format!("/maths/{}", concept.slug))>{concept.name}</A>
                </li>
            }
        })
        .collect_view();
    let maths = (!algorithm.maths.is_empty()).then(|| {
        view! {
            <h2>"The mathematics"</h2>
            <ul>{maths}</ul>
        }
    });
    let (section, lesson) = algorithm.lesson.split_once('/').expect("section/lesson");
    let (section, place) = lessons::find(section, lesson).expect("a test checks the lessons");
    let lesson = &section.lessons[place];
    let sources = algorithm
        .sources
        .iter()
        .map(|&(title, address)| {
            view! {
                <li>
                    <a href=address>{title}</a>
                </li>
            }
        })
        .collect_view();

    view! {
        <Title text=algorithm.name />
        <article class="lesson">
            <h1>{algorithm.name}</h1>
            <p>
                <Badge status=algorithm.status />
                " "
                {algorithm.summary}
            </p>
            <div class="bench">
            <Panel id="try" title="Try it">
                <TextField id="message" label="Message" value=message />
                {controls}
                <p class="key-problem" aria-live="polite">{problem}</p>
                <ResultField id="result" label="Result" inputs="message" value=result />
                <CipherPicture algorithm numbers message decrypt />
                <p class="demo-note">{note}</p>
                {worked}
            </Panel>
            <div class="bench-notes">
                <Callout>"This is teaching code. Never use it for real secrets."</Callout>
            <h2>"How it works"</h2>
            <p>{algorithm.how}</p>
            <FactsTable algorithms=std::slice::from_ref(algorithm) />
            <p>
                <A href=page(&format!("/learn/{}", algorithm.lesson))>{format!("Read the lesson: {}", lesson.title)}</A>
            </p>
            {maths}
            <h2>"Sources"</h2>
            <ul>{sources}</ul>
            </div>
            </div>
            {algorithm.story.map(|story| view! { <Story story /> })}
        </article>
    }
}

/// The long explanation, with links to its parts.
#[component]
fn Story(story: &'static str) -> impl IntoView {
    let contents = headings(story)
        .into_iter()
        .map(|(id, title)| {
            view! {
                <li>
                    <a href=format!("#{id}")>{title}</a>
                </li>
            }
        })
        .collect_view();
    let blocks = parse_body(story)
        .expect("a test checks the stories")
        .into_iter()
        .map(|block| match block {
            Block::Html(html) => {
                view! { <div class="lesson-text" inner_html=html></div> }.into_any()
            }
            Block::Demo(demo) => view! { <DemoView demo /> }.into_any(),
        })
        .collect_view();
    Effect::new(|_| scroll_to_part());
    view! {
        <nav class="story-contents" aria-label="On this page">
            <p>"On this page"</p>
            <ol>{contents}</ol>
        </nav>
        {blocks}
    }
}

/// Shows what the cipher does to the message.
#[component]
fn CipherPicture(
    algorithm: &'static Algorithm,
    numbers: Signal<Vec<u8>>,
    message: RwSignal<String>,
    decrypt: RwSignal<bool>,
) -> impl IntoView {
    let stacks =
        Signal::derive(move || algorithm.stacks(&numbers.read(), &message.read(), decrypt.get()));
    match algorithm.picture {
        Picture::Alphabet => {
            let written = Signal::derive(move || algorithm.run(&numbers.read(), ALPHABET, false));
            view! {
                <LetterPairs written />
                <p class="demo-note">"Top: your letter. Bottom: how it is written."</p>
            }
            .into_any()
        }
        Picture::KeyLetters => view! {
            <LetterStacks stacks />
            <p class="demo-note">
                "The first 24 letters. Top: the plain letter. Middle: its key letter. Bottom: how it is written."
            </p>
        }
        .into_any(),
        Picture::Pairs => view! {
            <LetterStacks stacks twos=true />
            <p class="demo-note">
                "The first 24 letters, in pairs. Top: the plain letters. Bottom: how they are written."
            </p>
        }
        .into_any(),
        Picture::Story => ().into_any(),
        Picture::Rails | Picture::Columns => {
            view! { <MovingPicture algorithm numbers message decrypt /> }.into_any()
        }
    }
}

/// The message written on rails or in columns, and read out step by step.
#[component]
fn MovingPicture(
    algorithm: &'static Algorithm,
    numbers: Signal<Vec<u8>>,
    message: RwSignal<String>,
    decrypt: RwSignal<bool>,
) -> impl IntoView {
    let rails = algorithm.picture == Picture::Rails;
    // A zigzag is one long row, so it has room for fewer characters.
    let most = if rails { 19 } else { 48 };
    let step = RwSignal::new(0_usize);
    let plain = Signal::derive(move || {
        if decrypt.get() {
            algorithm.run(&numbers.read(), &message.read(), true)
        } else {
            message.get()
        }
    });
    let shown = Signal::derive(move || plain.read().chars().take(most).collect::<Vec<char>>());
    let layout = Signal::derive(move || {
        let key = numbers.read();
        if rails {
            rail_layout(shown.read().len(), key[0].into())
        } else {
            let keyword: String = key.iter().map(|&n| char::from(b'A' + n)).collect();
            column_layout(shown.read().len(), &keyword)
        }
    });
    Effect::new(move |_| {
        layout.track();
        step.set(0);
    });
    let note = move || {
        let long = plain.read().chars().count() > most;
        let what = if rails { "rail" } else { "column" };
        let mut note = format!(
            "The plain message, as it is written down. Each step reads one {what}. An empty tile is a space."
        );
        if long {
            note += &format!(
                " The picture treats the first {most} characters as a message of their own."
            );
        }
        note
    };
    view! {
        <div class="grid-scroll" tabindex="0" role="region" aria-label="The message, written down">
            <LetterGrid letters=shown layout step />
        </div>
        <StepPlayer step last=Signal::derive(move || layout.read().steps()) />
        <p class="demo-note">{note}</p>
    }
}
