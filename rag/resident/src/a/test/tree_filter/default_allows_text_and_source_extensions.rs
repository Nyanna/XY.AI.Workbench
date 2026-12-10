use crate::a::tree_filter::TreeFilter;
use std::cmp::PartialEq;
use std::default::Default;
use std::iter::Iterator;

#[test]
fn default_allows_text_and_source_extensions() {
    let filter = TreeFilter::default();
    for allowed in ["rs", "md", "txt", "toml", "py", "json"] {
        assert!(filter.extensions.iter().any(|e| e == allowed), "missing {allowed}");
    }
    for denied in ["bin", "exe", "png", "so"] {
        assert!(!filter.extensions.iter().any(|e| e == denied), "unexpected {denied}");
    }
    for extension in &filter.extensions {
        assert!(!extension.starts_with('.'));
        assert_eq!(extension, &extension.to_lowercase());
    }
}
