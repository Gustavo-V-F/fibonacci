use std::io;

fn main() {

    println!("Please input the desired nth term of the Fibonacci sequence:");

    let mut nth = String::new();

    io::stdin()
        .read_line(&mut nth)
        .expect("Failed to read line");   

    let term: u32 = match nth.trim().parse() {
        Ok(num) => fibonacci(num),
        Err(_) => return,
    };

    println!("Fibonacci term: {term}");
}

fn fibonacci(n: u32) -> u32 {
    if n < 2 {
       return n;
    }
    
    let (mut prev, mut curr) = (1, 1);
    for _ in 2..n {
        (prev, curr) = (curr, curr + prev);
    }
    curr
}
