use std::io;


fn main() {
    println!("Welcome to the Rust CLI calculator");

    let number_1 = get_number("Enter the first number");

    let number_2 = get_number("Enter the second number");

    println!("Enter anyone operation (+, -, *, /)");

    let mut operation = String::new();

    io::stdin().read_line(&mut operation).expect("Failed to read input");
    let operation = operation.trim();

    let result = match operation {
        "+" => Some(number_1 + number_2),
        "-" => Some(number_1 - number_1),
        "*" => Some(number_1 * number_2),
        "/" => {
            if number_2 != 0.0 {
                Some(number_1 / number_2)
                
            } else {
                println!("Error: Division by zero is not allowed");
                None
            }
        }
        _ => {
            println!("Invalid oepration. Please enter +,-,* or /.");
            None
        }
        
    };
     if let Some(res) = result {
            println!("Result: {}", res);
        }

}
fn get_number(prompt: &str) -> f64{
    loop {
        println!("{}", prompt);

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read input");

        match input.trim().parse::<f64>() {
            Ok(num) => return num,
            Err(_) => println!("Invalid number. Please input a valid number")
            
        }



    }
    
}
