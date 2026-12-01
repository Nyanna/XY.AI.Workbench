use crate::a::multi_vector_config::MultiVectorConfig;
use crate::a::multi_vector_schema::MultiVectorSchema;
use std::string::ToString;

#[test]
fn from_config_copies_values() {
    let cfg = MultiVectorConfig {
        max_query_len: 32,
        max_document_len: 180,
        query_marker: "[Q]".to_string(),
        document_marker: "[D]".to_string(),
        dimension: 128,
        skiplist: vec![".".to_string()],
    };
    let schema = MultiVectorSchema::from_config(&cfg, 103);
    assert_eq!(
        schema, MultiVectorSchema { query_marker : "[Q]".to_string(), document_marker :
        "[D]".to_string(), max_query_len : 32, max_document_len : 180, mask_token_id :
        103, }
    );
}
