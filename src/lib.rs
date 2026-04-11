mod as_items;
mod flat;
mod items;
mod macros;
mod single;

pub use as_items::AsItems;
pub use flat::FlattenIntoItems;
pub use items::IntoItems;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exp_foo() {
        #[derive(Debug)]
        struct Foo(String);

        impl<T> From<T> for Foo
        where
            T: std::fmt::Display,
        {
            fn from(value: T) -> Self {
                Foo(value.to_string())
            }
        }

        fn exp(x: impl IntoItems<Foo>) {
            println!("{:?}", x.into_items().collect::<Vec<_>>());
        }
        exp(("Hello", "World".to_string()));
        exp(("Hello",));
        exp("Hello");
        exp(["Hello", "World"]);
        exp(if true { Some("Hello") } else { None });
        exp(&["Hello", "World"][..]);
        exp(&["Hello", "World"]);
        exp(vec!["Hello", "World"]);

        fn flex(x: impl FlattenIntoItems<Foo>) {
            println!("{:?}", x.flatten_into_items().collect::<Vec<_>>());
        }
        flex(("Hello", "World".to_string(), ["a", "b", "c"]));
        flex(("Hello",));
        flex("Hello");
        flex(["Hello", "World"]);
        flex(if true { Some("Hello") } else { None });
        flex(vec!["Hello", "World"]);
    }

    struct Bar<T>(T);
    impl<T> From<T> for Bar<T> {
        fn from(value: T) -> Self {
            Bar(value)
        }
    }

    #[test]
    fn bar() {
        fn exp(_: impl IntoItems<Bar<String>>) {}
        exp(("Hello".to_string(), "World".to_string()));
        exp(("Hello".to_string(),));
        exp("Hello".to_string());
    }

    struct Baz<'a>(&'a str);
    impl<'a> From<&'a str> for Baz<'a> {
        fn from(value: &'a str) -> Self {
            Baz(value)
        }
    }

    #[test]
    fn baz() {
        fn exp<'a>(_: impl IntoItems<Baz<'a>>) {}
        exp(("Hello", "World"));
        exp(("Hello",));
        exp("Hello");
    }

    struct Other;
    struct Other1;

    impl IntoItems<Other> for Other1 {
        fn into_items(self) -> impl ExactSizeIterator<Item = Other> {
            std::iter::once(Other)
        }
    }

    impl From<Other1> for Other {
        fn from(value: Other1) -> Self {
            Other
        }
    }

    #[test]
    fn other() {
        fn exp<'a>(_: impl IntoItems<Other>) {}
        exp(Other1);
    }

    #[test]
    fn as_items() {
        struct CustomId(String);

        impl AsRef<str> for CustomId {
            fn as_ref(&self) -> &str {
                &self.0
            }
        }

        fn exp<'a>(_: &'a impl AsItems<'a, str>) {}

        let heap_string = String::from("Heap Allocated");
        let data_tree = (
            "Static Literal",
            &heap_string,
            vec!["Inside", "A", "Vec"],
            Some("Inside an Option"),
        );
        exp(&data_tree);
    }
}
