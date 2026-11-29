/*
 * This Source Code Form is subject to the
 * terms of the Mozilla Public License, v.
 * 2.0. If a copy of the MPL was not
 * distributed with this file, You can
 * obtain one at
 * http://mozilla.org/MPL/2.0/.
 */

use crate::{Pandocs, bail, diagnostics::ChapterResult, ensure};

pub fn render_admonition(
    dest: &mut String,
    indentation: &str,
    end_indentation: &str,
    kind: &str,
    title: Option<&str>,
    contents: &str,
    chapter_contents: &str,
) -> ChapterResult {
    let substr_range = |substr: &str| {
        chapter_contents
            .as_bytes()
            .subslice_range(substr.as_bytes())
            .unwrap()
    };

    let icon = match kind {
        "note" => ICON_NOTE,
        "tip" => ICON_TIP,
        "important" => ICON_IMPORTANT,
        "warning" => ICON_WARNING,
        "caution" => ICON_CAUTION,
        _ => bail!(
            "Unknown admonition type",
            substr_range(kind),
            "must be \"note\", \"tip\", \"important\", \"warning\", or \"caution\""
        ),
    };
    ensure!(
        end_indentation == indentation,
        (
            "End marker not indented like its start",
            substr_range(end_indentation),
            "does not match the start marker"
        )
    );
    let real_contents = contents
        .strip_circumfix('\n', '\n')
        // The rendering code relies on the surrounding newline characters.
        .expect("Regex doesn't capture newlines around admonition content!?");
    if let Some(bad_line) = real_contents.lines().find(|line| {
        !line.starts_with(indentation) && line.contains(|ch| !Pandocs::WHITESPACE.contains(&ch))
    }) {
        bail!(
            "Body is less indented than its opening marker",
            substr_range(bad_line), // TODO: this can be overly long
            "this line is not indented enough"
        );
    }

    use std::fmt::Write; // Note that `write!()`ing to a `String` never fails, so `unwrap()` is fine.

    // Ensure there is a blank line before the start of the admonition, so the `<div>` is not part of a previous paragraph.
    write!(
        dest,
        "\n{indentation}<blockquote class=\"blockquote-tag blockquote-tag-{kind}\">"
    )
    .unwrap();
    if let Some(title) = title {
        write!(dest, r#"<p class="blockquote-tag-title"><svg viewBox="0 0 16 16" width=18 height=18>{icon}</svg>{title}</p>"#).unwrap();
    }
    writeln!(dest).unwrap();
    // Since `contents` begins and ends with a newline, this leaves a blank line between it and the HTML lines;
    // this is important so that Markdown processing is not suppressed.
    writeln!(dest, "{contents}").unwrap();
    writeln!(dest, "{indentation}</blockquote>").unwrap();

    Ok(())
}

// These icons have been taken from `mdbook-html` for consistency:
// <https://github.com/rust-lang/mdBook/blob/656301c9210f3efd5f9434f360fff854a01c6ec5/crates/mdbook-html/src/html/admonitions.rs>
// The icons themselves are from GitHub (MIT-licensed, see https://github.com/primer/octicons)
const ICON_NOTE: &str = r#"<path d="M0 8a8 8 0 1 1 16 0A8 8 0 0 1 0 8Zm8-6.5a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13ZM6.5 7.75A.75.75 0 0 1 7.25 7h1a.75.75 0 0 1 .75.75v2.75h.25a.75.75 0 0 1 0 1.5h-2a.75.75 0 0 1 0-1.5h.25v-2h-.25a.75.75 0 0 1-.75-.75ZM8 6a1 1 0 1 1 0-2 1 1 0 0 1 0 2Z"></path>"#;
const ICON_TIP: &str = r#"<path d="M8 1.5c-2.363 0-4 1.69-4 3.75 0 .984.424 1.625.984 2.304l.214.253c.223.264.47.556.673.848.284.411.537.896.621 1.49a.75.75 0 0 1-1.484.211c-.04-.282-.163-.547-.37-.847a8.456 8.456 0 0 0-.542-.68c-.084-.1-.173-.205-.268-.32C3.201 7.75 2.5 6.766 2.5 5.25 2.5 2.31 4.863 0 8 0s5.5 2.31 5.5 5.25c0 1.516-.701 2.5-1.328 3.259-.095.115-.184.22-.268.319-.207.245-.383.453-.541.681-.208.3-.33.565-.37.847a.751.751 0 0 1-1.485-.212c.084-.593.337-1.078.621-1.489.203-.292.45-.584.673-.848.075-.088.147-.173.213-.253.561-.679.985-1.32.985-2.304 0-2.06-1.637-3.75-4-3.75ZM5.75 12h4.5a.75.75 0 0 1 0 1.5h-4.5a.75.75 0 0 1 0-1.5ZM6 15.25a.75.75 0 0 1 .75-.75h2.5a.75.75 0 0 1 0 1.5h-2.5a.75.75 0 0 1-.75-.75Z"></path>"#;
const ICON_IMPORTANT: &str = r#"<path d="M0 1.75C0 .784.784 0 1.75 0h12.5C15.216 0 16 .784 16 1.75v9.5A1.75 1.75 0 0 1 14.25 13H8.06l-2.573 2.573A1.458 1.458 0 0 1 3 14.543V13H1.75A1.75 1.75 0 0 1 0 11.25Zm1.75-.25a.25.25 0 0 0-.25.25v9.5c0 .138.112.25.25.25h2a.75.75 0 0 1 .75.75v2.19l2.72-2.72a.749.749 0 0 1 .53-.22h6.5a.25.25 0 0 0 .25-.25v-9.5a.25.25 0 0 0-.25-.25Zm7 2.25v2.5a.75.75 0 0 1-1.5 0v-2.5a.75.75 0 0 1 1.5 0ZM9 9a1 1 0 1 1-2 0 1 1 0 0 1 2 0Z"></path>"#;
const ICON_WARNING: &str = r#"<path d="M6.457 1.047c.659-1.234 2.427-1.234 3.086 0l6.082 11.378A1.75 1.75 0 0 1 14.082 15H1.918a1.75 1.75 0 0 1-1.543-2.575Zm1.763.707a.25.25 0 0 0-.44 0L1.698 13.132a.25.25 0 0 0 .22.368h12.164a.25.25 0 0 0 .22-.368Zm.53 3.996v2.5a.75.75 0 0 1-1.5 0v-2.5a.75.75 0 0 1 1.5 0ZM9 11a1 1 0 1 1-2 0 1 1 0 0 1 2 0Z"></path>"#;
const ICON_CAUTION: &str = r#"<path d="M4.47.22A.749.749 0 0 1 5 0h6c.199 0 .389.079.53.22l4.25 4.25c.141.14.22.331.22.53v6a.749.749 0 0 1-.22.53l-4.25 4.25A.749.749 0 0 1 11 16H5a.749.749 0 0 1-.53-.22L.22 11.53A.749.749 0 0 1 0 11V5c0-.199.079-.389.22-.53Zm.84 1.28L1.5 5.31v5.38l3.81 3.81h5.38l3.81-3.81V5.31L10.69 1.5ZM8 4a.75.75 0 0 1 .75.75v3.5a.75.75 0 0 1-1.5 0v-3.5A.75.75 0 0 1 8 4Zm0 8a1 1 0 1 1 0-2 1 1 0 0 1 0 2Z"></path>"#;

#[cfg(test)]
mod tests {
    use crate::Pandocs;

    use super::*;

    #[test]
    fn it_works() {
        let mut content = "# Test chapter

This one is easy, just serving as a smoke test; trickier cases will come later,
so that if this test fails we know not to look at more complex ones.

:::tip

Admonition!!

:::

And there we go :)"
            .into();
        Pandocs::test_processing_chapter(&mut content).unwrap();
        assert_eq!(
            content,
            r#"# Test chapter

This one is easy, just serving as a smoke test; trickier cases will come later,
so that if this test fails we know not to look at more complex ones.


<blockquote class="blockquote-tag blockquote-tag-tip">


Admonition!!


</blockquote>


And there we go :)"#
        )
    }

    // TODO: more tests
}
