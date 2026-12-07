# Chapter 4

Ownership is how rust guarantees memory safety without needing a garbage
collector.

It is a set of rules that govern how a rust program manages memory.

## The stack and the heap

Both the stack and the heap are parts of memory available to the code
at runtime, but they are structured differently

stack - stores values in the order it gets them and removes values in the
    opposite order. Uses LIFO, (last in first out). Data that is stored on the
    stack must have a known size, fixed size. Data with an unknown size or a size that might change must be stored on the heap.

    item1 <- item2 <- item3 ->

heap - When putting data on the heap, you request a certain amount of space
    The allocator looks for an empty spot that is big enough, marks it as being
    in use, and returns a pointer, the address of the location.

Pushing to the stack is faster than allocating on the heap.

## Ownership Rules
- Each value in Rust has an *owner*
- There can only be one owner at a time
- When the owner goes out of scope, that value will be dropped

Lets say we have a string `s`:
``` rust
let s = "hello";
```
Two important points:
- when s comes into scope, it is valid
- It remains valid until it goes out of scope

When using a struct with an unknown size and allocated on the heap, when referencing the value, you get the pointer and not the actual values.
YOu don't create a copy of the values for the new reference to reference.
Once the new reference is created the old one is dropped or moved, and you get
and error if trying to use the old reference.

Rust will never automatically create "deep" copies of your data.
If you want a deep copy, you must explicitly do it with a call to `clone`.

## Stack only data: copy
For data that is stored on the stack, the data is copied in memory.
So a reference to a value stored in another variable is copied, and you are able
to use both variables.

We can use the `Copy` trait on types that are stored on the stack. If a type
implements the copy trait, variables that use it do not move, but rather are trivially copied, making them still valid after assignment to another variable.

``` rust
fn main() {
    let s = String::from("hello");  // s comes into scope

    takes_ownership(s);             // s's value moves into the function...
                                    // ... and so is no longer valid here

    let x = 5;                      // x comes into scope

    makes_copy(x);                  // Because i32 implements the Copy trait,
                                    // x does NOT move into the function,
                                    // so it's okay to use x afterward.

} // Here, x goes out of scope, then s. However, because s's value was moved,
  // nothing special happens.

fn takes_ownership(some_string: String) { // some_string comes into scope
    println!("{some_string}");
} // Here, some_string goes out of scope and `drop` is called. The backing
  // memory is freed.

fn makes_copy(some_integer: i32) { // some_integer comes into scope
    println!("{some_integer}");
} // Here, some_integer goes out of scope. Nothing special happens.
```

This is a good example of ownership and Copy

What if we want to let a function use a value but not take ownership. For that we use *references*

## References and Borrowing
A reference is like a pointer in that it's an address we can follow to access
the data stored at that address. The data is owned by another variable.
Unlike a pointer though, a reference is guaranteed to point to a valid value of a particular type for the life of that reference.

You can define a function that has a reference to an object like so:

``` rust
fn main() {
    let s1 = String::from("hello");

    let len = calculate_length(&s1);

    println!("The length of '{s1}' is {len}.");
}

fn calculate_length(s: &String) -> usize {
    s.len()
}
```
Using `&`, you can pass in reference types to functions. Ampersands represent
references, and they allow you to refer to some value without taking ownership of it. With references, there is no need to return the values in order to give
back ownership, because we never had ownership.

The action of creating a reference is called *borrowing*.
Since variables are immutable by default, so are references. We are not allowed
to modify something we have a reference to.

You can instead use a mutable reference. `&mut <variable>` works.
Mutable references have a restriction, you cannot have multiple references to that value.
Multiple mutable references to the same value will fail. This is done
to prevent data races at compile time.

We also cannot have a mutable reference while we have an immutable one to the
same value. However there can be multiple immutable references, as users reading of the reference do will not affect others being able to read the reference.

The compiles is able to tell that a reference is no longer being used at a point
before the end of the scope.

### Dangling Pointer
Easy to create *dangling pointer* - a pointer that references a location in
memory that may have been given to someone else - by freeing some memory
while preserving a pointer to that memory.

### Rules of References
- At any given time, you can have either one mutable reference or any number of immutable references.
- References must always be valid.

## The Slice Type
Slices let you reference a contiguous sequence of elements in a collection.
A slice is a kind of reference, so it does not have ownership.

### String Slices
A string slice is a reference to a contiguous sequence of the elements of a String. An example:

``` rust
let s = String::from("hello world");
let hello= &s[0..5];
let world = &s[6..11];
let w1 = &s[::5]; // this is valid too
let w2 = &s[6::]; // this is also valid
```

Because we are using slices, the compiler is able to catch bugs that would
have been otherwise allowed.

### Other Slices

For other types of slices, we want to reference them and add the slicing:

``` rust
let a = [1, 2, 3, 4, 5];
let slice = &a[1..3];
```

The slice has a type of `&[i32]`.







