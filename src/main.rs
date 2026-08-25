fn main() {
    let number = 3;

    if number < 5 {
        println!("condition was true")
    } else {
        println!("condition was false")
    }

    // if number {
    //     println!("This will error out, because rust needs explizit booleans")
    // }
    // Solution
    if number != 0 {
        println!("Better solution that will work")
    }

    let number = 6;

    // Else if
    // Could clutter fast, might wanna refactor and/or use match instead
    if number % 4 == 0 {
        println!("number is divisible by 4");
    } else if number % 3 == 0 {
        println!("number is divisible by 3");
    } else if number % 2 == 0 {
        println!("number is divisible by 2");
    } else {
        println!("number is not divisible by 4 or 3 or 2");
    }

    // if conditions are a statement, so we can use them to assign stuff to vars for example.
    let x = if number == 6 { 2 } else { 1 }; // a statement that contains an expression therefore no semicolon
    println!("x will be 2: {}", x)
}
