use crate::g::task_spec::TaskSpec;
use crate::h::task_resolver::TaskResolver;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::search_task::search_task;
use crate::t::resident_fixtures::task_handle::task_handle;
use crate::t::resident_fixtures::write_request::write_request;
use crate::t::resident_resolver::ResidentResolver;

#[test]
fn resolve_returns_the_task_spec() {
    let resolver = ResidentResolver::new();
    let embed = embed_task(&["a"], Some(write_request(1)));
    let (_, spec) = resolver.resolve(&task_handle(embed.clone()), &embed);
    let TaskSpec::Embedding { target_index, .. } = spec else {
        panic!("expected an embedding spec");
    };
    assert_eq!(target_index.map(|i| i.0), Some("docs".to_string()));
    let search = search_task(2);
    let (_, spec) = resolver.resolve(&task_handle(search.clone()), &search);
    let TaskSpec::Similarity(similarity) = spec else {
        panic!("expected a similarity spec");
    };
    assert_eq!(similarity.params.top_k, 2);
}
