---
slug: multilingual-alert-page
title: Web page that fills the FCC's 14-language emergency alert templates and builds the translated alert page a WEA message links to
verdict: build
---

## Problem

About 26 million people in the US have limited English. In January 2026,
GAO (GAO-26-107680, https://www.gao.gov/products/gao-26-107680) found that
most Wireless Emergency Alerts sent by state and local authorities from
December 2019 to December 2024 were English-only. Those local alerts often
carry what the federal ones lack, such as evacuation orders. The National
Weather Service has scaled back its AI translations and asked for no money
for them in FY2026
(https://www.nextgov.com/artificial-intelligence/2026/01/national-weather-services-ai-translation-project-lacks-long-term-plan-watchdog-says/410954/).
The coverage gap is summarized at
https://www.themissingseat.org/the-warning-arrived-the-language-did-not.

The FCC has published official fillable templates for the 18 most common
time-critical alerts. They come in English and 13 other languages: Arabic,
Chinese (Simplified and Traditional), French, German, Haitian Creole, Hindi,
Italian, Korean, Portuguese, Russian, Spanish, Tagalog and Vietnamese
(DA 25-12). Phones will not have to carry these templates until
**June 12, 2028**. Until then, the FCC's July 2025 guidance asks alert
originators to "create a webpage for each alert they send that includes the
alert translations" and to put its link in the English WEA. WEA itself
carries only Latin characters, and many of the translations are longer than
360 characters.

In practice, a county emergency manager in the middle of an emergency would
have to open a 44-page PDF, copy 14 paragraphs (four of them in
non-Latin scripts, two right-to-left), and replace [SENDING AGENCY],
[LOCATION], [TIME] and [URL] in each one by hand. Then they would have to
build an accessible page with the correct `lang` and `dir` attributes and
publish it. That takes minutes they do not have, so the alert goes out in
English only.

## Who benefits

The people who benefit are residents who read one of the 13 languages,
through the pages their county or city sends them to. The people who use
the tool are local alert originators (county emergency managers, 911
centers, small-town and tribal emergency staff) and the community groups
that relay alerts. They find it through IPAWS and state emergency-management
networks, FCC multilingual-WEA resource lists and accessibility centers such
as the Pacific ADA Center, which already reposts the FCC templates. They use
it as a web page, on a phone if necessary, and it keeps working if the
connection drops while the tab stays open. That matters when networks are degraded.

## Existing solutions

- **FCC template PDFs and DA 25-12 Appendix D**
  (https://docs.fcc.gov/public/attachments/DA-25-12A1.pdf): the source text.
  Filling it in is manual copy and paste, as described above.
- **zepam/emergency-alerts-examples**
  (https://github.com/zepam/emergency-alerts-examples): a research demo that
  shows 5 alert types side by side. It has no fields to fill and no page to
  publish.
- **PublicAlerts.org messaging tools**
  (https://www.publicalerts.org/messaging-tools): 1,200 preparedness messages
  translated for the Portland region. It is a copy-and-paste library, not
  the FCC alert templates, and has no fill-in step.
- **Commercial mass-notification platforms** (Everbridge, Genasys, Rave,
  HyperReach): paid. Small jurisdictions often lack the budget, and their
  machine translation is not the FCC-vetted text.
- **Machine translation** (Google, DeepL, LLMs): fast but unvetted for
  life-safety text. The FCC templates were reviewed by translators and the
  public.
- GitHub and crates.io: no generator for FCC template alert pages.

## Why build anything

Nothing turns the official FCC translations into a filled-in, publishable
alert page. The FCC recommends exactly that step and leaves it to every
jurisdiction to do by hand. A static page with the templates built in needs
no account, budget or server, and it keeps working if the connection drops while it is open.

## Smallest useful intervention

A static web page (Rust compiled to WebAssembly) where the user:

1. picks one of the 18 templates;
2. types the sending agency, location, end time and URL;
3. gets the English WEA text with 90- and 360-character counts;
4. downloads one self-contained HTML file with every language filled in,
   each with the correct `lang` and `dir` attributes, the English text next
   to it, and the FCC's ASL video link;
5. can copy each language's text separately for social media.

Problems in the source are flagged rather than hidden. For example, the
FCC's Spanish "Tornado Warning" and "Flash Flood Warning" texts actually say
EMERGENCIA, and some translations use fields that the English version does
not.

## Success criterion

- Tests check that, for every template and language, every bracketed field
  is replaced and none survives in the output, and that the embedded text
  matches the FCC source.
- A user can go from an empty form to a downloaded page in under one minute.
- The generated page makes no external requests and passes basic
  accessibility checks: `lang` and `dir` are set on each section, and
  headings are used.

## Maintenance

The page is static on GitHub Pages and costs nothing to run. The template
text is embedded. If the FCC revises the templates or adds new ones (an
all-clear template is under consideration), the data file must be updated
from the new appendix. Once phones support the templates natively (June
2028), the page will still be useful for websites and social media, but
less critical.

## Decision

Build. The need comes from a GAO finding and explicit FCC guidance. The FCC
translations are public and already vetted, and the missing step is small
and well defined.

## Also considered

- lep-safe-harbor-languages (which languages pass the 5%/1,000 safe-harbor test after LEP.gov's Language Map App was taken down): thelanguagegap coverage map, Access Multilingual's LEP map, MnDOT and WA OFM tools and FHWA's Census walkthrough already cover it.
- multi-device-conversation-translator (replace the multi-device conversation feature Microsoft Translator retired in June 2026, used for parent-teacher conferences): it needs a relay server and a translation engine, and commercial replacements appeared at once.
- eoir-hearing-monitor (check immigration court hearing changes for many A-numbers): MigraConnect's free tracker and EOIR's ACIS already exist, and checking in bulk would mean scraping a site with a CAPTCHA.
- immigration-evidence-exhibit-builder (bundle marriage-evidence PDFs with exhibit tabs and an index): exhibitprep.app does this free in the browser.
