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

