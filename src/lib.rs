use std::{collections::HashMap, format, sync::LazyLock};

use regex::Regex;

static REGX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\[(.*?)\]\]").unwrap());

/**
 * grabs data pertaining to interwiki syntax.
 * */
fn parse_interwiki(s: &str, inter_map: &HashMap<String, String>) -> String {
    let mut link = String::default();

    let contents: Vec<String> = s.split(":")
    .map(|field| field.to_owned())
    .collect();

    let site = contents[0].clone();
    let page: Vec<String> = contents.last().unwrap().split("|")
    .map(|p| p.trim().to_owned())
    .collect();

    let lang_code = if contents.len() > 2 {
        Some(contents[1].clone())
    } else {
        None
    };

    /* for key in inter_map.keys() {
        if site == *key {
            let url = inter_map.get(key).unwrap().to_owned();
            link = url;
            break;
        }
    } */

    if let Some(url) = inter_map.get(&site) {
        link = url.to_owned();
    }

    if !link.is_empty() {
        if let Some(lang_code) = lang_code {
            link = link.replace("{lang}", &lang_code);
        }

        link = link.replace("{query}", &page[0].replace(" ", "_"));
        link = if page.len() > 1 {
            format!("<a href=\"{}\">{}</a>", link, page[1])
        } else {
            format!("<a href=\"{}\">{}</a>", link, page[0])
        };
    }

    link
}

/**
 * parses a given string and converts interwiki links into real links.
 */
pub fn parse(s: &str, inter_map: &HashMap<String, String>) -> String {
    let mut output = String::default();

    if REGX.is_match(s) {
        for m in REGX.captures_iter(s) {
            let item = parse_interwiki(&m[1], inter_map);
            /* output = if output.is_empty() && !item.is_empty() {
                s.replace(&m[0], &item)
            } else if {
                output.replace(&m[0], &item)
            }; */

            output = match (output.clone(), item) {
                (current, link) if current.is_empty() && !link.is_empty() => s.replace(&m[0], &link),
                (current, link) if !current.is_empty() && !link.is_empty() => current.replace(&m[0], &link),
                _ => output.clone()
            };
        }
    } else {
        output = s.to_owned();
    }

    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn link_parses_correctly() {
        let mut legend = HashMap::new();
        legend.insert("dcw".to_owned(), "https://detectiveconanworld.com/wiki/{query}".to_owned());

        assert_eq!(parse_interwiki("dcw:Volume 27", &legend), "<a href=\"https://detectiveconanworld.com/wiki/Volume_27\">Volume 27</a>")
    }

    #[test]
    fn link_with_different_text_parses_correctly() {
        let mut legend = HashMap::new();
        legend.insert("dcw".to_owned(), "https://detectiveconanworld.com/wiki/{query}".to_owned());

        assert_eq!(parse_interwiki("dcw:Volume 27 | volume 27", &legend), "<a href=\"https://detectiveconanworld.com/wiki/Volume_27\">volume 27</a>")
    }

    #[test]
    fn link_with_lang_code_parses_correctly() {
        let mut legend = HashMap::new();
        legend.insert("w".to_string(), "https://{lang}.wikipedia.org/wiki/{query}".to_string());

        assert_eq!(parse_interwiki("w:en:Car", &legend), "<a href=\"https://en.wikipedia.org/wiki/Car\">Car</a>")
    }

    #[test]
    fn text_parses_correctly() {
        let mut legend = HashMap::new();
        legend.insert("w".to_string(), "https://{lang}.wikipedia.org/wiki/{query}".to_string());
        legend.insert("dcw".to_owned(), "https://detectiveconanworld.com/wiki/{query}".to_owned());

        let input = "Fred got a [[w:en:Car]] in [[dcw:Volume 27]] and [[sahara:Love | loved it]]";
        let expected = "Fred got a <a href=\"https://en.wikipedia.org/wiki/Car\">Car</a> in <a href=\"https://detectiveconanworld.com/wiki/Volume_27\">Volume 27</a> and [[sahara:Love | loved it]]";

        assert_eq!(parse(input, &legend), expected.to_owned())
    }
}
