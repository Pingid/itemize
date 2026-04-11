# itemize

`itemize` provides a suite of traits that allow you to treat a vast range of types—from single values to deeply nested, heterogeneous collections—uniformly as iterators.

It is designed to help you build **highly ergonomic function APIs**, particularly when constructing tree-like data structures, documents, or ASTs where users frequently mix single items, optional items, and lists of items.

Supports `#[no_std]` (requires `alloc`).

[![CI](https://github.com/Pingid/itemize/workflows/CI/badge.svg)](https://github.com/Pingid/itemize/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/itemize.svg)](https://crates.io/crates/itemize)
[![Documentation](https://docs.rs/itemize/badge.svg)](https://docs.rs/itemize)
[![License](https://img.shields.io/crates/l/itemize.svg)](https://github.com/Pingid/itemize#license)

---

## Quick Start

By using [`ToItems`], your function can accept almost anything seamlessly.

```rust
use itemize::ToItems;

fn process_items<'a>(items: impl ToItems<&'a str>) {
    for item in items.to_items() {
        println!("- {item}");
    }
}

// Single items
process_items("apple");
process_items(Some("cherry"));
process_items(Ok::<_, ()>("kiwi"));

// Standard collections
process_items(vec!["apple", "banana"]);
process_items(["apple", "banana"]);

// Nested, heterogeneous tuples
process_items((
    "apple",
    vec!["banana", "cherry"],
    Some("date"),
    ["elderberry", "fig"]
));
```

## Core Traits

`itemize` splits its functionality into specific traits depending on your borrowing, mapping, and counting needs:

### [`ToItems<T>`]

Consumes the input to yield items of type `T`.

### [`IntoItems<T>`]

Automatically calls `.into()` on the inner elements before yielding them.

```rust
use itemize::IntoItems;

enum Ast {
    String(String),
    Int(isize),
    Null
}

impl From<isize> for Ast {
    fn from(value: isize) -> Self {
        Ast::Int(value)
    }
}

impl From<&str> for Ast {
    fn from(value: &str) -> Self {
        Ast::String(value.to_string())
    }
}

fn resolve(items: impl IntoItems<Ast>) -> Vec<Ast> {
    items.into_items().collect()
}

// Automatically converts both the integer and the string slice into `Ast` nodes.
resolve((10, "foo", Ast::Null));
```

### [`AsItems<T>`]

Iterates over _references_ to items (`&T`) without consuming the underlying collections.

```rust
use itemize::AsItems;

fn analyze(items: &impl AsItems<str>) {
    for item in items.as_items() {
        // item is &'a str
    }
}

let data = ("title", vec!["subtitle_1", "subtitle_2"]);
analyze(&data);
```

### [`ToItemsWith<T, Ctx>`]

Allows items to be resolved or transformed using an external context block. This is useful in ASTs or database-like structures where an ID needs to be mapped to a concrete value during iteration, or when inputs need to be resolved through an allocator.

```rust
use itemize::ToItemsWith;

#[derive(Debug)]
enum Ast<'a> {
    Ident(&'a str),
    Literal(i32),
}

struct Arena {}
impl Arena {
    fn alloc<'a>(&'a self, s: &str) -> &'a str {
        Box::leak(s.to_string().into_boxed_str())
    }
}

impl<'a> ToItemsWith<Ast<'a>, &'a Arena> for &str {
    fn to_items_with(self, ctx: &&'a Arena) -> impl Iterator<Item = Ast<'a>> {
        core::iter::once(Ast::Ident((*ctx).alloc(self)))
    }
}

impl<'a> ToItemsWith<Ast<'a>, &'a Arena> for i32 {
    fn to_items_with(self, _: &&'a Arena) -> impl Iterator<Item = Ast<'a>> {
        core::iter::once(Ast::Literal(self))
    }
}

fn resolve<'a>(ctx: &'a Arena, items: impl ToItemsWith<Ast<'a>, &'a Arena>) {
    for ast in items.to_items_with(&ctx) {
        //
    }
}


let ctx = Arena {};
resolve(&ctx, (1, "a", vec![2, 3]));
resolve(&ctx, ["b", "c"]);

```

### [`ItemCount`]

Before iterating, you might need to pre-allocate space. `ItemCount` traverses the exact same nested structures to give you the total number of underlying items.

```rust
use itemize::ItemCount;

let tree = ("a", vec!["b", "c"], Some("d"), None::<&str>);
assert_eq!(tree.item_count(), 4);
```

---

## Supporting Custom Types

Because this library relies on deep, recursive trait resolution (e.g., automatically flattening `Vec<Option<T>>`), it uses blanket implementations under the hood.

Due to Rust's **Orphan Rule** and **Coherence constraints**, exposing a blanket trait (like `impl<T> AsItems for T`) prevents downstream users from safely implementing the trait for references of their own types.

To solve this safely while keeping the API ergonomic, this library uses a **discrete implementation strategy** via macros. Instead of fighting the trait solver, you can explicitly opt your domain types (like AST nodes or custom wrappers) into the flattening engine.

### Using the Macros

You can use the [`impl_items!`] macro to generate the exact implementations your types need, completely avoiding generic overlap.

```rust
use itemize::{impl_items, ToItems};

struct Ident<'a>(&'a str);
struct Literal(i32);

// Note: Use square brackets for lifetimes/generics, e.g., ['a] Type<'a>
impl_items!(ToItems for Literal, ['a] Ident<'a>);

for item in Literal(5).to_items() {}

let mixed_data = (Some(Ident("Alice")), vec![Ident("Bob"), Ident("Charlie")]);
for item in mixed_data.to_items() {}

```

Omitting the trait name implements **all** `itemize` traits for the specified types:

```rust,ignore
impl_items!(
    Literal,
    ['a] Ident<'a>
);
```

### Manual Implementation

You can also avoid the macro and implement the traits yourself. This is the exact equivalent to `impl_items!(ToItems for Literal)`:

```rust
use itemize::ToItems;

struct Literal(i32);

impl ToItems<Literal> for Literal {
    fn to_items(self) -> impl Iterator<Item = Literal> {
        core::iter::once(self)
    }
}
```
