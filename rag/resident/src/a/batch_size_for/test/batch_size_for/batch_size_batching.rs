use crate::a::batch_size_for::a::class_deadline::ClassDeadline;
use crate::a::batch_size_for::batch_size_for::batch_size_for;
use std::option::Option::None;
use std::option::Option::Some;
use std::time::Duration;

#[test]
fn batch_sizeBatching() {
    let none = ClassDeadline {
        max_batch_duration: None,
        cost_per_token: Duration::from_micros(1),
    };
    assert_eq!(batch_size_for(1024, 128, & none), 8);
    assert_eq!(batch_size_for(10, 128, & none), 1);
    assert_eq!(batch_size_for(10, 0, & none), 1);
    let d = ClassDeadline {
        max_batch_duration: Some(Duration::from_micros(300)),
        cost_per_token: Duration::from_micros(1),
    };
    assert_eq!(batch_size_for(1024, 32, & d), 9);
    assert_eq!(batch_size_for(1024, 512, & d), 1);
}
