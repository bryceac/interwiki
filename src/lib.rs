use std::{collections::HashMap, sync::LazyLock};

use regex::Regex;

pub fn parse_interwiki(s: &str, keys: HashMap<String, String>) -> (String, String, String) {
    static REGX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\[(?<site>\w*):(?<page>\w*)\s?|\s?(?<link_text>\w*)?\]\]").unwrap());

    if let Some(captures) = REGX.captures(s) {
        let link = format!("{}{}", captures["site"].to_owned(), captures["page"].to_owned());

        if !captures["link_text"].to_owned().is_empty() {
            (s.to_owned(), link, captures["link_text"].to_owned())
        } else {
            (s.to_owned(), link, captures["page"].to_owned())
        }
    } else {
        (s.to_owned(), String::default(), String::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
}
