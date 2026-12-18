use super::FileSource;
#[test]
fn line_offsets_cover_crlf_blank_lines_and_no_final_newline() {
    let source = FileSource {
        root: "/documents".to_owned(),
        path: "test.txt".to_owned(),
        text: "é\r\n\r\nlast".to_owned(),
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
