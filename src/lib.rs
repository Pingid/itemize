mod as_items;
mod into_items;
mod into_items_flat;
mod macros;
mod single;

pub use as_items::AsItems;
pub use into_items::IntoItems;
pub use into_items_flat::IntoItemsFlat;

#[cfg(test)]
mod tests {
    use super::*;

    struct Item(String);

    impl<T: std::fmt::Display> From<T> for Item {
        fn from(value: T) -> Self {
            Item(value.to_string())
        }
    }

    #[test]
    fn into_items() {
        fn accepts(_: impl IntoItems<Item>) {}

        // Singles
        accepts("literal");
        accepts(String::from("owned"));
        accepts(42i32);

        // Collections
        accepts(vec!["a", "b"]);
        accepts(["a", "b"]);
        accepts(Some("a"));
        accepts(&["a", "b"][..]);
        accepts(&["a", "b"]);

        // Tuples (heterogeneous)
        accepts(("a",));
        accepts(("a", String::from("b")));
        accepts(("a", "b", "c", "d"));

        // Conditional
        accepts(if true { Some("a") } else { None });
    }

    #[test]
    fn flatten_into_items() {
        fn accepts(_: impl IntoItemsFlat<Item>) {}

        // Singles
        accepts("literal");
        accepts(String::from("owned"));

        // Flat collections
        accepts(vec!["a", "b"]);
        accepts(["a", "b"]);
        accepts(Some("a"));

        // Nested collections
        accepts(vec![vec!["a"], vec!["b", "c"]]);
        accepts(("a", vec!["b", "c"], ["d", "e"]));
        accepts(Some(vec!["a", "b"]));
    }

    #[test]
    fn as_items() {
        fn accepts<'a>(_: &'a impl AsItems<'a, str>) {}

        // Singles
        accepts(&"literal");
        accepts(&String::from("owned"));

        // Ref to owned
        let s = String::from("owned");
        accepts(&&s);

        // Collections
        accepts(&vec!["a", "b"]);
        accepts(&["a", "b"]);
        accepts(&Some("a"));
        accepts(&&["a", "b"][..]);

        // Tuple (heterogeneous)
        accepts(&("a", &s, vec!["b"], Some("c")));
    }

    #[test]
    fn as_items_custom_type() {
        struct Field<'a>(&'a str);

        impl<'a, 'b: 'a> AsItems<'a, Field<'b>> for Field<'b> {
            fn as_items(&'a self) -> impl Iterator<Item = &'a Field<'b>> {
                std::iter::once(self)
            }
        }

        fn accepts<'a>(_: &'a impl AsItems<'a, Field<'a>>) {}

        let data = (vec![Field("name"), Field("age")], Some(Field("email")));
        accepts(&data);
    }
}
