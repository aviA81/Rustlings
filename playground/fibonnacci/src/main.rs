fn main() {
    println!("Hello, world!");
    println!("Fibonacci of 0 is: {}", fibonnacci(0));
    println!("Fibonacci of 1 is: {}", fibonnacci(1));
    println!("Fibonacci of 2 is: {}", fibonnacci(2));
    println!("Fibonacci of 3 is: {}", fibonnacci(3));
    println!("Fibonacci of 4 is: {}", fibonnacci(4));
    println!("Fibonacci of 5 is: {}", fibonnacci(5));
    println!("Fibonacci of 6 is: {}", fibonnacci(6));
    println!("Fibonacci of 7 is: {}", fibonnacci(7));
    println!("Fibonacci of 8 is: {}", fibonnacci(8));
    println!("Fibonacci of 9 is: {}", fibonnacci(9));
    println!("Fibonacci of 10 is: {}", fibonnacci(10));
}

fn fibonnacci(n: u32) -> u32 {
    if n == 0 {
        0
    } else if n == 1 {
        1
    } else {
        fibonnacci(n - 1) + fibonnacci(n - 2)
    }
}
