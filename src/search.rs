use std::collections::HashSet;

pub struct Document<'a> {
    pub title: &'a str,
    pub url: &'a str,
    pub summary: &'a str,
}

pub fn find(query: &str) -> Result<Vec<Document<'static>>, &'static str> {
    let normalized = query.to_lowercase();
    let mut segments = normalized.split('"');
    let mut terms = HashSet::new();
    let mut phrases = HashSet::new();
    while let Some(unquoted) = segments.next() {
        terms.extend(words(unquoted));
        if let Some(quoted) = segments.next() {
            if segments.clone().next().is_none() {
                return Err("Close the quoted phrase with a double quote.");
            }
            let phrase: Vec<_> = words(quoted).collect();
            if phrase.is_empty() {
                return Err("Enter at least one word inside each pair of double quotes.");
            }
            phrases.insert(phrase);
        }
    }
    if terms.is_empty() && phrases.is_empty() {
        return Ok(Vec::new());
    }

    let mut urls = HashSet::new();
    let mut matches = Vec::new();
    for document in seed_documents() {
        let Document {
            title,
            url,
            summary,
        } = document;
        if !urls.insert(url) {
            continue;
        }

        let title_text = title.to_lowercase();
        let summary_text = summary.to_lowercase();
        let title_words: Vec<_> = words(&title_text).collect();
        let summary_words: Vec<_> = words(&summary_text).collect();
        let matches_terms = terms
            .iter()
            .all(|term| title_words.contains(term) || summary_words.contains(term));
        let matches_phrases = phrases.iter().all(|phrase| {
            contains_phrase(&title_words, phrase) || contains_phrase(&summary_words, phrase)
        });
        if matches_terms && matches_phrases {
            let title_terms = terms
                .iter()
                .filter(|term| title_words.contains(*term))
                .count();
            let title_phrases = phrases
                .iter()
                .filter(|phrase| contains_phrase(&title_words, phrase))
                .count();
            matches.push(((title_phrases, title_terms), document));
        }
    }

    matches.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
    Ok(matches.into_iter().map(|(_, document)| document).collect())
}

pub fn suggest(prefix: &str) -> Vec<&'static str> {
    let prefix = prefix.trim();
    if prefix.chars().count() > 80
        || prefix
            .chars()
            .filter(|character| character.is_alphanumeric())
            .take(2)
            .count()
            < 2
        || prefix.contains('"')
    {
        return Vec::new();
    }

    let prefix = prefix.to_lowercase();
    let prefix_words: Vec<_> = words(&prefix).collect();
    let (last, complete) = prefix_words.split_last().expect("prefix contains words");
    let mut seen = HashSet::new();
    let mut matches = Vec::new();
    for document in seed_documents() {
        let title = document.title.to_lowercase();
        let title_words: Vec<_> = words(&title).collect();
        let rank = if title.starts_with(&prefix) {
            0
        } else if title_words.windows(prefix_words.len()).any(|window| {
            window[..complete.len()] == *complete && window[complete.len()].starts_with(last)
        }) {
            1
        } else {
            continue;
        };
        if seen.insert(title) {
            matches.push((rank, document.title));
        }
    }
    matches.sort_unstable();
    matches
        .into_iter()
        .take(5)
        .map(|(_, title)| title)
        .collect()
}

fn seed_documents() -> impl Iterator<Item = Document<'static>> {
    include_str!("../data/documents.tsv")
        .lines()
        .filter_map(|line| {
            let mut fields = line.splitn(3, '\t');
            Some(Document {
                url: fields.next()?,
                title: fields.next()?,
                summary: fields.next()?,
            })
        })
}

fn contains_phrase(words: &[&str], phrase: &[&str]) -> bool {
    words.windows(phrase.len()).any(|window| window == phrase)
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_title_matches_and_deduplicates_urls() {
        let results = find("RUST").unwrap();
        assert_eq!(results[0].title, "The Rust Programming Language");
        assert_eq!(
            results
                .iter()
                .filter(|result| result.url == results[0].url)
                .count(),
            1
        );
    }

    #[test]
    fn handles_accents_and_requires_all_terms() {
        assert_eq!(find("Québec city").unwrap()[0].title, "Québec City");
        assert!(find("rust telescope").unwrap().is_empty());
        assert!(find("!!!").unwrap().is_empty());
    }

    #[test]
    fn phrases_match_adjacent_words_in_one_field_and_combine_with_terms() {
        let matches = find(r#"guide "QUÉBEC city" "historic districts""#).unwrap();
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].title, "Québec City");
        assert!(find(r#""city québec""#).unwrap().is_empty());
        assert!(
            find(r#""rust fundamentals""#)
                .unwrap()
                .iter()
                .any(|hit| { hit.title == "The Rust Programming Language" })
        );
        assert!(find(r#""unicode character""#).unwrap().is_empty());
        assert!(find(r#""rust ownership""#).unwrap().is_empty());
    }

    #[test]
    fn invalid_phrases_return_editable_errors() {
        assert!(find(r#"rust "programming"#).is_err());
        assert!(find(r#"rust "..." "#).is_err());
    }

    #[test]
    fn suggestions_rank_title_prefixes_and_deduplicate_seed_titles() {
        assert_eq!(suggest("NASA"), ["NASA", "NASA Universe"]);
        assert_eq!(
            suggest(" RuSt "),
            ["Learn Rust", "The Rust Programming Language"]
        );
        assert_eq!(suggest("qué"), ["Québec City"]);
        assert_eq!(
            suggest("web-access"),
            ["Introduction to Web Accessibility", "MDN Web Accessibility"]
        );
        assert!(suggest("x").is_empty());
        assert!(suggest("\"rust").is_empty());
        assert!(suggest(&"a".repeat(81)).is_empty());
    }
}
