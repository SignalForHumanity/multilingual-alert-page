use super::*;

fn full() -> Fields {
    Fields {
        agency: "Clark County EM".into(),
        location: "Riverside and Elm Park".into(),
        time: "9:45 PM".into(),
        url: "https://ex.gov/a1".into(),
    }
}

fn all_langs() -> Vec<usize> {
    (0..LANGS.len()).collect()
}

#[test]
fn has_18_templates_and_15_languages() {
    assert_eq!(TEMPLATES.len(), 18);
    assert_eq!(LANGS.len(), 15);
    assert_eq!(LANGS[0].code, "en");
    let mut ids: Vec<&str> = TEMPLATES.iter().map(|t| t.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 18);
}

#[test]
fn every_text_matches_the_extracted_fcc_data() {
    let json = include_str!("../data/fcc-templates.json");
    for t in &TEMPLATES {
        assert!(t.asl_url.starts_with("https://youtu.be/"));
        for (i, text) in t.texts.iter().enumerate() {
            assert!(text.len() > 40, "{} {}", t.id, LANGS[i].code);
            assert!(
                json.contains(&json_str(text)),
                "{} {} not in source data",
                t.id,
                LANGS[i].code
            );
        }
    }
}

#[test]
fn english_texts_are_the_fcc_wording() {
    let t = template("tornado-warning").unwrap();
    assert!(t.texts[0].starts_with(
        "[SENDING AGENCY]: A TORNADO WARNING is in effect for [LOCATION] until [TIME]."
    ));
    let e = template("earthquake-warning").unwrap();
    assert_eq!(
        e.texts[0],
        "EARTHQUAKE DETECTED! Drop, Cover, Hold On. Protect Yourself. [SENDING AGENCY] [URL]"
    );
}

#[test]
fn filling_leaves_no_placeholder_anywhere() {
    let f = full();
    for t in &TEMPLATES {
        let a = build(t, &f, &all_langs());
        assert_eq!(a.texts.len(), 15);
        for (i, s) in &a.texts {
            for fld in Field::ALL {
                assert!(
                    !s.contains(fld.placeholder()),
                    "{} {} still has {}",
                    t.id,
                    LANGS[*i].code,
                    fld.placeholder()
                );
            }
        }
        let html = render_page(&a, &f, "");
        assert!(!html.contains("[SENDING AGENCY]") && !html.contains("[LOCATION]"));
        assert!(!html.contains("[TIME]") && !html.contains("[URL]"));
    }
}

#[test]
fn blank_url_is_removed_cleanly() {
    let mut f = full();
    f.url.clear();
    let t = template("snow-squall-warning").unwrap();
    let s = fill(t.texts[0], &f);
    assert!(s.ends_with("heavy snow."), "{s}");
    assert!(!s.contains("  "));
}

#[test]
fn blank_required_field_is_visible_and_warned() {
    let mut f = full();
    f.time.clear();
    let t = template("tornado-warning").unwrap();
    let a = build(t, &f, &[]);
    assert!(a.english_wea.contains("[TIME]"));
    assert!(a.warnings.iter().any(|w| w.contains("time is blank")));
}

#[test]
fn english_always_first_and_selection_respected() {
    let t = template("fire-warning").unwrap();
    let es = lang_index("es").unwrap();
    let ar = lang_index("ar").unwrap();
    let a = build(t, &full(), &[ar, es, ar, 99]);
    let codes: Vec<&str> = a.texts.iter().map(|(i, _)| LANGS[*i].code).collect();
    assert_eq!(codes, ["en", "ar", "es"]);
}

#[test]
fn source_quirks_are_reported() {
    let t = template("tornado-warning").unwrap();
    let a = build(t, &full(), &all_langs());
    assert!(a.warnings.iter().any(|w| w.contains("EMERGENCIA")));
    // German hazmat text has no location or time field.
    let h = template("hazardous-materials-warning").unwrap();
    let a = build(h, &full(), &[lang_index("de").unwrap()]);
    assert!(a
        .warnings
        .iter()
        .any(|w| w.contains("German") && w.contains("location")));
    // Arabic 911 outage text uses [TIME] though English does not.
    let o = template("911-outage-alert").unwrap();
    let mut f = full();
    f.time.clear();
    let a = build(o, &f, &[lang_index("ar").unwrap()]);
    assert!(a.warnings.iter().any(|w| w.contains("also uses the time")));
    assert!(a.warnings.iter().any(|w| w.contains("time is blank")));
    // Without Arabic or Tagalog nothing about time.
    let a = build(o, &f, &[lang_index("fr").unwrap()]);
    assert!(!a.warnings.iter().any(|w| w.contains("time")));
}

#[test]
fn wea_length_and_charset_checks() {
    let t = template("tornado-warning").unwrap();
    let a = build(t, &full(), &[]);
    assert_eq!(a.wea_chars, a.english_wea.chars().count());
    assert!(a.wea_chars > 300 && a.wea_chars <= 360, "{}", a.wea_chars);
    let mut f = full();
    f.location = "Peñasco and a very long list of neighborhoods ".repeat(3);
    let a = build(t, &f, &[]);
    assert!(a.warnings.iter().any(|w| w.contains("over the 360")));
    assert!(a.warnings.iter().any(|w| w.contains('ñ')));
    assert_eq!(non_wea_chars("plain ASCII: ok!"), Vec::<char>::new());
}

#[test]
fn page_is_escaped_rtl_aware_and_self_contained() {
    let mut f = full();
    f.agency = "<script>alert(1)</script> & Co".into();
    let t = template("flash-flood-warning").unwrap();
    let a = build(t, &f, &all_langs());
    let html = render_page(&a, &f, "Dec 1, 2026 6:00 PM");
    assert!(!html.contains("<script"));
    assert!(html.contains("&lt;script&gt;"));
    assert!(html.contains("<section id=\"ar\" lang=\"ar\" dir=\"rtl\">"));
    assert!(html.contains("<section id=\"zh-Hant\" lang=\"zh-Hant\" dir=\"ltr\">"));
    assert!(html.contains("<a href=\"https://ex.gov/a1\">https://ex.gov/a1</a>"));
    assert!(html.contains("Updated: Dec 1, 2026 6:00 PM"));
    assert!(html.contains(t.asl_url));
    // No external resources other than the alert's own links.
    assert!(!html.contains("src="));
    assert!(!html.contains("<link"));
}

#[test]
fn linkify_trims_trailing_punctuation() {
    assert_eq!(
        linkify("see https://a.gov/x. now"),
        "see <a href=\"https://a.gov/x\">https://a.gov/x</a>. now"
    );
    assert_eq!(linkify("no links"), "no links");
}

#[test]
fn json_outputs() {
    let c = catalog_json();
    assert!(c.starts_with("{\"templates\":["));
    assert!(c.contains("\"id\":\"boil-water-advisory\""));
    let j = generate_json("test-alert", &full(), "es,vi", "").unwrap();
    assert!(j.contains("\"code\":\"vi\""));
    assert!(generate_json("nope", &full(), "", "").is_err());
    assert_eq!(json_str("a\"b\\\n"), "\"a\\\"b\\\\\\n\"");
}

#[test]
fn plain_text_lists_every_language() {
    let t = template("hurricane-warning").unwrap();
    let a = build(t, &full(), &all_langs());
    let p = render_text(&a);
    for l in &LANGS {
        assert!(p.contains(l.native_name));
    }
}

#[test]
fn blank_url_leaves_no_space_before_punctuation() {
    // German Tornado Emergency, Flash Flood Warning and Storm Surge Warning
    // put the URL before the final period: "... Medien [URL]."
    let mut f = full();
    f.url.clear();
    for t in &TEMPLATES {
        for (i, text) in t.texts.iter().enumerate() {
            let s = fill(text, &f);
            assert!(
                !s.contains(" .") && !s.contains("\u{a0}."),
                "{} {}: {s}",
                t.id,
                LANGS[i].code
            );
        }
    }
}

#[test]
fn scheme_less_url_is_a_link_on_the_page() {
    // Originators often type short links without https:// to save WEA characters.
    let mut f = full();
    f.url = "bit.ly/cc-a1".into();
    let t = template("tornado-warning").unwrap();
    let a = build(t, &f, &all_langs());
    let html = render_page(&a, &f, "");
    assert!(
        html.contains("<a href=\"https://bit.ly/cc-a1\">bit.ly/cc-a1</a>"),
        "{html}"
    );
}

#[test]
fn translation_missing_a_field_shows_the_english_text_too() {
    // The FCC's German hazmat text has no location or time; German readers
    // must still be able to see where and when.
    let f = full();
    let t = template("hazardous-materials-warning").unwrap();
    let de = lang_index("de").unwrap();
    let a = build(t, &f, &[de]);
    let html = render_page(&a, &f, "");
    let sec = html.split("<section id=\"de\"").nth(1).unwrap();
    let sec = &sec[..sec.find("</section>").unwrap()];
    assert!(sec.contains("Riverside and Elm Park"), "{sec}");
    assert!(sec.contains("9:45 PM"), "{sec}");
    // A complete translation does not repeat the English.
    let es = lang_index("es").unwrap();
    let a = build(t, &f, &[es]);
    let html = render_page(&a, &f, "");
    let sec = html.split("<section id=\"es\"").nth(1).unwrap();
    let sec = &sec[..sec.find("</section>").unwrap()];
    assert!(!sec.contains("HAZARDOUS MATERIALS"), "{sec}");
}
