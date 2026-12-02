# Chapter 3

## Variables and Mutability
- Variables are immutable
- Compile time errors when attempting to change a value that is designated as immutable
- Adding `mut` in front of the variable name allows them to be mutable

### Declaring Constants
Constants are values that are bound to a name and are not allowed to change.
You are not allowed to use mut with constants. Always immutable. The type of the
value must be annotated. Instead of `let`, use `const`.

The naming convention for constants is all capital letters delimited by _

### Shadowing
You can declare a new variable with the same name as a previous variable.
"In effect, the second variable overshadows the first, taking any uses of the
variable name to itself until either it itself is shadowed or the scope ends." - from the book

It is different from mut as we would get a compile time error if we accidentally try to reassign
to the variable without using the let keyword. The other difference is that we can change
the type of the variable using let and shadowing the previous value.

``` rust
let mut spaces = "    ";
spaces = spaces.len();
```
We would get a compile time error in the above case.

## Data Types
Rust is statically typed, it must know types of all variables at compile time.

### Scalar Types
Represents a single value. There are four primary scalar types:

- integers
- floating point numbers
- Booleans
- characters

#### Integer Types
A number without a fractional component.

![alt text](image.png)

`isize` and `usize` types depend on the architecture of the computer your program is running on.
There are different types of number literals:

- Decimal: 98_222
- Hex: 0xff
- Octal: 0o77
- Binary: 0b1111_0000
- Byte (u8 only): b'A'

Integer's can overflow, in release mode, Rust performs two's complement wrapping.


#### Floating Point Types
For floats, there exists two types:

- f32
- f64

#### Numeric Operations
Rust supports basic mathematical operations. Addition, subtraction, division, multiplication
remainder (%)

#### Boolean Type
true or false, boolean types are one byte in size.

#### The Character Type
Char type is 4 bytes in size and we specify them with '', single quotes

### Compound Types
Compound types can group multiple values into one type. Two primitive compound types:

- tuples
- arrays

#### Tuple



## Functions
For the expressions that return from functions, dont forget to take out the
semicolon

## Control Flow
Conditions on if statements must be booleans, unlike python or js where things
can be falsy.

Blocks of code associated with the coniditions in if expressions are sometimes
called arms, just like the arms in `match` expression.

You can use if in a `let` statement, but the results of all the arms of the
conditional statement must be of the same type.

The `loop` keyword is used to loop over and over again until it is explicitly
stopped.

`break` to break out of the loop. `continue` to skip over any remaining code
in the iteration and go to the next iteration.

You can return an expression after the break such as:

``` rust
fn main() {
    let mut counter = 0;

    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2;
        }
    };

    println!("The result is {result}");
}
```
You can also return from a loop, break exits the current loop, return always
exits the current function.

Loop labels allows you to break or continue specifying which loop the keywords
apply to.

`while` loops also exist, where a condition must be true for a while loop to
continue executing.

You can also use a `for` loop to loop over the elements of a collection.

``` rust
fn main() {
    let a = [10, 20, 30, 40, 50];

    for element in a {
        println!("the value is: {element}");
    }
}
```


---

Notes on this chapter are on my laptop, you will have to merge the two branches
to avoid drift.






















