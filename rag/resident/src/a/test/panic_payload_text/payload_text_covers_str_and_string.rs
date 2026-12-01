use crate::a::panic_payload_text::panic_payload_text;
use std::any::Any;
use std::boxed::Box;
use std::convert::AsRef;
use std::convert::From;
use std::marker::Send;
use std::option::Option::None;
use std::option::Option::Some;
use std::string::String;

#[test]
fn payload_text_covers_str_and_string() {
    let a: Box<dyn Any + Send> = Box::new("static text");
    let b: Box<dyn Any + Send> = Box::new(String::from("owned text"));
    let c: Box<dyn Any + Send> = Box::new(7u32);
    assert_eq!(panic_payload_text(a.as_ref()), Some("static text"));
    assert_eq!(panic_payload_text(b.as_ref()), Some("owned text"));
    assert_eq!(panic_payload_text(c.as_ref()), None);
}
