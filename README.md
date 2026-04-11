# itemize

`itemize` provides a suite of traits that allow you to treat a vast range of types—from single values to deeply nested, heterogeneous collections—uniformly as iterators.

It is designed to help you build ergonomic function APIs, particularly when constructing tree-like data structures, documents, or ASTs where users frequently mix single items, optional items, and lists of items.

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

#[derive(Debug)]
pub enum Doc {
    H1(Box<Doc>),
    P(Box<Doc>),
    Text(String),
    Bold(Box<Doc>),
    Block(Vec<Doc>),
}

// Blanket impl works for this demo but likely would conflict real world
impl<T: ToString> From<T> for Doc {
    fn from(value: T) -> Self {
        Doc::Text(value.to_string())
    }
}

// Our builder functions utilizing IntoItems
fn doc(items: impl IntoItems<Doc>) -> Doc {
    Doc::Block(items.into_items().collect())
}
fn h1(items: impl IntoItems<Doc>) -> Doc {
    Doc::H1(Box::new(doc(items)))
}
fn p(items: impl IntoItems<Doc>) -> Doc {
    Doc::P(Box::new(doc(items)))
}
fn bold(items: impl IntoItems<Doc>) -> Doc {
    Doc::Bold(Box::new(doc(items)))
}


// Erganomic api for building document ast
let my_document = doc((
    h1("Hello, world!"),
    p((
        "This is a paragraph with numbers: ", 10, " and ", 300, ". ",
        bold("This is bold text.")
    )),
));

println!("{:#?}", my_document);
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

// AST where string identifiers borrow their data from
// an external allocator (the Arena), hence the lifetime `'a`.
#[derive(Debug)]
enum Ast<'a> {
    Ident(&'a str),
    Literal(i32),
}

// This is our leaky external state. In a real app, this would use `bumpalo::Bump`.
struct Arena {}
impl Arena {
    fn alloc<'a>(&'a self, s: &str) -> &'a str {
        Box::leak(s.to_string().into_boxed_str())
    }
}

// Implementing the Conversion for Strings to Ast::Ident
impl<'a> ToItemsWith<Ast<'a>, &'a Arena> for &str {
    fn to_items_with(self, ctx: &&'a Arena) -> impl Iterator<Item = Ast<'a>> {
        core::iter::once(Ast::Ident((*ctx).alloc(self)))
    }
}

// Implementing the Conversion for Integers to Ast::Literal
impl<'a> ToItemsWith<Ast<'a>, &'a Arena> for i32 {
    fn to_items_with(self, _: &&'a Arena) -> impl Iterator<Item = Ast<'a>> {
        core::iter::once(Ast::Literal(self))
    }
}

// Consumer API
fn resolve<'a>(ctx: &'a Arena, items: impl ToItemsWith<Ast<'a>, &'a Arena>) -> Vec<Ast<'a>> {
    items.to_items_with(&ctx).collect()
}

let ctx = Arena {};
resolve(&ctx, (1, "a", vec![2, 3]));
// returns vec![Ast::Literal(1), Ast::Ident("a"), Ast::Literal(2), Ast::Literal(3)]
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

The traits in this library have blanket implementations for primitives, standard collections, and common wrapper types. When you define your own domain types (like AST nodes or custom wrappers), the compiler can't automatically know they should be treated as single, leaf-level items — so you need to opt them in.

### Using the `impl_items!` Macro

The [`impl_items!`] macro saves you from writing repetitive one-liner trait implementations by hand. It generates the standard "single item" implementation for each trait — the type yields itself as one item, counts as 1, etc.

```rust
use itemize::{impl_items, ToItems};

struct Literal(i32);
struct Ident<'a>(&'a str);

// Use square brackets to declare lifetimes or generics: ['a] Type<'a>
impl_items!(ToItems for Literal, ['a] Ident<'a>);

// Now your types seamlessly integrate with the itemize ecosystem
for item in Literal(5).to_items() {}

let mixed_data = (Some(Ident("Alice")), vec![Ident("Bob"), Ident("Charlie")]);
for item in mixed_data.to_items() {}

```

> **Why can't the library do this automatically?** The library uses blanket impls internally (e.g., to flatten `Vec<Option<T>>`). Rust's orphan rule and trait coherence prevent a single blanket impl like `impl<T> ToItems<T> for T` from coexisting with the collection impls without causing `E0119` conflicts. The macro sidesteps this by generating discrete, non-overlapping impls for each type you specify.

### Generics Syntax

If your type has lifetimes or generic parameters, wrap them in square brackets before the type:

```rust,ignore
impl_items!(['a] Ident<'a>);
impl_items!(['a, T] MyStruct<'a, T>);
```

### Manual Implementation

This is the equivalent of `impl_items!(ToItems for Literal)`:

```rust
use itemize::ToItems;

struct Literal(i32);

impl ToItems<Literal> for Literal {
    fn to_items(self) -> impl Iterator<Item = Literal> {
        core::iter::once(self)
    }
}
```
