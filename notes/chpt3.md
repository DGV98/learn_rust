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
A way of grouping a number of values with a variety of types into one compound type.
Fixed length, they cannot grow or shrink.

Can declare and destructure like the following example:

```rust
fn main() {
    let tup: (i32, f64, u8) = (500, 6.4, 1);
    let (x, y, z) = tup;
}
```

You can also access an element by using a period followed by the index `tup.1`, this would 
be equal to 6.4 in the tuple above. Empty tuples have a special name called a *unit*, denoted
(). Expressions implicitly return the unit value if they don't return any other value. 


#### Array Type
With an array, every element of an array must have the same type. Arrays in rust have a fixed
length. Denoted with square brackets - `[1, 2, 3, 4]`.

Arrays are useful when you want data allocated on the stack. 
An arrays type is denoted by square brackets with the type and the size delimited by ;
`[i32;5]`

You can also initialize an array to contain the same value for each element by specifying the value
followed by a semicolon and the length of the array: `[3;5]`

Index using square brackets like python.

## Functions

Style: snake case
parameters: variables that are a part of a functions signature
arguments: concrete values for the parameters
Must declare types for each parameter


### Statements and Expressions

- Statements: instructions that perform some action and do not return a value
- Expressions: Evaluate to a resultant value

Expressions do not include ending semicolons.


### Functions with return values

Must declare the type of a function after an arrow.
`fn five() -> i32 {5}`
You can return early from a function by using the return keyword and specifying a value.
Most functions return the last expression implicitly.

## Control Flow
Most common constructs that let you control the flow of execution are if and loops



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






















