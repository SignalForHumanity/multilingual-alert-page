//! Fill the FCC's multilingual Wireless Emergency Alert templates and build
//! the translated alert web page that an English WEA message links to.
//!
//! All logic is plain Rust; `wasm.rs` is a thin browser binding.

mod templates;
#[cfg(target_arch = "wasm32")]
mod wasm;

pub use templates::{LANGS, TEMPLATES};

/// A language the FCC translated the templates into.
#[derive(Debug, Clone, Copy)]
pub struct Lang {
    /// BCP 47 tag used for the HTML `lang` attribute.
    pub code: &'static str,
    pub english_name: &'static str,
    pub native_name: &'static str,
    /// Right-to-left script.
    pub rtl: bool,
}

/// One FCC template, with its text in every language of [`LANGS`] (same order).
#[derive(Debug, Clone, Copy)]
pub struct Template {
    pub id: &'static str,
    pub name: &'static str,
    /// The FCC's American Sign Language video for this template.
    pub asl_url: &'static str,
    pub texts: [&'static str; 15],
}

/// The four fillable fields the FCC defines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Agency,
    Location,
    Time,
    Url,
}

impl Field {
    pub const ALL: [Field; 4] = [Field::Agency, Field::Location, Field::Time, Field::Url];

    pub fn placeholder(self) -> &'static str {
        match self {
            Field::Agency => "[SENDING AGENCY]",
            Field::Location => "[LOCATION]",
            Field::Time => "[TIME]",
            Field::Url => "[URL]",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Field::Agency => "sending agency",
            Field::Location => "location",
            Field::Time => "time",
            Field::Url => "URL",
        }
    }
}

/// What the alert originator types in. Bracketed fields stay in English,
/// as the FCC guidance says.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Fields {
    pub agency: String,
    pub location: String,
    pub time: String,
    pub url: String,
}

impl Fields {
    fn get(&self, f: Field) -> &str {
        match f {
            Field::Agency => self.agency.trim(),
            Field::Location => self.location.trim(),
            Field::Time => self.time.trim(),
            Field::Url => self.url.trim(),
        }
    }
}

/// Find a template by id.
pub fn template(id: &str) -> Option<&'static Template> {
    TEMPLATES.iter().find(|t| t.id == id)
}

/// Find a language by code.
pub fn lang_index(code: &str) -> Option<usize> {
    LANGS.iter().position(|l| l.code == code)
}

/// Fields that appear in a single text.
pub fn fields_in(text: &str) -> Vec<Field> {
    Field::ALL
        .into_iter()
        .filter(|f| text.contains(f.placeholder()))
        .collect()
}

/// Fill one template text. The optional URL is removed cleanly when blank;
/// other blank fields are left as visible brackets so a missing value is
/// never silently hidden.
pub fn fill(text: &str, fields: &Fields) -> String {
    let mut out = text.to_string();
    for f in Field::ALL {
        let v = fields.get(f);
        if v.is_empty() {
            if f == Field::Url {
                // Drop the separating space too, so "Medien [URL]." does not
                // become "Medien ." (German) and no stray NBSP remains.
                out = out
                    .replace(" [URL]", "")
                    .replace("\u{a0}[URL]", "")
                    .replace(f.placeholder(), "");
            }
        } else {
            out = out.replace(f.placeholder(), v);
        }
    }
    tidy(&out)
}

fn tidy(s: &str) -> String {
    // Collapse runs of spaces left by the source layout or a removed URL.
    let mut out = String::with_capacity(s.len());
    let mut prev_space = false;
    for c in s.chars() {
        if c == ' ' {
            if !prev_space {
                out.push(c);
            }
            prev_space = true;
        } else {
            out.push(c);
            prev_space = false;
        }
    }
    out.trim().to_string()
}

/// Characters WEA can carry safely: printable ASCII. Anything else (accents,
/// curly quotes, other scripts) is reported for the English WEA text.
pub fn non_wea_chars(text: &str) -> Vec<char> {
    let mut v: Vec<char> = text
        .chars()
        .filter(|c| !(c.is_ascii_graphic() || *c == ' '))
        .collect();
    v.sort_unstable();
    v.dedup();
    v
}

/// Everything produced for one alert.
#[derive(Debug, Clone)]
pub struct Alert {
    pub template: &'static Template,
    /// The filled English text to send as the WEA message.
    pub english_wea: String,
    pub wea_chars: usize,
    /// (language index, filled text) for the selected languages, English first.
    pub texts: Vec<(usize, String)>,
    pub warnings: Vec<String>,
}

/// Known problems in the FCC's published translations, shown to the user.
fn source_notes(template_id: &str, lang_code: &str) -> Option<&'static str> {
    match (template_id, lang_code) {
        ("tornado-warning", "es") | ("flash-flood-warning", "es") => Some(
            "the FCC's Spanish text for this WARNING template says EMERGENCIA (emergency); it is reproduced as published",
        ),
        _ => None,
    }
}

/// Fill a template for the selected languages (English is always included)
/// and collect warnings about blank fields, length and source quirks.
pub fn build(template: &'static Template, fields: &Fields, langs: &[usize]) -> Alert {
    let mut idx: Vec<usize> = vec![0];
    for &i in langs {
        if i < LANGS.len() && !idx.contains(&i) {
            idx.push(i);
        }
    }
    let mut warnings = Vec::new();

    for f in Field::ALL {
        if f == Field::Url || !fields.get(f).is_empty() {
            continue;
        }
        let users: Vec<&str> = idx
            .iter()
            .filter(|&&i| template.texts[i].contains(f.placeholder()))
            .map(|&i| LANGS[i].english_name)
            .collect();
        if !users.is_empty() {
            warnings.push(format!(
                "The {} is blank but the text uses it in: {}. It will show as {}.",
                f.label(),
                users.join(", "),
                f.placeholder()
            ));
        }
    }

    let english_fields = fields_in(template.texts[0]);
    for &i in &idx[1..] {
        let lf = fields_in(template.texts[i]);
        let missing: Vec<&str> = english_fields
            .iter()
            .filter(|f| !lf.contains(f))
            .map(|f| f.label())
            .collect();
        let extra: Vec<&str> = lf
            .iter()
            .filter(|f| !english_fields.contains(f))
            .map(|f| f.label())
            .collect();
        if !missing.is_empty() {
            warnings.push(format!(
                "The FCC's {} text does not include the {} field.",
                LANGS[i].english_name,
                missing.join(" and ")
            ));
        }
        if !extra.is_empty() {
            warnings.push(format!(
                "The FCC's {} text also uses the {} field, which the English text does not.",
                LANGS[i].english_name,
                extra.join(" and ")
            ));
        }
        if let Some(n) = source_notes(template.id, LANGS[i].code) {
            warnings.push(format!("Note: {n}."));
        }
    }

    let english_wea = fill(template.texts[0], fields);
    let wea_chars = english_wea.chars().count();
    if wea_chars > 360 {
        warnings.push(format!(
            "The English WEA text is {wea_chars} characters, over the 360-character limit. Shorten the location or use a shorter URL."
        ));
    }
    let bad = non_wea_chars(&english_wea);
    if !bad.is_empty() {
        let list: String = bad.iter().collect();
        warnings.push(format!(
            "The English WEA text contains characters WEA may not display: {list}"
        ));
    }

    let texts = idx
        .iter()
        .map(|&i| (i, fill(template.texts[i], fields)))
        .collect();
    Alert {
        template,
        english_wea,
        wea_chars,
        texts,
        warnings,
    }
}

/// Escape text for HTML content and attribute values.
pub fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// Turn http(s) URLs inside an escaped text into links.
fn linkify(escaped: &str) -> String {
    let mut out = String::new();
    let mut rest = escaped;
    // "http://" is not a prefix of "https://", so take the earliest of the two.
    while let Some(pos) = [rest.find("http://"), rest.find("https://")]
        .into_iter()
        .flatten()
        .min()
    {
        out.push_str(&rest[..pos]);
        let tail = &rest[pos..];
        let end = tail
            .find(|c: char| c.is_whitespace() || c == '<')
            .unwrap_or(tail.len());
        let mut url = &tail[..end];
        while url.ends_with(['.', ',', ')', ';']) {
            url = &url[..url.len() - 1];
        }
        out.push_str(&format!("<a href=\"{url}\">{url}</a>"));
        rest = &tail[url.len()..];
    }
    out.push_str(rest);
    out
}

/// Escape and linkify a filled text. A URL typed without a scheme (for
/// example a short link like `bit.ly/x`) is linked as https.
fn body_html(text: &str, url: &str) -> String {
    let mut body = linkify(&escape_html(text));
    let url = url.trim();
    if url.contains('.') && !url.contains("://") && !url.contains(char::is_whitespace) {
        let e = escape_html(url);
        body = body.replace(&e, &format!("<a href=\"https://{e}\">{e}</a>"));
    }
    body
}

const PAGE_CSS: &str = "body{font-family:system-ui,sans-serif;max-width:46rem;margin:0 auto;padding:1rem;line-height:1.5;color:#111;background:#fff}\
header{border-bottom:3px solid #b00;margin-bottom:1rem}h1{font-size:1.5rem;margin:.2rem 0}\
nav ul{list-style:none;padding:0;display:flex;flex-wrap:wrap;gap:.4rem}nav a{display:inline-block;padding:.3rem .6rem;border:1px solid #888;border-radius:.3rem;text-decoration:none;color:#036}\
section{border-top:1px solid #ccc;padding:.6rem 0}h2{font-size:1.15rem;margin:.2rem 0}\
p.alert{font-size:1.1rem}p.en{color:#444;font-size:.95rem}footer{border-top:1px solid #ccc;margin-top:1rem;font-size:.85rem;color:#444}";

/// Render the self-contained alert page: no scripts, no external requests.
pub fn render_page(alert: &Alert, fields: &Fields, updated: &str) -> String {
    let t = alert.template;
    let agency = fields.agency.trim();
    let title = if agency.is_empty() {
        t.name.to_string()
    } else {
        format!("{}: {}", agency, t.name)
    };
    let mut h = String::new();
    h.push_str("<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n");
    h.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    h.push_str(&format!("<title>{}</title>\n", escape_html(&title)));
    h.push_str(&format!(
        "<style>{PAGE_CSS}</style>\n</head>\n<body>\n<header>\n"
    ));
    h.push_str(&format!("<h1>{}</h1>\n", escape_html(&title)));
    if !updated.trim().is_empty() {
        h.push_str(&format!(
            "<p>Updated: {}</p>\n",
            escape_html(updated.trim())
        ));
    }
    h.push_str("<nav aria-label=\"Languages\"><ul>\n");
    for (i, _) in &alert.texts {
        let l = LANGS[*i];
        h.push_str(&format!(
            "<li><a href=\"#{code}\" lang=\"{code}\" dir=\"{dir}\">{name}</a></li>\n",
            code = l.code,
            dir = if l.rtl { "rtl" } else { "ltr" },
            name = escape_html(l.native_name)
        ));
    }
    h.push_str(&format!(
        "<li><a href=\"{}\">ASL video</a></li>\n</ul></nav>\n</header>\n<main>\n",
        escape_html(t.asl_url)
    ));
    for (i, text) in &alert.texts {
        let l = LANGS[*i];
        let dir = if l.rtl { "rtl" } else { "ltr" };
        h.push_str(&format!(
            "<section id=\"{code}\" lang=\"{code}\" dir=\"{dir}\">\n<h2>{name}</h2>\n<p class=\"alert\">{body}</p>\n",
            code = l.code,
            name = escape_html(l.native_name),
            body = body_html(text, &fields.url),
        ));
        // If the FCC translation leaves out a field the English text has
        // (e.g. German hazmat has no location or time), show the English
        // text too so these readers still learn where and when.
        let english_fields = fields_in(t.texts[0]);
        let lang_fields = fields_in(t.texts[*i]);
        if *i != 0 && english_fields.iter().any(|f| !lang_fields.contains(f)) {
            h.push_str(&format!(
                "<p class=\"en\" lang=\"en\" dir=\"ltr\">English: {}</p>\n",
                body_html(&alert.english_wea, &fields.url)
            ));
        }
        if *i == 0 {
            h.push_str(&format!(
                "<p>American Sign Language: <a href=\"{u}\">{u}</a></p>\n",
                u = escape_html(t.asl_url)
            ));
        } else {
            h.push_str(&format!(
                "<p class=\"en\" lang=\"en\" dir=\"ltr\">{}</p>\n",
                escape_html(l.english_name)
            ));
        }
        h.push_str("</section>\n");
    }
    h.push_str("</main>\n<footer lang=\"en\">\n<p>Translations: Federal Communications Commission multilingual Wireless Emergency Alert templates (DA 25-12). Names, places and times are given in English.</p>\n</footer>\n</body>\n</html>\n");
    h
}

/// Plain text of all selected languages, for social media or email.
pub fn render_text(alert: &Alert) -> String {
    let mut s = String::new();
    for (i, text) in &alert.texts {
        s.push_str(&format!("{}\n{}\n\n", LANGS[*i].native_name, text));
    }
    s.push_str(&format!("ASL: {}\n", alert.template.asl_url));
    s
}

/// Minimal JSON string escaping for the wasm layer.
pub fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The template and language lists as JSON, for building the form.
pub fn catalog_json() -> String {
    let t: Vec<String> = TEMPLATES
        .iter()
        .map(|t| {
            let f: Vec<String> = Field::ALL
                .into_iter()
                .filter(|f| t.texts.iter().any(|x| x.contains(f.placeholder())))
                .map(|f| json_str(f.label()))
                .collect();
            format!(
                "{{\"id\":{},\"name\":{},\"fields\":[{}]}}",
                json_str(t.id),
                json_str(t.name),
                f.join(",")
            )
        })
        .collect();
    let l: Vec<String> = LANGS
        .iter()
        .map(|l| {
            format!(
                "{{\"code\":{},\"english\":{},\"native\":{},\"rtl\":{}}}",
                json_str(l.code),
                json_str(l.english_name),
                json_str(l.native_name),
                l.rtl
            )
        })
        .collect();
    format!(
        "{{\"templates\":[{}],\"langs\":[{}]}}",
        t.join(","),
        l.join(",")
    )
}

/// Build an alert and return everything the page needs as JSON.
/// `lang_codes` is a comma-separated list; English is always included.
pub fn generate_json(
    template_id: &str,
    fields: &Fields,
    lang_codes: &str,
    updated: &str,
) -> Result<String, String> {
    let t = template(template_id).ok_or_else(|| format!("unknown template {template_id}"))?;
    let langs: Vec<usize> = lang_codes
        .split(',')
        .filter_map(|c| lang_index(c.trim()))
        .collect();
    let a = build(t, fields, &langs);
    let html = render_page(&a, fields, updated);
    let texts: Vec<String> = a
        .texts
        .iter()
        .map(|(i, s)| {
            format!(
                "{{\"code\":{},\"native\":{},\"english\":{},\"rtl\":{},\"text\":{}}}",
                json_str(LANGS[*i].code),
                json_str(LANGS[*i].native_name),
                json_str(LANGS[*i].english_name),
                LANGS[*i].rtl,
                json_str(s)
            )
        })
        .collect();
    let warnings: Vec<String> = a.warnings.iter().map(|w| json_str(w)).collect();
    Ok(format!(
        "{{\"id\":{},\"wea\":{},\"wea_chars\":{},\"warnings\":[{}],\"texts\":[{}],\"html\":{},\"plain\":{}}}",
        json_str(t.id),
        json_str(&a.english_wea),
        a.wea_chars,
        warnings.join(","),
        texts.join(","),
        json_str(&html),
        json_str(&render_text(&a))
    ))
}

#[cfg(test)]
mod tests;
