// description of the program : 
/* a simple cli program to check if a number is prime or not  */

// the standard library of input and output
// syntax of importing a library : use library_name; or use library_name::module_name
use std::io;


fn main() {
    println!("------Prime Nummber check Program--------");
    println!("______________________________________");

    println!("Please enter a positive number : ");

    let input: u32 = match get_input_as_u32() {
        Some(value) => value,
        None => {
            println!("Invalid positive number, Please try again !");
            return;
        },

    };

    if input <= 1 {
        println!("the number should be greater than 1")
    }

    if is_prime(input) {
        println!("{} is a prime number", input);
    } else {
        println!("{} is not a prime number", input);
        
    }
}



fn get_input_as_u32() -> Option<u32>  {
    let mut input: String = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to get user input");

    match input.trim().parse::<u32>() {
        Ok(value) => Some(value),
        Err(_) => None
    }
}

fn is_prime(n: u32) -> bool {
    if n <= 1 {
        return false
    }

    if n == 2 {  // 2 is the only even prime number
        return true;
    }

    if n % 2 == 0 {
        return false;
    }

    let limit: u32 = (n as f64).sqrt() as u32 + 1;
    for i in 3..limit {
        if n % i == 0 {
            return false;
        }
    }

    true
}