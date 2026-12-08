# Chapter 5: Using Structs to Structure Related Data

A _struct_, or structure, is a custom data type that lets you package together
and name multiple related values that make up a meaningful group. Similar to OOP

_Structs_ and _Enums_ are the building blocks for creating new types in your
programs domain, to take advantage of Rust's compile time type checking.

## Defining and Instantiating Structs

Structs are similar to tuples, in that they both hold multiple related values.
In a struct, you name each piece of data. No need to rely on order of data to
specify or access the values of an instance.

The names and types of the pieces of data are called _fields_.

```rust
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}
```

After the struct is defined, you can create an instance by specifying concrete
values for each of the fields.

```rust
fn main() {
    let mut user1 = User {
        active: true,
        username: String::from("someusername"),
        email: String::from("someone@email.com"),
        sign_in_count: 1,
    }
    user1.email = String::from("someother@email.com")
}
```

To get a value from a struct, use dot notation. Note to change a field, the
whole instance must be mutable.

### Field Init Shorthand for Instantiating Structs

There no need for repetition in creating a builder function for a struct. I.E.:

```rust
fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username, // note here we did not need to write username:username
        email, // note here we did not need to write email:email
        sign_in_count: 1,
    }
}
```

Since the email field and the email parameter have the same name, we only need
to write one.

### Struct Update

You can also use struct update syntax. Lets say you want to instantiate a new
user with the same values as the original user. You can use:

```rust
fn main() {
    // --snip--

    let user2 = User {
        email: String::from("another@example.com"),
        ..user1
    };
}
```

Since the username was moved to this instance, we would no longer be able to use
user1, since `String` in the username field of user1 was moved into user2 (user2
has ownership).

### Creating Different Types w/ tuple structs

Rust also supports structs that look similar to tuples, called _tuple structs_.
These structs have the added meaning the struct name provides, but don't have
names associated with their fields, just the types in the fields.

Example:

```rust
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);

fn main() {
    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);
}
```

Note that the black and origin values are of different types. ==Each struct you
define is its own type, even if the fields within the struct have the same
type==

### Unit Like Structs

These are structs with no fields. These are useful when you want to implement a
trait on a type but don't have any data that you want to store in the type
itself.

```rust
struct AlwaysEqual;

fn main() {
    let subject = AlwaysEqual;
}
```

## An Example Program Using Structs

## Methods
