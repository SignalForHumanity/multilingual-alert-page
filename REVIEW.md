# Review

- [fixed] harm: when an FCC translation leaves out a field the English text has (German hazmat has no location or time, Korean fire warning has no agency), the downloaded page showed only that translation. Readers of that language never saw where or when, even though PROBLEM.md promised "the English text next to it" (src/lib.rs `render_page`). -> Those sections now also show the filled English text, labelled `English:` with `lang="en"`. Test: `translation_missing_a_field_shows_the_english_text_too`.
- [fixed] correctness: a blank optional URL left a space before the period in the German Tornado Emergency, Flash Flood Warning and Storm Surge Warning texts ("Medien ."), and could leave a stray NBSP (src/lib.rs `fill`). -> The separating space or NBSP is removed along with `[URL]`. Test: `blank_url_leaves_no_space_before_punctuation`.
- [fixed] correctness: a URL typed without a scheme (short links such as `bit.ly/x`, which are common in WEA to save characters) showed as plain text on the alert page. Residents could not tap it (src/lib.rs `render_page`/`linkify`). -> A new `body_html` helper links a scheme-less URL value as https. Test: `scheme_less_url_is_a_link_on_the_page`.
- [fixed] honesty: README.md, PROBLEM.md and web/index.html said the page "works offline once loaded", but there is no service worker or offline install. -> Reworded: it keeps working if the connection drops while the tab stays open, and reloading needs a connection.
- [fixed] accessibility: `aria-live` covered the whole output section, including the textarea, so screen readers re-announced everything on every keystroke. Every per-language button was announced only as "Copy" (web/index.html, web/app.js). -> `aria-live` is now only on the character count and the warnings list. Each copy button has an `aria-label` such as "Copy Spanish text".
- [fixed] honesty: README did not mention the English fallback text. -> Documented under "Warnings it gives".
- [unfixed] correctness (minor): `linkify` trims a trailing `;` after a URL, which could cut an escaped entity such as `&quot;`. It only matters for URLs containing quote characters, which real alert links do not, so I left it as is.
- [unfixed] completeness note: the 90-character note in the web UI is shown for every template, because every FCC template is longer than 90 characters. It is accurate, so I left it.

## Summary

The tool does what its "Smallest useful intervention" describes, end to end. You pick one of the 18 FCC templates, fill in the fields, get the English WEA text with its character count and warnings, and download a self-contained page. Every language section in that page has the correct `lang` and `dir`, and the page has no scripts or external requests. The embedded text matches the extracted FCC data, and I found no charter harm in the defaults. Nothing you type leaves the browser.

The main fix is a safety gap. Where the FCC's own translation leaves out the location, time or agency, those readers saw an alert with no place or time. The page now adds the filled English text in exactly those sections. I also fixed:
- a stray space left before a period when the optional URL is blank;
- short links without `https://` that were not clickable on the page;
- an overstated offline claim;
- noisy screen-reader announcements.

The three code fixes each have a regression test that failed first. `/forge/gates.sh` passes. The verdict stays `build`.
