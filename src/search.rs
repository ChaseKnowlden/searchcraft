use std::collections::HashSet;

pub struct Document<'a> {
    pub title: &'a str,
    pub url: &'a str,
    pub summary: &'a str,
}

pub fn find(query: &str) -> Vec<Document<'static>> {
    let normalized = query.to_lowercase();
    let terms: HashSet<_> = words(&normalized).collect();
    if terms.is_empty() {
        return Vec::new();
    }

    let mut urls = HashSet::new();
    let mut matches = Vec::new();
    for line in include_str!("../data/documents.tsv").lines() {
        let mut fields = line.splitn(3, '\t');
        let (Some(url), Some(title), Some(summary)) = (fields.next(), fields.next(), fields.next())
        else {
            continue;
        };

        if !urls.insert(url) {
            continue;
        }

        let title_text = title.to_lowercase();
        let summary_text = summary.to_lowercase();
        let title_words: HashSet<_> = words(&title_text).collect();
        let summary_words: HashSet<_> = words(&summary_text).collect();
        if terms
            .iter()
            .all(|term| title_words.contains(term) || summary_words.contains(term))
        {
            let score = terms
                .iter()
                .filter(|term| title_words.contains(*term))
                .count();
            matches.push((
                score,
                Document {
                    title,
                    url,
                    summary,
                },
            ));
        }
    }

    matches.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
    matches.into_iter().map(|(_, document)| document).collect()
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
        let results = find("RUST");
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
        assert_eq!(find("Québec city")[0].title, "Québec City");
        assert!(find("rust telescope").is_empty());
        assert!(find("!!!").is_empty());
    }
}
