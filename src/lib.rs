#![no_std]
extern crate alloc;

mod as_items;
mod into_items;
mod into_items_into;
mod into_items_with;
mod item_count;
mod macros;
mod single;

pub use as_items::AsItems;
pub use into_items::IntoItems;
pub use into_items_into::IntoItemsInto;
pub use into_items_with::IntoItemsWith;
pub use item_count::ItemCount;

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::{
        fmt::Display,
        format,
        string::{String, ToString},
        vec,
        vec::Vec,
    };

    #[allow(dead_code)]
    struct Item(String);

    impl<T: Display> From<T> for Item {
        fn from(value: T) -> Self {
            Item(value.to_string())
        }
    }

    #[test]
    fn into_items() {
        fn accepts(_: impl IntoItems<Item>) {}

        // Singles
        accepts("literal");
        accepts(alloc::string::String::from("owned"));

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
    fn into_items_into() {
        struct IntoItem(String);

        impl From<IntoItem> for Item {
            fn from(value: IntoItem) -> Self {
                Item(value.0)
            }
        }

        impl IntoItemsInto<Item> for IntoItem {
            fn into_items_into(self) -> impl ExactSizeIterator<Item = Item> {
                core::iter::once(self.into())
            }
        }

        fn accepts(_: impl IntoItemsInto<Item>) {}

        // Into
        accepts((IntoItem("owned".into()),));
        accepts(IntoItem("owned".into()));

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
    fn as_items() {
        fn accepts(_: &impl AsItems<str>) {}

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
    fn into_items_with() {
        struct Prefix(String);

        impl IntoItemsWith<String, Prefix> for &str {
            fn into_items_with(self, ctx: &Prefix) -> impl Iterator<Item = String> {
                core::iter::once(format!("{}{}", ctx.0, self))
            }
        }

        fn accepts(_: impl IntoItemsWith<String, Prefix>) {}

        let ctx = Prefix("tag:".into());

        // Singles
        accepts("a");

        // Collections
        accepts(vec!["a", "b"]);
        accepts(["a", "b"]);
        accepts(Some("a"));

        // Nested collections
        accepts(vec![vec!["a"], vec!["b", "c"]]);
        accepts(("a", vec!["b", "c"], ["d", "e"]));
        accepts(Some(vec!["a", "b"]));

        // Verify values
        let items: Vec<_> = ("x", vec!["y", "z"]).into_items_with(&ctx).collect();
        assert_eq!(items, ["tag:x", "tag:y", "tag:z"]);
    }

    #[test]
    fn into_items_with_custom_type() {
        struct Db<'a>(Vec<(u32, &'a str)>);
        struct UserId(u32);
        struct User<'a>(&'a str);

        impl<'a> IntoItemsWith<User<'a>, Db<'a>> for UserId {
            fn into_items_with(self, ctx: &Db<'a>) -> impl Iterator<Item = User<'a>> {
                let name = ctx.0.iter().find(|(id, _)| *id == self.0).unwrap().1;
                core::iter::once(User(name))
            }
        }

        let db = Db(vec![(1, "Alice"), (2, "Bob"), (3, "Eve")]);
        let names: Vec<_> = (UserId(1), vec![UserId(3), UserId(2)])
            .into_items_with(&db)
            .map(|u| u.0)
            .collect();
        assert_eq!(names, ["Alice", "Eve", "Bob"]);
    }

    #[test]
    fn item_count() {
        // Singles
        assert_eq!("a".item_count(), 1);
        assert_eq!(42i32.item_count(), 1);

        // Collections
        assert_eq!(vec!["a", "b", "c"].item_count(), 3);
        assert_eq!(["a", "b"].item_count(), 2);
        assert_eq!(Some("a").item_count(), 1);
        assert_eq!(None::<&str>.item_count(), 0);

        // Nested
        assert_eq!(vec![vec!["a"], vec!["b", "c"]].item_count(), 3);
        assert_eq!(("a", vec!["b", "c"], Some("d")).item_count(), 4);
        assert_eq!((vec!["a", "b"], None::<&str>, ["c"]).item_count(), 3);

        // Slice
        assert_eq!(["a", "b", "c"][..].item_count(), 3);
    }

    #[test]
    fn as_items_custom_type() {
        #[allow(dead_code)]
        struct Field<'a>(&'a str);

        impl_as_items!(['b] Field<'b>);

        fn accepts<'a>(_: &impl AsItems<Field<'a>>) {}

        let data = (vec![Field("name"), Field("age")], Some(Field("email")));
        accepts(&data);
    }
}
