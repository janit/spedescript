use kotisivu::{page, routes};

fn between<'a>(text: &'a str, start: &str, end: &str) -> Vec<&'a str> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(start) {
        rest = &rest[at + start.len()..];
        let Some(stop) = rest.find(end) else { break };
        found.push(&rest[..stop]);
        rest = &rest[stop..];
    }
    found
}

fn unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&amp;", "&")
}

#[test]
fn every_route_renders_a_page() {
    let all = routes();
    assert!(all.len() > 20, "{all:?}");
    for route in &all {
        let page = page(route);
        assert!(page.found, "{route}");
        assert!(page.html.contains("<h1"), "{route}");
        assert!(page.title.contains("SpedeScript"), "{route}");
    }
}

#[test]
fn main_menu_ends_with_nopeustesti() {
    let html = page("/").html;
    let menu = between(&html, "<nav aria-label=\"Päävalikko\">", "</nav>")[0];
    assert!(menu.contains(">Nopeustesti</a>"));
    assert!(!menu.contains(">Peli</a>"));
    assert!(menu.trim_end().ends_with(">Nopeustesti</a>"));
    assert!(
        menu.find(">GitHub</a>").unwrap() < menu.find(">Nopeustesti</a>").unwrap()
    );
}

#[test]
fn aivopieru_is_the_first_wide_example_card() {
    let html = page("/esimerkit").html;
    let cards = between(&html, "<ul class=\"kortit\">", "</ul>")[0];
    assert!(cards.starts_with(
        "<li class=\"laaja\"><a href=\"/#/esimerkit/aivopieru\">"
    ));
}

#[test]
fn every_internal_link_leads_somewhere() {
    for route in routes() {
        for target in between(&page(&route).html, "href=\"/#", "\"") {
            assert!(
                page(target).found,
                "{route} linkkaa sivulle {target}, jota ei oo"
            );
        }
    }
}

#[test]
fn no_link_points_at_a_file_that_only_exists_in_the_repository() {
    for route in routes() {
        for target in between(&page(&route).html, "href=\"", "\"") {
            assert!(
                target.starts_with("/#/")
                    || target == "/nopeustesti/"
                    || target.starts_with("http"),
                "{route}: {target}"
            );
        }
    }
}

#[test]
fn every_program_with_a_run_button_runs() {
    let mut programs = 0;
    for route in routes() {
        let html = page(&route).html;
        for source in between(&html, "autocomplete=\"off\">", "</textarea>") {
            let source = unescape(source);
            let result = spedescript::run_source(
                &source,
                "Härski Hartikainen\nHartikainen\n",
                Some(5_000_000),
            );
            let finished = result.unwrap_or_else(|error| panic!("{route}: {error}"));
            assert!(finished.is_ok(), "{route}");
            programs += 1;
        }
    }
    assert!(programs >= 12, "{programs}");
}

#[test]
fn the_reference_is_split_into_its_chapters() {
    let chapter = page("/kieli/4-lauseet");
    assert!(chapter.html.contains("helvata"));
    assert!(chapter
        .html
        .contains("href=\"/#/kieli/3-tyypit-ja-muuttujat\""));
    assert!(chapter.html.contains("href=\"/#/kieli/5-lausekkeet\""));
    assert!(page("/kieli/11-turing-taydellisyys")
        .html
        .contains("href=\"/#/esimerkit/aivopieru\""));
    assert!(page("/muutokset").html.contains("href=\"/#/kieli\""));
}

#[test]
fn unknown_pages_are_a_voe_rahma() {
    for route in [
        "/eioo",
        "/kieli/eioo",
        "/esimerkit/eioo",
        "/kieli/4-lauseet/lisaa",
    ] {
        let page = page(route);
        assert!(!page.found, "{route}");
        assert!(page.html.contains("Voe rähmä"));
    }
    assert!(page("/<script>").html.contains("&lt;script&gt;"));
    assert!(page("").found);
    assert!(page("/kieli/").found);
}

#[test]
fn spedescript_code_is_highlighted_and_other_code_is_left_alone() {
    let chapter = page("/kieli/4-lauseet").html;
    assert!(chapter.contains("<span class=\"k-kasky\">nimittain</span>"));
    let start = page("/aloita").html;
    assert!(start.contains("cargo build --release"));
    assert!(!start.contains("<span class=\"k-luku\">11</span>"));
}

fn turn(event: &str, state: &[(String, String)]) -> Vec<(String, String)> {
    let value = |key: &str| {
        state
            .iter()
            .find(|(name, _)| name == key)
            .map_or(String::new(), |(_, value)| value.clone())
    };
    let input = format!(
        "{event}\n{}\n{}\n{}\n{}\n",
        value("jono"),
        value("pisteet"),
        value("viive"),
        value("edellinen")
    );
    let page = page("/nopeustesti").html;
    let source = unescape(between(&page, "autocapitalize=\"off\">", "</textarea>")[0]);
    let (output, code) = spedescript::run_source(&source, &input, Some(100_000))
        .unwrap()
        .unwrap();
    assert_eq!(code, 0);
    output
        .lines()
        .map(|line| {
            let (key, value) = line.split_once(' ').unwrap_or((line, ""));
            (key.to_string(), value.to_string())
        })
        .collect()
}

fn field(state: &[(String, String)], key: &str) -> String {
    state
        .iter()
        .find(|(name, _)| name == key)
        .map_or(String::new(), |(_, value)| value.clone())
}

#[test]
fn the_game_on_the_page_can_be_played_and_lost() {
    let mut state = turn("0", &[]);
    assert_eq!(field(&state, "viive"), "650");
    let mut previous = String::new();
    for round in 1..=40 {
        state = turn("5", &state);
        let lamp = field(&state, "valo");
        assert!(["1", "2", "3", "4"].contains(&lamp.as_str()), "{lamp}");
        assert_ne!(lamp, previous);
        assert_eq!(field(&state, "jono"), lamp);
        state = turn(&lamp, &state);
        assert_eq!(field(&state, "pisteet"), round.to_string());
        assert_eq!(field(&state, "jono"), "");
        assert_eq!(field(&state, "ohi"), "0");
        previous = lamp;
    }
    assert!(field(&state, "viive").parse::<u32>().unwrap() < 400);
    state = turn("5", &state);
    let wrong = if field(&state, "valo") == "1" {
        "2"
    } else {
        "1"
    };
    state = turn(wrong, &state);
    assert_eq!(field(&state, "ohi"), "1");
    assert_eq!(field(&state, "pisteet"), "40");
    assert!(field(&state, "tuomio").contains("Sörsselssön"));
}

#[test]
fn falling_too_far_behind_ends_the_game() {
    let mut state = turn("0", &[]);
    for _ in 0..10 {
        state = turn("5", &state);
        assert_eq!(field(&state, "ohi"), "0");
    }
    state = turn("5", &state);
    assert_eq!(field(&state, "ohi"), "1");
    assert!(field(&state, "syy").contains("jäläkeen"));
}
