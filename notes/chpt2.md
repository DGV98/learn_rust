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

``` rust
println!("You guessed: {}")
```
Curly brackets can be used to format a string. 

## Crates

When adding a package (crate) to a project using the cargo.toml file, cargo checks
the `[dependencies]` section and downloads any creates  that aren't downloaded when running
cargo build. Cargo fetches the latest versions from the registry, a copy of data from 
[Crates.io](https://crates.io/).
Cargo creates the cargo.lock file to make sure that you are able to reproduce your project.

If you want to update your dependencies run

``` bash
cargo update
```
This will ignore the cargo.lock file. 

``` rust
rand::rng().random_range(1..=100)
```
rng stands for random number generator. Then call random_range method.
Range expression: `start..=end`. This is inclusive on both ends. 

If you don't know what your dependency is bringing into scope, each crate comes with
documentation with instructions for using it. Use `cargo doc --open` will build documentation for all the dependencies locally and open it in the browser. 

``` rust
Ordering::Less => println!("Too small!")
```
Ordering is an enum that comes from the standard library. It has variants Less, Greater,
and Equal, these are the three outcomes that are possible when comparing two values. 


``` rust
match ...
```

A match expression is made up of arms. An arm consists of a pattern to match against
and the code to run if the value fits the arm's pattern. 

``` rust
    let guess: u32 = guess
        .trim()
        .parse()
        .expect("Please type a number!")
```
Rust allows us to shadow the previous value of guess by letting us reuse the guess 
variable name. 

- `trim()` - eliminates any whitespace at the beginning and end
- `parse()` - converts a string to another type
- `:` - The colon after guess tells rust we'll annotate the variable's type. 

u32 is an unsigned, 32 bit integer. 