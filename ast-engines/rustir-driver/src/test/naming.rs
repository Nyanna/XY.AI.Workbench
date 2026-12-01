use super::*;

#[test]
fn inherent_impl_is_named_after_its_target() {
    assert_eq!(impl_name("impl ", "Foo"), "impl Foo");
}

#[test]
fn generics_are_not_part_of_the_name() {
    assert_eq!(impl_name("impl<T: Clone> ", "Foo<T>"), "impl Foo<T>");
}

#[test]
fn trait_impl_names_trait_and_target() {
    assert_eq!(
        impl_name("impl fmt::Display for ", "Foo"), "impl fmt::Display for Foo"
    );
}

#[test]
fn trait_arguments_distinguish_impls() {
    assert_ne!(
        impl_name("impl From<A> for ", "Foo"), impl_name("impl From<B> for ", "Foo")
    );
}

#[test]
fn nested_generics_and_arrows_are_skipped() {
    let head = "impl<F: Fn(u8) -> Vec<u8>, const N: usize> Tr<N> for ";
    assert_eq!(impl_name(head, "Foo"), "impl Tr<N> for Foo");
}

#[test]
fn whitespace_is_normalised() {
    assert_eq!(
        impl_name("impl\n    Tr<\n  A>  for ", "Foo <\n A >"), "impl Tr< A> for Foo < A >"
    );
}

#[test]
fn negative_marker_is_dropped() {
    assert_eq!(impl_name("impl !Send for ", "Foo"), "impl Send for Foo");
}
