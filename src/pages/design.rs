//! The design system page: every token, component and movement, live.
//! Build new interface work from what is here. If something is missing, add it here first.

use leptos::prelude::*;
use leptos_meta::Title;

use crate::{
    algorithms::{
        frequency::{WORKBENCH, counts},
        transposition::scytale_order,
    },
    components::{
        algorithm_nav::AlgorithmNav,
        alphabet_strip::AlphabetStrip,
        badge::{Badge, Status},
        bit_field::{Bit, BitField, Frame},
        bit_row::BitRow,
        callout::Callout,
        cipher_wheel::CipherWheel,
        decipher::Decipher,
        demos::DemoView,
        facts_table::FactsTable,
        fingerprint::Fingerprint,
        icon::{GlyphView, Icon, IconView, PADLOCK, SPEECH},
        key_fields::{KeyFields, key_parts},
        letter_bars::{LetterBars, ranked},
        letter_grid::{Layout, LetterGrid},
        letter_pairs::{LetterPairs, LetterStacks},
        logo::Logo,
        motion_toggle::MotionToggle,
        panel::ChoiceField,
        panel::{BlockField, Panel, RangeField, ResultField, TextField, WordField},
        puppet::Puppet,
        quiz::{Choice, Quiz},
        reading_progress::ReadingProgress,
        scene::Scene,
        state_figure::StateFigure,
        state_grid::StateGrid,
        step_player::StepPlayer,
        symbol::{Symbol, SymbolView},
        theme_toggle::ThemeToggle,
    },
    lessons::body::Demo,
    library::ALGORITHMS,
};

/// Address and title of each part of the page, in order.
const PARTS: [(&str, &str); 7] = [
    ("motion", "Motion"),
    ("demos", "Interactive demos"),
    ("colour", "Colour"),
    ("type", "Type"),
    ("shapes", "Logo, icons and patterns"),
    ("controls", "Buttons and fields"),
    ("content", "Lesson content"),
];

/// Token, dark value, light value, use. A test compares the values with the stylesheet.
const THEME_COLOURS: [(&str, &str, &str, &str); 14] = [
    ("bg", "#220b10", "#fdf4f2", "Page background"),
    ("surface", "#35131a", "#ffffff", "Panels and callouts"),
    ("sunken", "#170609", "#f7e5e0", "Results and code"),
    ("line", "#60303a", "#e6c8c0", "Dividers and temples"),
    (
        "control",
        "#b98a7e",
        "#96655c",
        "Edges of buttons and fields",
    ),
    ("text", "#fff3e4", "#33090f", "Main text"),
    ("muted", "#e6c3b4", "#6e3a3c", "Supporting text"),
    ("link", "#ffc94f", "#9c0f25", "Links"),
    (
        "kumkum",
        "#c4142f",
        "#b30f2a",
        "Brand, main buttons, data squares",
    ),
    (
        "kumkum-strong",
        "#a50f26",
        "#8f0b20",
        "Main button under the pointer",
    ),
    (
        "haldi",
        "#f2b632",
        "#b87700",
        "Kolam, borders, focus, where you are",
    ),
    ("good", "#6cc27f", "#2b7a3f", "Correct and current"),
    ("warn", "#ff8a3c", "#b9480a", "Warnings and broken ciphers"),
    ("on-warn", "#220b10", "#ffffff", "Text on a warning"),
];

/// Token, value, use.
const MOTION: [(&str, &str, &str); 3] = [
    ("fast", "120ms", "A control answers a press or a pointer"),
    ("move", "320ms", "One square, letter or row moves"),
    ("slow", "640ms", "A move that has to be followed closely"),
];

const QUIZ: [Choice; 3] = [
    Choice {
        text: "Base64 encoding",
        correct: false,
        why: "Encoding only changes how data is written. Anyone can change it back.",
    },
    Choice {
        text: "Encryption",
        correct: true,
        why: "Without the right key, the ciphertext should tell you nothing useful.",
    },
    Choice {
        text: "SHA-256 hashing",
        correct: false,
        why: "Hashing needs no key, and it is not meant to be undone.",
    },
];

/// One component: its name, where it lives, when to use it, a live example and the code.
#[component]
fn Specimen(
    name: &'static str,
    /// Module and item, or the CSS class.
    source: &'static str,
    when: &'static str,
    #[prop(optional)] code: &'static str,
    children: Children,
) -> impl IntoView {
    let code = (!code.is_empty()).then(|| {
        view! {
            <details>
                <summary>"Show the code"</summary>
                <pre>
                    <code>{code}</code>
                </pre>
            </details>
        }
    });
    view! {
        <section class="specimen">
            <h3>{name}</h3>
            <p>{when} " " <code>{source}</code></p>
            <div class="specimen-live">{children()}</div>
            {code}
        </section>
    }
}

/// A part of the page, titled from [`PARTS`].
#[component]
fn Part(id: &'static str, children: Children) -> impl IntoView {
    let title = PARTS.iter().find(|part| part.0 == id).map(|part| part.1);
    view! {
        <section class="design-part" id=id>
            <h2>{title}</h2>
            {children()}
        </section>
    }
}

#[component]
pub fn DesignPage() -> impl IntoView {
    // `rel="external"` keeps the router from treating a jump as a page change.
    let outline = PARTS
        .map(|(id, title)| {
            view! {
                <li>
                    <a href=format!("#{id}") rel="external">
                        {title}
                    </a>
                </li>
            }
        })
        .collect_view();

    view! {
            <Title text="Design system" />
            <ReadingProgress />
            <div class="container lesson-layout design">
                <nav class="outline" aria-label="On this page">
                    <p>"On this page"</p>
                    <ol>{outline}</ol>
                </nav>
                <article class="lesson">
                    <header>
                        <h1>
    <Decipher text="Design system" />
    </h1>
                        <p class="lead">
                            "Every colour, component and movement used in CryptoLab, working. Build from this page. If something is missing, add it here first, then use it."
                        </p>
                        <Fingerprint text="Design system" />
                    </header>
                    <Motion />
                    <Demos />
                    <Colour />
                    <Type />
                    <Shapes />
                    <Controls />
                    <Content />
                </article>
            </div>
        }
}

/// A square of one colour token, with its value and use.
fn swatch(token: &'static str, value: &'static str, usage: &'static str) -> impl IntoView {
    view! {
        <li>
            <span class="swatch" style=format!("background: var(--{token})")></span>
            <span>
                <code>{format!("--{token}")}</code>
                " "
                <span class="swatch-value">{value}</span>
                <br />
                {usage}
            </span>
        </li>
    }
}

#[component]
fn Colour() -> impl IntoView {
    let theme = |name: &'static str, title: &'static str, light: bool| {
        view! {
            <div class="theme-sample" data-theme=name>
                <h3>{title}</h3>
                <ul class="swatches">
                    {THEME_COLOURS
                        .map(|(token, dark_value, light_value, usage)| {
                            swatch(token, if light { light_value } else { dark_value }, usage)
                        })
                        .collect_view()}
                </ul>
                <p>"Text, " <a href="#colour" rel="external">"a link"</a> " and a status."</p>
                <p>
                    <Badge status=Status::Current />
                    " "
                    <Badge status=Status::Broken />
                </p>
                <button type="button" class="button button-primary">
                    "Main button"
                </button>
            </div>
        }
    };
    view! {
        <Part id="colour">
            <p>
                "Use the token, never the hex value, so both themes keep working. Text needs a contrast of at least 4.5 to 1. Colour never carries meaning alone."
            </p>
            <div class="theme-samples">
                {theme("dark", "Dark theme", false)} {theme("light", "Light theme", true)}
            </div>
        </Part>
    }
}

#[component]
fn Type() -> impl IntoView {
    view! {
        <Part id="type">
            <p>
                "Anek Latin, drawn by Ek Type in Mumbai, for everything except data. Headings use its wider cut."
            </p>
            <div class="type-samples">
                <p class="sample-h1">"Page title"</p>
                <p class="sample-h2">"Part of a page"</p>
                <p class="sample-h3">"Smaller heading"</p>
                <p class="lead">"Lead text introduces a page in one or two sentences."</p>
                <p>
                    "Body text is 18 px with lines of at most 66 characters. It explains one idea at a time, in short sentences and everyday words."
                </p>
                <p lang="hi">"नमस्ते दुनिया"</p>
                <p>
                    <code>"4e 61 6d 61 73 74 65"</code>
                    " Monospace is for bytes, code and ciphertext, so that characters line up."
                </p>
            </div>
        </Part>
    }
}

#[component]
fn Shapes() -> impl IntoView {
    view! {
        <Part id="shapes">
            <Specimen
                name="Logo"
                source="logo::Logo"
                when="Blocks form a C around one protected block. Keep one block of space around it."
            >
                <p class="wordmark">
                    <Logo />
                    "CryptoLab"
                </p>
            </Specimen>
            <Specimen
                name="Interface icons"
                source="icon::IconView"
                when="Always beside text, or inside a button with a label."
                code="<IconView icon=Icon::Play />"
            >
                <ul class="icon-list">
                    {Icon::ALL
                        .map(|(icon, name)| {
                            view! {
                                <li>
                                    <IconView icon />
                                    {name}
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </Specimen>
            <Specimen
                name="Section symbols"
                source="symbol::SymbolView"
                when="One for each course section. Use them with respect: never on a button, a warning or a broken cipher."
                code="<SymbolView symbol=Symbol::Lotus />"
            >
                <ul class="symbol-list">
                    {Symbol::ALL
                        .map(|(symbol, name)| {
                            view! {
                                <li>
                                    <SymbolView symbol />
                                    {name}
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </Specimen>
            <Specimen
                name="Temple border"
                source=".temple-border"
                when="The stepped edge of a temple, as woven on sarees. On panels, the header and the footer. Not between paragraphs."
                code="<div class=\"temple-border\" aria-hidden=\"true\"></div>"
            >
                <div class="temple-border" aria-hidden="true"></div>
            </Specimen>
            <Specimen
                name="Data glyphs"
                source="icon::GlyphView"
                when="A readable or a locked message on its way, drawn on a 5 by 5 grid."
                code="<GlyphView glyph=PADLOCK />"
            >
                <div class="glyph-list">
                    <GlyphView glyph=SPEECH />
                    <GlyphView glyph=PADLOCK />
                </div>
            </Specimen>
            <Specimen
                name="Fingerprint"
                source="fingerprint::Fingerprint"
                when="The real SHA-256 value of a title. Put it under lesson titles, and never use a made-up pattern."
                code="<Fingerprint text=\"Design system\" />"
            >
                <Fingerprint text="Fingerprint" />
            </Specimen>
        </Part>
    }
}

#[component]
fn Controls() -> impl IntoView {
    let message = RwSignal::new("Namaste".to_string());
    let amount = RwSignal::new(3_u8);
    let choice = RwSignal::new(3_u8);
    let block = RwSignal::new("16 letters fit".to_string());
    let keyword = RwSignal::new("LEMON".to_string());
    view! {
        <Part id="controls">
            <Specimen
                name="Buttons"
                source=".button, .button-primary"
                when="One main button per page. The label says what will happen."
                code="<button type=\"button\" class=\"button button-primary\">\"Encrypt message\"</button>"
            >
                <div class="actions">
                    <button type="button" class="button button-primary">
                        "Encrypt message"
                    </button>
                    <button type="button" class="button">
                        "Clear message"
                    </button>
                </div>
            </Specimen>
            <Specimen
                name="Theme button"
                source="theme_toggle::ThemeToggle"
                when="In the site header. Switches the theme and remembers it on the device."
            >
                <ThemeToggle />
            </Specimen>
            <Specimen
                name="Status badges"
                source="badge::Badge"
                when="Every cipher and disputed story gets one."
                code="<Badge status=Status::Broken />"
            >
                <dl class="badge-list">
                    {Status::ALL
                        .map(|(status, usage)| {
                            view! {
                                <dt>
                                    <Badge status />
                                </dt>
                                <dd>{usage}</dd>
                            }
                        })
                        .collect_view()}
                </dl>
            </Specimen>
            <Specimen
                name="Panel and fields"
                source="panel::{Panel, TextField, RangeField, ChoiceField, WordField, BlockField, ResultField}"
                when="The frame for anything the reader can try. Results update while they type."
                code="<Panel id=\"example\" title=\"Try it: repeat a message\">\n    <TextField id=\"example-text\" label=\"Message\" value=message />\n    <RangeField id=\"example-times\" label=\"Times\" max=5 value=amount />\n    <ResultField\n        id=\"example-result\"\n        label=\"Result\"\n        inputs=\"example-text example-times\"\n        value=Signal::derive(move || message.read().repeat(amount.get().into()))\n    />\n</Panel>"
            >
                <Panel id="example" title="Try it: repeat a message">
                    <BlockField id="example-block" label="One AES block" value=block />
                    <TextField id="example-text" label="Message" value=message />
                    <WordField id="example-word" label="Keyword" value=keyword />
                    <RangeField id="example-times" label="Times" max=5 value=amount />
                    <ChoiceField id="example-choice" label="Only some numbers" choices=&[1, 3, 5] value=choice />
                    <ResultField
                        id="example-result"
                        label="Result"
                        inputs="example-text example-times"
                        value=Signal::derive(move || message.read().repeat(amount.get().into()))
                    />
                </Panel>
            </Specimen>
            <Specimen
                name="Letter pairs"
                source="letter_pairs::LetterPairs"
                when="Shows what each letter is written as, for any cipher that swaps letters."
                code="<LetterPairs written=Signal::stored(\"ZYXWVUTSRQPONMLKJIHGFEDCBA\".to_string()) />"
            >
                <LetterPairs written=Signal::stored("ZYXWVUTSRQPONMLKJIHGFEDCBA".to_string()) />
            </Specimen>
            <Specimen
                name="Letter stacks"
                source="letter_pairs::LetterStacks"
                when="Shows the start of a message above what it becomes, for a cipher that does not treat every A alike. A key letter can go between."
                code="<LetterStacks stacks />\n<LetterStacks stacks twos=true />"
            >
                <LetterStacks stacks=Signal::stored(
                    ["ALL", "TEX", "TMF"].map(String::from).to_vec(),
                ) />
                <LetterStacks
                    stacks=Signal::stored(["HH", "EI", "LA", "PT"].map(String::from).to_vec())
                    twos=true
                />
            </Specimen>
            <Specimen
                name="Facts table"
                source="facts_table::FactsTable"
                when="The facts about one algorithm, one in each row, or several of the same kind with a row each."
                code="<FactsTable algorithms=&ALGORITHMS />"
            >
                <FactsTable algorithms=&ALGORITHMS[..1] />
                <FactsTable algorithms=&ALGORITHMS />
            </Specimen>
            <Specimen
                name="Key fields"
                source="key_fields::KeyFields"
                when="The key an algorithm needs, from its entry in the list: a slider, a list, a grid of numbers or a word. A key that cannot work is explained in .key-problem."
                code="<KeyFields algorithm parts=key_parts(algorithm) />\n<p class=\"key-problem\" aria-live=\"polite\">{problem}</p>"
            >
                <Panel id="example-key" title="Try it: choose a key">
                    {[2, 3, 4]
                        .map(|place| {
                            let algorithm = &ALGORITHMS[place];
                            view! {
                                <KeyFields algorithm parts=key_parts(algorithm) named=true />
                            }
                        })
                        .collect_view()}
                    <p class="key-problem">"The keyword needs at least one letter from A to Z."</p>
                </Panel>
            </Specimen>
            <Specimen
                name="Site header and footer"
                source="site_header::SiteHeader, site_footer::SiteFooter"
                when="On every page, so look at the top and bottom of this one."
            >
                <p>"Turmeric gold marks the page the reader is on."</p>
            </Specimen>
        </Part>
    }
}

#[component]
fn Content() -> impl IntoView {
    view! {
        <Part id="content">
            <Specimen
                name="Algorithm list"
                source="algorithm_nav::AlgorithmNav"
                when="The sidebar of the algorithm pages. On a narrow screen a button opens it over the page."
                code="<AlgorithmNav shown=Signal::stored(\"caesar\".to_string()) />\n<AlgorithmNav shown=shown maths=true />"
            >
                <AlgorithmNav shown=Signal::stored("caesar".to_string()) />
            </Specimen>
            <Specimen
                name="Bench"
                source=".bench, .bench-notes"
                when="Something to try, with notes beside it on a wide screen. On a phone the notes come after."
                code="<div class=\"bench\">\n    <Panel id=\"try\" title=\"Try it\">...</Panel>\n    <div class=\"bench-notes\">...</div>\n</div>"
            >
                <div class="bench">
                    <p>"The thing to try."</p>
                    <div class="bench-notes">
                        <p>"What to know about it."</p>
                    </div>
                </div>
            </Specimen>
            <Specimen
                name="Callout"
                source="callout::Callout"
                when="Something the reader must not miss. At most one or two per lesson."
                code="<Callout>\"Never use this cipher for real secrets.\"</Callout>"
            >
                <Callout>"Never use this cipher for real secrets."</Callout>
            </Specimen>
            <Specimen
                name="Quiz"
                source="quiz::Quiz"
                when="A quick check of one idea. Every answer explains itself, and a right one is greeted with petals. Nothing is scored or stored."
                code="<Quiz id=\"needs-key\" question=\"Which of these needs a secret key?\" choices=&QUIZ />"
            >
                <Quiz
                    id="needs-key"
                    question="Which of these needs a secret key?"
                    choices=const { &QUIZ }
                />
            </Specimen>
            <Specimen
                name="Table"
                source=".facts"
                when="For facts that readers compare. Give it a caption and header cells."
            >
                <table class="facts">
                    <caption>"Longer keys use more rounds"</caption>
                    <thead>
                        <tr>
                            <th scope="col">"Variant"</th>
                            <th scope="col">"Rounds"</th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr>
                            <th scope="row">"AES-128"</th>
                            <td>"10"</td>
                        </tr>
                        <tr>
                            <th scope="row">"AES-256"</th>
                            <td>"14"</td>
                        </tr>
                    </tbody>
                </table>
            </Specimen>
            <Specimen
                name="Timeline"
                source="demos::DemoView"
                when="History in order. Every event links its source, and disputed ones say so."
                code="{{demo:timeline-early}}"
            >
                <div class="specimen-scroll" tabindex="0" role="group" aria-label="Timeline example">
                    <DemoView demo=Demo::TimelineEarly />
                </div>
            </Specimen>
            <Specimen
                name="Message as an AES state"
                source="state_figure::StateFigure"
                when="The reader's own message going through real AES, round by round. Used on the home page."
            >
                <StateFigure />
            </Specimen>
        </Part>
    }
}

#[component]
fn Motion() -> impl IntoView {
    let moved = RwSignal::new(false);
    let puppet_there = RwSignal::new(false);
    let replays = Trigger::new();
    let step = RwSignal::new(0_usize);
    let grid_step = RwSignal::new(0_usize);
    let field_step = RwSignal::new(0_usize);
    let letters_step = RwSignal::new(0_usize);
    let grid_letters: Vec<char> = "MEETMEATNINE".chars().collect();
    let places = (0..12).map(|place| (place / 4, place % 4)).collect();
    let grid_layout = Layout::new(places, &scytale_order(12, 3), |place| place.1);
    let key = RwSignal::new(3_u8);
    let byte = RwSignal::new(0b0100_1110_u8);
    let tracks = MOTION
        .map(|(token, value, usage)| {
            view! {
                <li>
                    <p>
                        <code>{format!("--{token}")}</code>
                        " "
                        <span class="swatch-value">{value}</span>
                        " "
                        {usage}
                    </p>
                    <div class="track">
                        <span
                            class:moved=moved
                            style=format!("transition-duration: var(--{token})")
                        ></span>
                    </div>
                </li>
            }
        })
        .collect_view();
    view! {
        <Part id="motion">
            <ul>
                <li>"Movement carries the subject: a kolam drawn from a real hash, real ciphers, real bytes."</li>
                <li>"Lessons and demos wait for the reader, who can pause, go back and repeat."</li>
                <li>
                    "The background and titles may move by themselves. One button in the header stops them, and a device set to less motion starts with them off."
                </li>
            </ul>
            <Specimen
                name="Kolam background"
                source="kolam::KolamField, motion_toggle::MotionToggle"
                when="Behind every page. A real SHA-256 value decides which dots the line joins. Move the mouse over it, or press anywhere to draw the next one. It stays faint behind text."
            >
                <MotionToggle />
            </Specimen>
            <Specimen
                name="Temple scene"
                source="scene::Scene"
                when="The top of the home page: Saptarishi and Devanagari letters in the sky, a turning lotus mandala, and temples with lit diyas."
                code="<section class=\"hero\">\n    <Scene />\n    ...\n</section>"
            >
                <div class="scene-sample">
                    <Scene />
                </div>
            </Specimen>
            <Specimen
                name="Shadow puppet"
                source="puppet::Puppet"
                when="For a story from the epics, where the lesson then gives the technical meaning. He moves only when the reader asks. Drawn after the leather puppets of Andhra Pradesh; new figures need the owner's approval."
                code="<Puppet there />"
            >
                <Puppet there=puppet_there />
                <button
                    type="button"
                    class="button"
                    on:click=move |_| puppet_there.update(|there| *there = !*there)
                >
                    "Fly"
                </button>
            </Specimen>
            <Specimen
                name="Title that decrypts"
                source="decipher::Decipher"
                when="For page titles only. Letters begin as a real shift cipher and move back into place, once."
                code="<h1><Decipher text=\"What is cryptography?\" /></h1>"
            >
                <p class="sample-h2">
                    {move || {
                        replays.track();
                        view! { <Decipher text="From secret to readable" /> }
                    }}
                </p>
                <button type="button" class="button" on:click=move |_| replays.notify()>
                    <IconView icon=Icon::Restart />
                    "Play again"
                </button>
            </Specimen>
            <Specimen
                name="Cipher wheel"
                source="cipher_wheel::CipherWheel"
                when="Drag the inner ring to set a shift cipher's key. Always pair it with a slider for keyboards."
                code="<CipherWheel key />\n<RangeField id=\"wheel-key\" label=\"Key\" max=25 value=key />"
            >
                <CipherWheel key />
            </Specimen>
            <Specimen
                name="Reading progress"
                source="reading_progress::ReadingProgress"
                when="Blocks along the top edge fill as the reader scrolls. On lessons and this page."
            >
                <p>"Scroll, and watch the top of the window."</p>
            </Specimen>
            <Specimen
                name="Speeds"
                source="--fast, --move, --slow, --ease"
                when="Use these tokens, and move with transform and opacity only."
                code="transition: transform var(--move) var(--ease);"
            >
                <ul class="tracks">{tracks}</ul>
                <button type="button" class="button" on:click=move |_| moved.update(|m| *m = !*m)>
                    "Move the squares"
                </button>
            </Specimen>
            <Specimen
                name="Step player"
                source="step_player::StepPlayer"
                when="For anything that happens in steps. It changes one number; the picture follows."
                code="let step = RwSignal::new(0_usize);\n<StepPlayer step last=5 />"
            >
                <StepPlayer step last=5 />
            </Specimen>
            <Specimen
                name="State grid"
                source="state_grid::StateGrid"
                when="The AES state. Rows slide, and bytes that leave on the left return on the right."
                code="<StateGrid state shifts=Signal::derive(move || [0, step.get(), 0, 0]) />"
            >
                <StateGrid
                    state=[[0, 1, 2, 3], [4, 5, 6, 7], [8, 9, 10, 11], [12, 13, 14, 15]]
                    shifts=Signal::derive(move || [0, grid_step.get(), 0, 0])
                />
                <button
                    type="button"
                    class="button"
                    on:click=move |_| grid_step.update(|step| *step = (*step + 1) % 4)
                >
                    "Move the second row"
                </button>
            </Specimen>
            <Specimen
                name="Alphabet strip"
                source="alphabet_strip::AlphabetStrip"
                when="Shows a shift cipher's key as a sliding alphabet."
                code="<AlphabetStrip key />"
            >
                <AlphabetStrip key />
                <div class="demo-field">
                    <RangeField id="strip-key" label="Key" max=25 value=key />
                </div>
            </Specimen>
            <Specimen
                name="Letter grid"
                source="letter_grid::LetterGrid"
                when="A message written in a pattern. Letters slide into a line as they are read, one group for each step. Put a long one in .grid-scroll, so that it stays readable on a phone."
                code="<div class=\"grid-scroll\" tabindex=\"0\" role=\"region\" aria-label=\"The message, written down\">\n    <LetterGrid letters layout step />\n</div>"
            >
                <LetterGrid letters=grid_letters layout=grid_layout step=letters_step />
                <StepPlayer step=letters_step last=4 />
            </Specimen>
            <Specimen
                name="Verse"
                source=".verse"
                when="A Sanskrit verse in a lesson. Set its language, and never mark it as a warning."
                code="<p class=\"verse\" lang=\"sa\">...</p>"
            >
                <p class="verse" lang="sa">
                    "स्थिरागसां सदाराध्या विहताकततामता ।"
                    <br />
                    "सत्पादुके सरासा मा रङ्गराजपदं नय ॥"
                </p>
            </Specimen>
            <Specimen
                name="Letter bars"
                source="letter_bars::LetterBars"
                when="How often letters or signs appear. Give two charts the same top to compare them."
                code="<LetterBars title=\"This message\" bars top />"
            >
                <LetterBars title="Letters in a message" bars=ranked(&counts(WORKBENCH)) top=58_u32 />
            </Specimen>
            <Specimen
                name="Bit field"
                source="bit_field::BitField"
                when="Bits that travel, so that the reader can follow each one through a shuffle. Give every step the same squares in the same order. Add a StepPlayer and a sentence for each step."
                code="<BitField\n    columns=8.0\n    rows=2.0\n    frame=Signal::derive(move || Frame { bits: bits(step.get()), ..Default::default() })\n    label=\"Sixteen bits\"\n/>"
            >
                <BitField
                    columns=8.0
                    rows=2.0
                    frame=Signal::derive(move || Frame {
                        bits: (0..16_usize)
                            .map(|place| {
                                let to = if field_step.get() == 0 { place } else { 7 * place % 16 };
                                Bit::at(to, 8, byte.get() & (0x80 >> (place % 8)) != 0)
                            })
                            .collect(),
                        ..Default::default()
                    })
                    label="Sixteen bits that change places"
                />
                <StepPlayer step=field_step last=1 />
            </Specimen>
            <Specimen
                name="Bit row"
                source="bit_row::BitRow"
                when="One byte as eight squares. The reader can flip them when that teaches something."
                code="<BitRow label=\"Message\" value=byte on_flip=byte />"
            >
                <BitRow label="Byte" value=byte on_flip=byte />
            </Specimen>
        </Part>
    }
}

#[component]
fn Demos() -> impl IntoView {
    let demos = [
        ("clock", Demo::Clock),
        ("squares", Demo::Squares),
        ("ladder", Demo::Ladder),
        ("two-letters", Demo::TwoLetters),
        ("send-message", Demo::SendMessage),
        ("cipher-wheel", Demo::CipherWheel),
        ("hanuman", Demo::Hanuman),
        ("shift-steps", Demo::ShiftSteps),
        ("shift-rows", Demo::ShiftRows),
        ("xor", Demo::Xor),
        ("compare-hashes", Demo::CompareHashes),
        ("shift", Demo::Shift),
        ("try-every-key", Demo::TryEveryKey),
        ("encoding", Demo::Encoding),
        ("first-letters", Demo::FirstLetters),
        ("scytale", Demo::Scytale),
        ("rail-fence", Demo::RailFence),
        ("columns", Demo::Columns),
        ("horse-verse", Demo::HorseVerse),
        ("substitution", Demo::Substitution),
        ("polybius", Demo::Polybius),
        ("workbench", Demo::Workbench),
        ("homophones", Demo::Homophones),
        ("des-history", Demo::DesHistory),
        ("des-journey", Demo::DesJourney),
        ("des-round", Demo::DesRound),
        ("des-mixer", Demo::DesMixer),
        ("des-s-box", Demo::DesSBox),
        ("des-keys", Demo::DesKeys),
        ("des-machine", Demo::DesMachine),
        ("des-avalanche", Demo::DesAvalanche),
        ("des-blocks", Demo::DesBlocks),
        ("des-crack", Demo::DesCrack),
    ]
    .map(|(name, demo)| {
        view! {
            <div class="design-demo">
                <p>
                    <code>{format!("{{{{demo:{name}}}}}")}</code>
                </p>
                <DemoView demo />
            </div>
        }
    })
    .collect_view();
    view! {
        <Part id="demos">
            <p>
                "Finished demos, built from the parts above. A lesson places one by writing its marker alone on a line."
            </p>
            {demos}
        </Part>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Adding a component without showing it here fails this test.
    #[test]
    fn every_component_is_on_this_page() {
        let page = include_str!("design.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap();
        let modules = include_str!("../components/mod.rs").lines();
        for name in modules.filter_map(|line| line.strip_prefix("pub mod ")?.strip_suffix(';')) {
            assert!(page.contains(&format!("{name}::")), "{name} is missing");
        }
    }

    /// The colours and speeds listed here are exactly the tokens in the stylesheet.
    #[test]
    fn tokens_match_the_stylesheet() {
        let css = include_str!("../../assets/styles.css");
        let block = |selector: &str| {
            let rest = css.split_once(selector).expect(selector).1;
            rest.split_once('}').unwrap().0
        };
        let tokens = |block: &str| -> Vec<(String, String)> {
            block
                .split(';')
                .filter_map(|line| {
                    let (name, value) = line.rsplit_once("--")?.1.split_once(": ")?;
                    let listed = value.starts_with('#') || value.ends_with("ms");
                    listed.then(|| (name.to_string(), value.to_string()))
                })
                .collect()
        };
        let own = |name: &str, value: &str| (name.to_string(), value.to_string());

        let mut dark: Vec<_> = THEME_COLOURS.iter().map(|t| own(t.0, t.1)).collect();
        dark.extend(MOTION.iter().map(|t| own(t.0, t.1)));
        assert_eq!(tokens(block(":root, [data-theme=\"dark\"] {")), dark);

        let light: Vec<_> = THEME_COLOURS.iter().map(|t| own(t.0, t.2)).collect();
        assert_eq!(tokens(block("[data-theme=\"light\"] {")), light);
    }
}
