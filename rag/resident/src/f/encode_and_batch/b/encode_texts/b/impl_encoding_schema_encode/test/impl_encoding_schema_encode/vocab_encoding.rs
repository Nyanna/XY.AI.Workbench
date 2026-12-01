#[cfg(test)]
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::cls::CLS;

pub(crate) const VOCABEncoding: [(&str, u32); 10] = [
    ("[UNK]", 0),
    ("[PAD]", 1),
    ("hello", 2),
    ("world", 3),
    ("query", 4),
    ("passage", 5),
    (":", 6),
    ("Q", 7),
    ("P", 8),
    ("[CLS]", CLS),
];
