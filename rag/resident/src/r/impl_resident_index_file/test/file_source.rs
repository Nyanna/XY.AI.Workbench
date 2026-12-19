use super::FileSource;
#[test]
fn line_offsets_cover_crlf_blank_lines_and_no_final_newline() {
    let text = "é\r\n\r\nlast".to_owned();
    let source = FileSource {
        root: "/documents".to_owned(),
        path: "test.txt".to_owned(),
        len: text.len(),
        text,
        mtime: (12, 34),
    };
    let offsets = source.line_offsets();
    assert_eq!(offsets, [0, 4, 6, 10]);
    for (lines, expected) in [
        (1..2, "é\r\n"),
        (2..3, "\r\n"),
        (3..4, "last"),
        (1..4, source.text.as_str()),
    ] {
        let meta = source.chunk_meta(lines.clone(), 0, &offsets).unwrap();
        assert_eq!(meta.line_start as usize..meta.line_end as usize, lines);
        assert_eq!(
            & source.text[meta.byte_start as usize..meta.byte_end as usize], expected
        );
    }
}
#[test]
fn detached_source_keeps_chunk_metadata_without_the_text() {
    let text = "one\ntwo\n".to_owned();
    let source = FileSource {
        root: "/documents".to_owned(),
        path: "test.txt".to_owned(),
        len: text.len(),
        text,
        mtime: (1, 2),
    };
    let offsets = source.line_offsets();
    let detached = source.detached();
    assert!(detached.text.is_empty());
    let expected = source.chunk_meta(1..3, 0, &offsets).unwrap();
    let meta = detached.chunk_meta(1..3, 0, &offsets).unwrap();
    assert_eq!(meta.file_len, expected.file_len);
    assert_eq!(meta.byte_end, expected.byte_end);
    assert_eq!(meta.path, expected.path);
}
