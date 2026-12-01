# multilingual-alert-page

**Use it:** https://signalforhumanity.github.io/multilingual-alert-page/

This is a web page for local emergency managers. You fill in the FCC's official
Wireless Emergency Alert (WEA) templates once, and you get a translated alert
page in English plus 13 languages, ready to link from your WEA message.

## The problem

About 26 million people in the US have limited English. GAO found in January
2026 (GAO-26-107680) that most WEAs sent by state and local authorities are
English-only. The FCC has published vetted translations of 18 alert templates
in Arabic, Chinese (Simplified and Traditional), French, German, Haitian
Creole, Hindi, Italian, Korean, Portuguese, Russian, Spanish, Tagalog and
Vietnamese. Phones will not have to carry them until June 12, 2028.

Until then, the FCC's July 2025 guidance recommends that alert originators
*create a webpage for each alert that includes the translations* and put its
link in the WEA. Doing that by hand means copying 14 paragraphs out of a PDF
and replacing four fields in each one, in the middle of an emergency. This
page does it in seconds. See [PROBLEM.md](PROBLEM.md) for the research behind
it.

## Who it is for

It is for county and city emergency managers, 911 centers, tribal and
small-town alerting authorities, and the community groups that relay their
alerts.

## Usage

1. Open the page. It works on a phone. Once loaded it keeps working if the
   connection drops, as long as the tab stays open (there is no offline
   install; reloading needs a connection).
2. Pick the alert type, for example Flash Flood Warning.
3. Type the sending agency, the location and the end time in English. The
   FCC says these fields stay in English in every language. You can also add
   a "more information" URL.
4. Untick any languages you do not want on the page.
5. Copy the **English WEA text**. The page shows how many characters it uses
   out of the 360 allowed, and warns about characters WEA may not display.
6. Click **Download alert page**. You get one self-contained HTML file with
   every language, each tagged with the correct `lang` and `dir` (Arabic is
   right-to-left). It includes a language menu and the FCC's ASL video link.
   It has no scripts and makes no outside requests. Upload it to your
   website and send its short link in the WEA.
7. Use **Copy** next to any language, or **Copy all languages as text**, for
   social media, email or SMS.

Nothing you type leaves your browser.

### Warnings it gives

- A field is blank but the chosen texts use it. The blank field stays
  visible as a bracket such as `[TIME]`, so it never silently disappears.
- A translation uses different fields from the English text. In the FCC's
  own text, for example, the Arabic and Tagalog 9-1-1 outage alerts use
  [TIME], the German hazardous-materials alert has no location or time, and
  the Korean fire warning has no agency.
  On the downloaded page, such a section also shows the filled English text,
  so its readers still see the agency, place and time.
- The FCC's Spanish *Tornado Warning* and *Flash Flood Warning* texts say
  EMERGENCIA. They are reproduced exactly as published.

## Data source

- English: FCC Report and Order DA 25-12 (January 8, 2025), Appendix C.
  Translations: Appendix D. Plain text at
  https://docs.fcc.gov/public/attachments/DA-25-12A1.txt. This is the same
  text as the FCC's "Required Multilingual WEA Templates" PDF.
- ASL video links: FCC *Multilingual Wireless Emergency Alert Guidance*
  (July 18, 2025).

These are works of the US government. The extracted text is in
`data/fcc-templates.json`, and `src/templates.rs` is generated from it:

```sh
tr '\r' '\n' < DA-25-12A1.txt > fcc.txt
python3 tools/extract_fcc_templates.py fcc.txt   # writes data/fcc-templates.json
python3 tools/gen_rust.py                        # writes src/templates.rs
cargo fmt && cargo test
```

## Build

All the logic is Rust, compiled to WebAssembly. `web/` holds the page.

```sh
cargo test
/forge/web-build.sh     # or: cargo build --lib --release --target wasm32-unknown-unknown && wasm-bindgen --target web ...
```

## Limitations

- It covers only the FCC's 18 templates. There are no evacuation,
  shelter-in-place or all-clear templates, because the FCC did not adopt
  them.
- It does not send alerts. You still send the WEA through your IPAWS
  software, and you host the page yourself.
- It does not translate the text you type. Place names and times stay in
  English, as the FCC recommends.
- If the FCC revises the templates, the data must be regenerated from the
  new appendix.
- This is not an official FCC tool. Check every alert before you send it.

## License

MIT OR Apache-2.0
