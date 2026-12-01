# Chapter 2

In this chapter, it is mostly building. They build a guessing game in the book.

``` rust
use std::io;
```
This line brings in the input/output library into scope. The `io` library comes from
the standard library, `std`. Rust has a set of items defined in the standard library
that it brings into the scope of every program, called the prelude. 
More on this [here](https://doc.rust-lang.org/std/prelude/index.html)


``` rust
fn main() {}
```
The entry point of any rust program.


``` rust
println!()
```
This is a macro that prints a string to the screen.

``` rust
let mut guess = String::new();
```
*let* creates a variable in this line. variables are immutable by default in Rust. 
To make it mutable, we use the *mut* keyword.
String is a string type provided by the standard library that is a growable, UTF-8 encoded bit of text.
The `::` syntax indicates that `new` is an associated function of the String type. 
An *associated function* is a function thats implemented on a type. 

``` rust
io::stdin()
    .read_line(&mut guess)
```

The `stdin` function returns an instance of the Stdin which is a type that represents
a handle to the standard input for your terminal.

`.read_line(&mut guess)` calls the read_line method, and appends to the guess variable.

The `&` indicates that this argument is a reference. References are immutable by default. 
That is why it is `&mut guess` and **not** `&guess`.

``` rust
.expect("Failed to read line.")
```
read_line returns a `Result` value, which is an enumeration (enum). An enum is a type that
can be in one of multiple possible states. `Result` can be either Ok or Err.

If you don't call expect, you will get a warning. 
