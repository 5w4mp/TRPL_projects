// Programs need memory for values while they run. A simplified mental model:
// - The stack stores local variables and function-call bookkeeping. It is
//   fast, organized in last-in/first-out order, and has a limited size.
// - The heap stores data that can grow or live independently of one stack
//   frame. It is managed safely by Rust's ownership system.
//
// These are conceptual descriptions: Rust may optimize where values actually
// live, so this example demonstrates ownership and types rather than promising
// a specific physical address or layout.

fn make_greeting() -> String {
    // String is a growable, owned string. Its text is stored in heap memory;
    // the local String value keeps track of that allocation and its length.
    let greeting = String::from("Hello from a function!");
    greeting // Ownership moves back to the caller; it is not a dangling reference.
}

fn print_length(text: &str) {
    // &str is a borrowed view of text. This function can read it but does not
    // own it, and it cannot keep the borrow after the caller's data expires.
    println!("Text: {text}; character count: {}", text.chars().count());
}

fn main() {
    // Small fixed-size values such as integers are commonly stored directly
    // in local stack frames, though the compiler decides the final layout.
    let count = 3;
    println!("A small integer: {count}");

    let greeting = make_greeting();
    print_length(&greeting); // `&greeting` temporarily borrows the String.

    // Box<T> explicitly owns a value allocated on the heap. The Box pointer
    // itself is a small local value; when it leaves scope, Rust frees the value.
    let boxed_number = Box::new(42);
    println!("A number owned through Box: {}", *boxed_number);

    // Moving an owned value transfers who is allowed to use it. After this
    // assignment, `greeting` is no longer usable; `new_owner` is its owner.
    let new_owner = greeting;
    println!("After moving ownership: {new_owner}");

    // Rust prevents use-after-free and double-free by checking ownership and
    // borrowing rules at compile time. You usually do not manually free memory.
}
