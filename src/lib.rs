use std::{collections::HashMap, format, sync::LazyLock};

use regex::Regex;

fn parse_interwiki(s: &str, inter_map: &HashMap<String, String>) -> String {
    static REGX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\[(.*)\]\]").unwrap());
    let mut link = String::default();

    if let Some(captures) = REGX.captures(s) {
        let details: Vec<String> = captures[1].split(":")
        .map(|s| s.to_owned())
        .collect();

        let last_item: String = details.last().unwrap().to_owned();

        let page: Vec<String> = last_item.split("|")
        .map(|s| s.trim().to_owned())
        .collect();

        let site = details[0].clone();
        let lang_code = if details.len() == 3 {
            Some(details[1].clone())
        } else {
            None
        };

        for key in inter_map.keys() {
            if site == *key {
                let url = inter_map.get(key).unwrap().to_owned();
                link = url;
                break;
            }
        }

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

pub fn parse(s: &str, inter_map: &HashMap<String, String>) -> String {
    static RX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\[.*\]\]").unwrap());
    let mut output = String::default();

    if RX.is_match(s) {
        for m in RX.captures_iter(s) {
            let item = parse_interwiki(&m[1], inter_map);
            output = if output.is_empty() {
                s.replace(&m[1], &item)
            } else {
                output.replace(&m[1], &item)
            };
        }
    }

    output
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

use super::*;

    #[test]
    fn link_parses_correctly() {
        let mut legend = HashMap::new();
        legend.insert("dcw".to_owned(), "https://detectiveconanworld.com/wiki/{query}".to_owned());

        assert_eq!(parse_interwiki("[[dcw:Volume 27]]", &legend), "<a href=\"https://detectiveconanworld.com/wiki/Volume_27\">Volume 27</a>")
    }

    #[test]
    fn link_with_different_text_parses_correctly() {
        let mut legend = HashMap::new();
        legend.insert("dcw".to_owned(), "https://detectiveconanworld.com/wiki/{query}".to_owned());

        assert_eq!(parse_interwiki("[[dcw:Volume 27 | volume 27]]", &legend), "<a href=\"https://detectiveconanworld.com/wiki/Volume_27\">volume 27</a>")
    }

    #[test]
    fn link_with_lang_code_parses_correctly() {
        let mut legend = HashMap::new();
        legend.insert("w".to_string(), "https://{lang}.wikipedia.org/wiki/{query}".to_string());

        assert_eq!(parse_interwiki("[[w:en:Car]]", &legend), "<a href=\"https://en.wikipedia.org/wiki/Car\">Car</a>")
    }

    #[test]
    fn text_parses_correctly() {
        let mut legend = HashMap::new();
        legend.insert("w".to_string(), "https://{lang}.wikipedia.org/wiki/{query}".to_string());
        legend.insert("dcw".to_owned(), "https://detectiveconanworld.com/wiki/{query}".to_owned());

        let input = "Fred got a [[w:en:Car]] in [[dcw:Volume 27]]";
        let expected = "Fred got a <a href=\"https://en.wikipedia.org/wiki/Car\">Car</a> in <a href=\"https://detectiveconanworld.com/wiki/Volume_27\">volume 27</a>";

        assert_eq!(parse(input, &legend), expected.to_owned())
    }
}
