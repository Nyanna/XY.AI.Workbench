use proc_macro2::{TokenStream, TokenTree};
use proc_macro2::Delimiter::Parenthesis;
use proc_macro2::TokenTree::{Group, Ident};
use std::mem::take;
pub fn conjoin<'a>(predicates: impl IntoIterator<Item = &'a str>) -> Option<String> {
    let mut terms = Vec::new();
    let mut has_predicate = false;
    for predicate in predicates {
        has_predicate = true;
        match predicate.parse::<TokenStream>() {
            Ok(tokens) => collect_terms(tokens, &mut terms),
            Err(_) => push_unique(predicate.to_owned(), &mut terms),
        }
    }
    match terms.as_slice() {
        [] if !has_predicate => None,
        [only] => Some(only.clone()),
        _ => Some(format!("all({})", terms.join(", "))),
    }
}
pub fn without_test(predicate: &str) -> Option<String> {
    let Ok(tokens) = predicate.parse() else {
        return Some(predicate.to_owned());
    };
    let mut terms = Vec::new();
    collect_terms(tokens, &mut terms);
    if !terms.iter().any(|term| term == "test") {
        return Some(predicate.to_owned());
    }
    terms.retain(|term| term != "test");
    match terms.as_slice() {
        [] => None,
        [only] => Some(only.clone()),
        _ => Some(format!("all({})", terms.join(", "))),
    }
}
fn collect_terms(tokens: TokenStream, terms: &mut Vec<String>) {
    if let Some(children) = all_children(&tokens) {
        for child in children {
            collect_terms(child, terms);
        }
    } else {
        push_unique(tokens.to_string(), terms);
    }
}
fn all_children(tokens: &TokenStream) -> Option<Vec<TokenStream>> {
    let mut tokens = tokens.clone().into_iter();
    let (Some(Ident(name)), Some(Group(group)), None) = (
        tokens.next(),
        tokens.next(),
        tokens.next(),
    ) else {
        return None;
    };
    if name != "all" || group.delimiter() != Parenthesis {
        return None;
    }
    let mut children = Vec::new();
    let mut child = TokenStream::new();
    for token in group.stream() {
        if matches!(& token, TokenTree::Punct(punct) if punct.as_char() == ',') {
            if child.is_empty() {
                return None;
            }
            children.push(take(&mut child));
        } else {
            child.extend([token]);
        }
    }
    if !child.is_empty() {
        children.push(child);
    }
    Some(children)
}
fn push_unique(term: String, terms: &mut Vec<String>) {
    if !terms.contains(&term) {
        terms.push(term);
    }
}
#[cfg(test)]
#[path = "test/cfg.rs"]
mod tests;
