#[cfg(target_arch = "wasm32")]
mod wasm;

use pulldown_cmark::{html, CodeBlockKind, CowStr, Event, Options, Parser, Tag, TagEnd};
use spedescript::json_string;

const GITHUB: &str = "https://github.com/janit/spedescript";
const GAME: &str = "/nopeustesti";
const INCLUDE: &str = "#include \"spedescriptlib.hpp\"";
const DEFAULT_INPUT: &str = "Härski Hartikainen";

const KIELI: &str = include_str!("../../KIELI.md");
const MUUTOKSET: &str = include_str!("../../MUUTOKSET.md");
const ETUSIVU: &str = include_str!("../sisalto/etusivu.md");
const ALOITA: &str = include_str!("../sisalto/aloita.md");
const VIKKELYYSKOE: &str = include_str!("../../esimerkit/vikkelyyskoe.cpp");

struct Example {
    slug: &'static str,
    title: &'static str,
    summary: &'static str,
    source: &'static str,
    input: &'static str,
}

const EXAMPLES: &[Example] = &[
    Example {
        slug: "test",
        title: "test.cpp",
        summary: "Alkuperäinen SpedeScript-ohjelma vuodelta 2018. Tulostaa Tuura.",
        source: include_str!("../../test.cpp"),
        input: "",
    },
    Example {
        slug: "uunoturhapuro",
        title: "uunoturhapuro.cpp",
        summary: "FizzBuzz, vuan Uunolla ja Turhapurolla.",
        source: include_str!("../../esimerkit/uunoturhapuro.cpp"),
        input: "",
    },
    Example {
        slug: "alkuluvut",
        title: "alkuluvut.cpp",
        summary: "Alkuluvut alle sadan.",
        source: include_str!("../../esimerkit/alkuluvut.cpp"),
        input: "",
    },
    Example {
        slug: "fibonacci",
        title: "fibonacci.cpp",
        summary: "Fibonaccin luvut muistista, kunnes mittari pyörähtää ympäri.",
        source: include_str!("../../esimerkit/fibonacci.cpp"),
        input: "",
    },
    Example {
        slug: "kuulemma",
        title: "kuulemma.cpp",
        summary: "Kysyy nimen ja sanoo sen takaperin.",
        source: include_str!("../../esimerkit/kuulemma.cpp"),
        input: DEFAULT_INPUT,
    },
    Example {
        slug: "muisti",
        title: "muisti.cpp",
        summary: "Uuno menettää muistinsa, ja se palailee pätkittäin.",
        source: include_str!("../../esimerkit/muisti.cpp"),
        input: "",
    },
    Example {
        slug: "kymppitonni",
        title: "kymppitonni.cpp",
        summary: "Tietovisa, jossa potti tuplaantuu tai tulee voe rähmä.",
        source: include_str!("../../esimerkit/kymppitonni.cpp"),
        input: include_str!("../../esimerkit/kymppitonni.syote"),
    },
    Example {
        slug: "lotto",
        title: "lotto.cpp",
        summary: "Lottovoittaja UKK Turhapuron rivi, joka kerta eri.",
        source: include_str!("../../esimerkit/lotto.cpp"),
        input: "",
    },
    Example {
        slug: "vikkelyyskoe",
        title: "vikkelyyskoe.cpp",
        summary:
            "Reaktiopelin säännöt. Ohjelma ajetaan kerran jokaista napinpainallusta ja valoa kohti.",
        source: VIKKELYYSKOE,
        input: include_str!("../../esimerkit/vikkelyyskoe.syote"),
    },
    Example {
        slug: "aivopieru",
        title: "aivopieru.cpp",
        summary: "Brainfuck-tulkki, eli todistus Turing-täydellisyydestä.",
        source: include_str!("../../esimerkit/aivopieru.cpp"),
        input: "",
    },
];

const NAVIGATION: &[(&str, &str)] = &[
    ("/", "Etusivu"),
    ("/aloita", "Aloita"),
    ("/kokeile", "Kokeile"),
    ("/esimerkit", "Esimerkit"),
    ("/kieli", "Kieli"),
    ("/muutokset", "Muutokset"),
    (GITHUB, "GitHub"),
    (GAME, "Nopeustesti"),
];

const STATEMENT_WORDS: &[&str] = &[
    "suattaapi",
    "suottaapi",
    "olla",
    "olla_vuan",
    "nimittain",
    "suattaapi_olla_etta",
    "vuan_suattaapi_olla",
    "aina_vuan",
    "eheheh",
    "helvata",
    "tokasta",
    "antaa_olla",
    "voe_rahma",
    "hapy_endko",
    "menettaa_muistinsa",
    "muisti_palailee_patkittain",
];

const VALUE_WORDS: &[&str] = &[
    "muistaakseni",
    "kuulemma",
    "kymppitonni",
    "ynnee",
    "vahentee",
    "kertoo",
    "jakkaa",
    "jiannos",
    "tupla_uuno",
    "lottovoittaja",
    "sama_se",
    "vahemman",
    "ei_oo",
    "seka",
    "tahi",
    "pituus",
    "pala",
    "koodi",
    "merkki",
    "luvuksi",
];

pub struct Page {
    pub title: String,
    pub html: String,
    pub found: bool,
}

struct Section {
    slug: String,
    title: String,
    body: &'static str,
}

fn sections() -> (&'static str, Vec<Section>) {
    let mut starts: Vec<(usize, usize)> = Vec::new();
    let mut offset = 0;
    let mut fenced = false;
    for line in KIELI.split_inclusive('\n') {
        if line.starts_with("```") {
            fenced = !fenced;
        }
        if !fenced && line.starts_with("## ") {
            starts.push((offset, offset + line.len()));
        }
        offset += line.len();
    }
    let intro_end = starts.first().map_or(KIELI.len(), |(start, _)| *start);
    let intro = KIELI[..intro_end]
        .split_once('\n')
        .map_or("", |(_, rest)| rest);
    let mut found = Vec::new();
    for (index, (start, body_start)) in starts.iter().enumerate() {
        let end = starts.get(index + 1).map_or(KIELI.len(), |(next, _)| *next);
        let title = KIELI[*start + 3..*body_start].trim().to_string();
        found.push(Section {
            slug: slug(&title),
            title,
            body: &KIELI[*body_start..end],
        });
    }
    (intro, found)
}

pub fn slug(title: &str) -> String {
    let mut result = String::new();
    for c in title.to_lowercase().chars() {
        let c = match c {
            'ä' | 'å' => 'a',
            'ö' => 'o',
            c => c,
        };
        if c.is_ascii_alphanumeric() {
            result.push(c);
        } else if !result.ends_with('-') && !result.is_empty() {
            result.push('-');
        }
    }
    result.trim_end_matches('-').to_string()
}

pub fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            c => escaped.push(c),
        }
    }
    escaped
}

fn link_target(destination: &str) -> String {
    if destination.starts_with("http:")
        || destination.starts_with("https:")
        || destination.starts_with("mailto:")
    {
        return destination.to_string();
    }
    if destination.starts_with('#') {
        return format!("/{destination}");
    }
    let (path, anchor) = destination
        .split_once('#')
        .map_or((destination, ""), |(path, anchor)| (path, anchor));
    let path = path.trim_start_matches("./").trim_end_matches('/');
    if path == "KIELI.md" {
        let (_, sections) = sections();
        let wanted = slug(anchor);
        let by_heading = sections.iter().find(|section| {
            !wanted.is_empty()
                && (section.slug == wanted
                    || section
                        .body
                        .lines()
                        .filter_map(|line| line.strip_prefix("### "))
                        .any(|heading| slug(heading) == wanted))
        });
        return match by_heading {
            Some(section) => format!("/#/kieli/{}", section.slug),
            None => "/#/kieli".to_string(),
        };
    }
    if path == "MUUTOKSET.md" {
        return "/#/muutokset".to_string();
    }
    let example = path
        .strip_prefix("esimerkit/")
        .unwrap_or(path)
        .strip_suffix(".cpp")
        .and_then(|name| EXAMPLES.iter().find(|example| example.slug == name));
    if let Some(example) = example {
        return format!("/#/esimerkit/{}", example.slug);
    }
    if path == "esimerkit" {
        return "/#/esimerkit".to_string();
    }
    let kind = if path.contains('.') || path == "LICENSE" {
        "blob"
    } else {
        "tree"
    };
    format!("{GITHUB}/{kind}/master/{path}")
}

pub fn highlight(code: &str) -> String {
    let chars: Vec<char> = code.chars().collect();
    let mut html = String::with_capacity(code.len() * 2);
    let mut i = 0;
    let text = |from: usize, to: usize| escape(&chars[from..to].iter().collect::<String>());
    while i < chars.len() {
        let c = chars[i];
        let start = i;
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            html.push_str(&format!(
                "<span class=\"k-kommentti\">{}</span>",
                text(start, i)
            ));
        } else if c == '"' {
            i += 1;
            while i < chars.len() && chars[i] != '"' && chars[i] != '\n' {
                i += if chars[i] == '\\' { 2 } else { 1 };
            }
            i = (i + 1).min(chars.len());
            html.push_str(&format!(
                "<span class=\"k-teksti\">{}</span>",
                text(start, i)
            ));
        } else if c == '#' {
            while i < chars.len() && !chars[i].is_whitespace() {
                i += 1;
            }
            html.push_str(&format!(
                "<span class=\"k-kommentti\">{}</span>",
                text(start, i)
            ));
        } else if c.is_ascii_alphabetic() || c == '_' {
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            if STATEMENT_WORDS.contains(&word.as_str()) {
                html.push_str(&format!("<span class=\"k-kasky\">{word}</span>"));
            } else if VALUE_WORDS.contains(&word.as_str()) {
                html.push_str(&format!("<span class=\"k-arvo\">{word}</span>"));
            } else {
                html.push_str(&escape(&word));
            }
        } else if c.is_ascii_digit()
            || (c == '-' && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit()))
        {
            i += 1;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            html.push_str(&format!("<span class=\"k-luku\">{}</span>", text(start, i)));
        } else {
            i += 1;
            html.push_str(&text(start, i));
        }
    }
    html
}

fn speaks_spedescript(code: &str) -> bool {
    code.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .any(|word| STATEMENT_WORDS.contains(&word) && word != "olla")
}

pub fn runner(source: &str, input: &str) -> String {
    let source = source.trim_end();
    let rows = source.lines().count().clamp(4, 32);
    let hears = source.contains("kuulemma");
    let input_box = if hears {
        format!(
            "<label class=\"ajo-otsake\">Syöte, jonka ohjelma kuulemma kuulee\
             <textarea class=\"ajo-syote\" rows=\"{}\" spellcheck=\"false\">{}</textarea></label>",
            input.lines().count().clamp(2, 6),
            escape(input.trim_end())
        )
    } else {
        String::new()
    };
    format!(
        "<div class=\"ajo\">\
         <label class=\"ajo-otsake\">Ohjelma\
         <textarea class=\"ajo-ohjelma\" rows=\"{rows}\" spellcheck=\"false\" autocapitalize=\"off\" autocomplete=\"off\">{}</textarea></label>\
         {input_box}\
         <div class=\"ajo-napit\"><button type=\"button\" data-aja>Aja</button>\
         <span class=\"ajo-vihje\">Ctrl+Enter</span>\
         <span class=\"ajo-tila\" role=\"status\"></span></div>\
         <pre class=\"ajo-tulos\" aria-label=\"Tulos\" hidden></pre>\
         </div>",
        escape(source)
    )
}

pub fn markdown(text: &str) -> String {
    let mut events: Vec<Event> = Vec::new();
    let mut code: Option<(String, String)> = None;
    for event in Parser::new_ext(text, Options::ENABLE_TABLES) {
        match event {
            Event::Start(Tag::CodeBlock(kind)) => {
                let language = match kind {
                    CodeBlockKind::Fenced(language) => language.to_string(),
                    CodeBlockKind::Indented => String::new(),
                };
                code = Some((language, String::new()));
            }
            Event::Text(piece) if code.is_some() => {
                if let Some((_, collected)) = &mut code {
                    collected.push_str(&piece);
                }
            }
            Event::End(TagEnd::CodeBlock) => {
                let (language, collected) = code.take().unwrap_or_default();
                let block = if language.is_empty() && collected.trim_start().starts_with(INCLUDE) {
                    runner(&collected, DEFAULT_INPUT)
                } else if language.is_empty() && speaks_spedescript(&collected) {
                    format!("<pre><code>{}</code></pre>", highlight(&collected))
                } else {
                    format!("<pre><code>{}</code></pre>", escape(&collected))
                };
                events.push(Event::Html(CowStr::from(block)));
            }
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                id,
            }) => events.push(Event::Start(Tag::Link {
                link_type,
                dest_url: CowStr::from(link_target(&dest_url)),
                title,
                id,
            })),
            Event::Start(Tag::Table(alignments)) => {
                events.push(Event::Html(CowStr::from("<div class=\"taulukko\">")));
                events.push(Event::Start(Tag::Table(alignments)));
            }
            Event::End(TagEnd::Table) => {
                events.push(Event::End(TagEnd::Table));
                events.push(Event::Html(CowStr::from("</div>")));
            }
            other => events.push(other),
        }
    }
    let mut rendered = String::new();
    html::push_html(&mut rendered, events.into_iter());
    rendered
}

fn shell(route: &str, sidebar: Option<String>, content: &str) -> String {
    let top = route
        .trim_start_matches('/')
        .split('/')
        .next()
        .unwrap_or_default();
    let mut navigation = String::new();
    for (target, label) in NAVIGATION {
        let current = target.trim_start_matches('/') == top;
        let address = if *target == GAME {
            format!("{GAME}/")
        } else if target.starts_with('/') {
            format!("/#{target}")
        } else {
            (*target).to_string()
        };
        navigation.push_str(&format!(
            "<a href=\"{address}\"{}>{label}</a>",
            if current {
                " aria-current=\"page\""
            } else {
                ""
            }
        ));
    }
    let (layout, sidebar) = match sidebar {
        Some(sidebar) => (
            "runko kaksi",
            format!("<aside class=\"sivupalkki\">{sidebar}</aside>"),
        ),
        None => ("runko", String::new()),
    };
    format!(
        "<header class=\"yla\"><div class=\"yla-sisus\">\
         <a class=\"logo\" href=\"/#/\" aria-label=\"SpedeScript, etusivu\"><span class=\"logo-spede\">Spede</span><span class=\"logo-script\">Script</span></a>\
         <nav aria-label=\"Päävalikko\">{navigation}</nav>\
         </div></header>\
         <div class=\"{layout}\">{sidebar}<main id=\"sisalto\" tabindex=\"-1\">{content}</main></div>\
         <footer class=\"ala\"><p>Tämä sivu on yksi WebAssembly-tiedosto. Sisältö, reititys ja tulkki ovat samassa paketissa, \
         joten vastuu sivun toiminnasta on selaimella.</p>\
         <p><a href=\"{GITHUB}\">github.com/janit/spedescript</a> · \
         <a href=\"{GITHUB}/blob/master/LICENSE\">Savolainen softalisenssi (SSL)</a></p></footer>"
    )
}

fn home() -> Page {
    let example = &EXAMPLES[0];
    let content = format!(
        "<section class=\"hero\">\
         <p class=\"hero-yla\">Ohjelmointikieli Savosta, versio 2.0</p>\
         <h1 class=\"hero-otsikko\"><span class=\"piilo\">SpedeScript</span>\
         <span class=\"hero-kyltti\" aria-hidden=\"true\">Spede</span>\
         <span class=\"hero-palikat\" aria-hidden=\"true\"><span>S</span><span>c</span><span>r</span><span>i</span><span>p</span><span>t</span></span></h1>\
         <span class=\"hero-merkki\" aria-hidden=\"true\">2.0</span>\
         <p class=\"hero-lupaus\">Ensimmäinen ohjelmointikieli, jossa koodin oikeellisuus ei ole ohjelmoijan vaan kääntäjän vastuulla.</p>\
         <p class=\"hero-napit\"><a class=\"nappi\" href=\"/#/kokeile\">Kokeile selaimessa</a>\
         <a class=\"nappi toinen\" href=\"/#/kieli\">Lue kielen kuvaus</a></p>\
         </section>\
         <h2>Suattaapi olla Uuno, vuan suattaapi olla Tuurakii</h2>\
         <p>Tämä on koko alkuperäinen SpedeScript-ohjelma. Vaihda <code>x</code>:n arvoksi 1 tai 7 ja paina Aja.</p>\
         {}{}",
        runner(example.source, example.input),
        markdown(ETUSIVU)
    );
    Page {
        title: "SpedeScript".to_string(),
        html: shell("/", None, &content),
        found: true,
    }
}

fn article(route: &str, title: &str, lead: &str, body: &str) -> Page {
    let lead = if lead.is_empty() {
        String::new()
    } else {
        format!("<p class=\"ingressi\">{lead}</p>")
    };
    Page {
        title: format!("{title} – SpedeScript"),
        html: shell(
            route,
            None,
            &format!("<h1>{}</h1>{lead}{body}", escape(title)),
        ),
        found: true,
    }
}

fn playground() -> Page {
    let mut links = String::new();
    for example in EXAMPLES {
        links.push_str(&format!(
            "<li><a href=\"/#/esimerkit/{}\">{}</a> {}</li>",
            example.slug,
            example.title,
            escape(example.summary)
        ));
    }
    let starter = "#include \"spedescriptlib.hpp\"\n\n\
        suottaapi kertoja olla_vuan (3)\n\
        suattaapi nimi olla_vuan (kuulemma)\n\n\
        suottaapi olla\n\
        \x20 aina_vuan (kertoja)\n\
        \x20   tokasta (ynnee (ynnee (\"Terve, \", nimi), \"!\\n\"))\n\
        \x20   kertoja olla_vuan (vahentee (kertoja, 1))\n\
        \x20 eheheh\n\
        \x20 nimittain (pituus (nimi))\n\
        \x20   suattaapi_olla_etta (0)\n\
        \x20     voe_rahma\n\
        \x20   vuan_suattaapi_olla\n\
        \x20     helvata (\"eheheh\")\n\
        \x20 eheheh\n\
        eheheh\n";
    let body = format!(
        "{}<h2>Valmiita ohjelmia</h2><ul class=\"luettelo\">{links}</ul>\
         <p>Sanat ja säännöt ovat <a href=\"/#/kieli\">kielen kuvauksessa</a>.</p>",
        runner(starter, DEFAULT_INPUT)
    );
    article(
        "/kokeile",
        "Kokeile",
        "Kirjoita ohjelma ja paina Aja. Tulkki pyörii selaimessasi, joten mitään ei lähde minnekään.",
        &body,
    )
}

fn game() -> Page {
    let colours = [
        ("1", "punainen"),
        ("2", "keltainen"),
        ("3", "vihreä"),
        ("4", "sininen"),
    ];
    let mut buttons = String::new();
    for (number, colour) in colours {
        buttons.push_str(&format!(
            "<button type=\"button\" class=\"peli-nappi vari-{number}\" data-nappi=\"{number}\" \
             aria-label=\"Nappi {number}, {colour}\"><span class=\"tolppa\" aria-hidden=\"true\">\
             <i></i><i></i><i></i><i></i><i></i><i></i><b>{number}</b></span></button>"
        ));
    }
    let body = format!(
        "<div class=\"peli\" data-peli>\
         <div class=\"peli-yla\">\
         <a class=\"logo peli-poistu\" href=\"/#/\" aria-label=\"SpedeScript, etusivulle\"><span class=\"logo-spede\">Spede</span><span class=\"logo-script\">Script</span></a>\
         <div class=\"peli-taulu\">\
         <p><span class=\"peli-otsake\">Pisteet</span><output class=\"peli-pisteet\">0</output></p>\
         <p><span class=\"peli-otsake\">Ennätys</span><output class=\"peli-ennatys\">0</output></p>\
         </div>\
         <button type=\"button\" class=\"peli-pikku peli-sulje\" data-peli-sulje>Säännöt</button>\
         </div>\
         <div class=\"peli-lava\"><div class=\"peli-napit\">{buttons}</div></div>\
         <p class=\"peli-tila\" role=\"status\">Paina Aloita. Valot syttyvät yksi kerrallaan, ja napit painetaan samassa järjestyksessä.</p>\
         <p class=\"peli-tuomio\" role=\"status\"></p>\
         <div class=\"peli-ohjaus\"><button type=\"button\" class=\"nappi\" data-peli-alku>Aloita</button>\
         <label class=\"peli-aani\"><input type=\"checkbox\" data-peli-aani checked> Äänet</label></div>\
         </div>\
         <h2>Säännöt</h2>\
         <ul class=\"luettelo\">\
         <li>Paina nappeja siinä järjestyksessä, jossa valot syttyivät. Saat olla jäljessä, kunhan järjestys pitää.</li>\
         <li>Väärä nappi lopettaa pelin. Samoin käy, jos painamatta on yli kymmenen valoa.</li>\
         <li>Valot syttyvät koko ajan vikkelämmin. Sama valo ei syty kahdesti peräkkäin.</li>\
         <li>Näppäimistöllä napit ovat <kbd>1</kbd>, <kbd>2</kbd>, <kbd>3</kbd> ja <kbd>4</kbd> tai <kbd>D</kbd>, <kbd>F</kbd>, <kbd>J</kbd> ja <kbd>K</kbd>. Välilyönti aloittaa.</li>\
         </ul>\
         <h2>Peli on SpedeScriptiä</h2>\
         <p>Pelin säännöt ovat alla oleva ohjelma. SpedeScriptissä ei ole kelloa, joten selain pitää aikaa ja sytyttää lamput, \
         ja ohjelma ajetaan kerran jokaista tapahtumaa kohti: kun peli alkaa, kun on uuden valon aika ja kun painat nappia. \
         Pelin tila kulkee ohjelmalle <code>kuulemma</code>-sanalla ja takaisin <code>tokasta</code>-sanalla.</p>\
         <p>Ohjelmaa saa muuttaa, ja peli muuttuu saman tien. Kokeile vaihtaa aloitusviive 650 pienemmäksi tai tuomiot mieleisiksi. \
         Sama ohjelma on <a href=\"/#/esimerkit/vikkelyyskoe\">esimerkeissä</a>, jossa sitä voi ajaa tapahtuma kerrallaan.</p>\
         <label class=\"ajo-otsake peli-lahde\">Pelin ohjelma\
         <textarea class=\"peli-ohjelma\" rows=\"28\" spellcheck=\"false\" autocapitalize=\"off\">{}</textarea></label>",
        escape(VIKKELYYSKOE.trim_end())
    );
    article(
        GAME,
        "Vikkelyyskoe",
        "Reaktiopeli television visailujen hengessä. Säännöt on kirjoitettu SpedeScriptillä.",
        &body,
    )
}

fn example_list() -> Page {
    let mut cards = String::new();
    let (featured, rest): (Vec<_>, Vec<_>) =
        EXAMPLES.iter().partition(|example| example.slug == "aivopieru");
    for example in featured.into_iter().chain(rest) {
        let class_attr = if example.slug == "aivopieru" {
            " class=\"laaja\""
        } else {
            ""
        };
        cards.push_str(&format!(
            "<li{class_attr}><a href=\"/#/esimerkit/{}\">{}</a><span>{}</span></li>",
            example.slug,
            example.title,
            escape(example.summary)
        ));
    }
    article(
        "/esimerkit",
        "Esimerkit",
        "Jokaisen ohjelman voi avata, muokata ja ajaa. Samat ohjelmat ajetaan testeissä sekä tulkilla että C++-kääntäjällä.",
        &format!("<ul class=\"kortit\">{cards}</ul>"),
    )
}

fn example_page(example: &Example) -> Page {
    let index = EXAMPLES
        .iter()
        .position(|other| other.slug == example.slug)
        .unwrap_or(0);
    let neighbour = |offset: isize, label: &str| {
        index
            .checked_add_signed(offset)
            .and_then(|i| EXAMPLES.get(i))
            .map_or(String::new(), |other| {
                format!(
                    "<a href=\"/#/esimerkit/{}\">{label}: {}</a>",
                    other.slug, other.title
                )
            })
    };
    let body = format!(
        "{}<nav class=\"selaus\" aria-label=\"Muut esimerkit\">{}{}</nav>\
         <p><a href=\"{GITHUB}/blob/master/{}\">Lähdekoodi GitHubissa</a> · <a href=\"/#/esimerkit\">Kaikki esimerkit</a></p>",
        runner(example.source, example.input),
        neighbour(-1, "Edellinen"),
        neighbour(1, "Seuraava"),
        if example.slug == "test" {
            "test.cpp".to_string()
        } else {
            format!("esimerkit/{}.cpp", example.slug)
        }
    );
    article(
        &format!("/esimerkit/{}", example.slug),
        example.title,
        &escape(example.summary),
        &body,
    )
}

fn reference(route: &str, current: Option<&str>) -> Option<Page> {
    let (intro, sections) = sections();
    let mut sidebar = String::from("<nav aria-label=\"Kielen kuvaus\"><p>Kielen kuvaus</p><ol>");
    sidebar.push_str(&format!(
        "<li><a href=\"/#/kieli\"{}>Johdanto</a></li>",
        if current.is_none() {
            " aria-current=\"page\""
        } else {
            ""
        }
    ));
    for section in &sections {
        let name = section
            .title
            .split_once(". ")
            .map_or(section.title.as_str(), |(_, name)| name);
        sidebar.push_str(&format!(
            "<li><a href=\"/#/kieli/{}\"{}>{}</a></li>",
            section.slug,
            if current == Some(section.slug.as_str()) {
                " aria-current=\"page\""
            } else {
                ""
            },
            escape(name)
        ));
    }
    sidebar.push_str("</ol></nav>");
    let (title, content) = match current {
        None => {
            let mut list = String::new();
            for section in &sections {
                list.push_str(&format!(
                    "<li><a href=\"/#/kieli/{}\">{}</a></li>",
                    section.slug,
                    escape(&section.title)
                ));
            }
            (
                "Kielen kuvaus".to_string(),
                format!(
                    "<h1>SpedeScript 2.0: kielen kuvaus</h1>{}<ul class=\"luettelo\">{list}</ul>",
                    markdown(intro)
                ),
            )
        }
        Some(wanted) => {
            let index = sections.iter().position(|section| section.slug == wanted)?;
            let section = &sections[index];
            let neighbour = |offset: isize, label: &str| {
                index
                    .checked_add_signed(offset)
                    .and_then(|i| sections.get(i))
                    .map_or(String::new(), |other| {
                        format!(
                            "<a href=\"/#/kieli/{}\">{label}: {}</a>",
                            other.slug,
                            escape(&other.title)
                        )
                    })
            };
            (
                section.title.clone(),
                format!(
                    "<h1>{}</h1>{}<nav class=\"selaus\" aria-label=\"Muut luvut\">{}{}</nav>",
                    escape(&section.title),
                    markdown(section.body),
                    neighbour(-1, "Edellinen"),
                    neighbour(1, "Seuraava")
                ),
            )
        }
    };
    Some(Page {
        title: format!("{title} – SpedeScript"),
        html: shell(route, Some(sidebar), &content),
        found: true,
    })
}

fn changelog() -> Page {
    let body = MUUTOKSET.split_once('\n').map_or("", |(_, rest)| rest);
    article("/muutokset", "Muutokset", "", &markdown(body))
}

fn not_found(route: &str) -> Page {
    let content = format!(
        "<h1>Voe rähmä</h1><p class=\"ingressi\">Sivua <code>{}</code> ei oo olemassakaan. Suattaapi olla, että se on joskus ollu, vuan suattaapi olla ettei.</p>\
         <p><a class=\"nappi\" href=\"/#/\">Takasin etusivulle</a></p>",
        escape(route)
    );
    Page {
        title: "Voe rähmä – SpedeScript".to_string(),
        html: shell("", None, &content),
        found: false,
    }
}

pub fn page(route: &str) -> Page {
    let route = route.split(['?', '#']).next().unwrap_or_default();
    let trimmed = route.trim_matches('/');
    let parts: Vec<&str> = trimmed.split('/').filter(|part| !part.is_empty()).collect();
    let clean = format!("/{}", parts.join("/"));
    let found = match parts.as_slice() {
        [] => Some(home()),
        ["aloita"] => Some(article(
            &clean,
            "Aloita",
            "Kolme tapaa ajaa SpedeScriptiä, helpoimmasta alkaen.",
            &markdown(ALOITA),
        )),
        ["kokeile"] => Some(playground()),
        ["nopeustesti"] => Some(game()),
        ["esimerkit"] => Some(example_list()),
        ["esimerkit", name] => EXAMPLES
            .iter()
            .find(|example| example.slug == *name)
            .map(example_page),
        ["kieli"] => reference(&clean, None),
        ["kieli", name] => reference(&clean, Some(name)),
        ["muutokset"] => Some(changelog()),
        _ => None,
    };
    found.unwrap_or_else(|| not_found(&clean))
}

pub fn routes() -> Vec<String> {
    let mut all: Vec<String> = NAVIGATION
        .iter()
        .filter(|(route, _)| route.starts_with('/'))
        .map(|(route, _)| route.to_string())
        .collect();
    for example in EXAMPLES {
        all.push(format!("/esimerkit/{}", example.slug));
    }
    for section in sections().1 {
        all.push(format!("/kieli/{}", section.slug));
    }
    all
}

pub fn page_json(route: &str) -> String {
    let page = page(route);
    format!(
        "{{\"otsikko\":{},\"html\":{},\"loytyi\":{}}}",
        json_string(&page.title),
        json_string(&page.html),
        page.found
    )
}
