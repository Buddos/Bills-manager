use std::io;
use std::collections::HashMap;

fn main() {
    let mut bills: HashMap<String, f64> = HashMap::new();

    loop {
        println!("\n=== Bill Manager ===");
        println!("1. Add a bill");
        println!("2. View bills");
        println!("3. Remove a bill");
        println!("4. Edit a bill");
        println!("5. Exit");
        println!("Choose an option: ");

        let choice = get_user_input();

        match choice.trim() {
            "1" => add_bill(&mut bills),
            "2" => view_bills(&bills),
            "3" => remove_bill(&mut bills),
            "4" => edit_bill(&mut bills),
            "5" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid choice, please try again."),
        }
    }
}

fn get_user_input() -> String {
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    input
}

fn add_bill(bills: &mut HashMap<String, f64>) {
    println!("\n--- Add a Bill ---");
    
    println!("Enter bill name: ");
    let name = get_user_input().trim().to_string();

    if bills.contains_key(&name) {
        println!("A bill with that name already exists!");
        return;
    }

    println!("Enter amount owed: ");
    let amount_input = get_user_input();
    let amount: f64 = match amount_input.trim().parse() {
        Ok(num) => {
            if num <= 0.0 {
                println!("Amount must be positive.");
                return;
            }
            num
        }
        Err(_) => {
            println!("Invalid amount, please enter a valid number.");
            return;
        }
    };

    bills.insert(name, amount);
    println!("Bill added successfully!");
}

fn view_bills(bills: &HashMap<String, f64>) {
    println!("\n--- Your Bills ---");
    
    if bills.is_empty() {
        println!("No bills yet.");
        return;
    }

    let mut sorted_bills: Vec<_> = bills.iter().collect();
    sorted_bills.sort_by_key(|&(name, _)| name);

    for (index, (name, amount)) in sorted_bills.iter().enumerate() {
        println!("{}. {} - kes{:.2}", index + 1, name, amount);
    }

    let total: f64 = bills.values().sum();
    println!("\nTotal amount owed: kes{:.2}", total);
}

fn remove_bill(bills: &mut HashMap<String, f64>) {
    println!("\n--- Remove a Bill ---");
    
    if bills.is_empty() {
        println!("No bills to remove.");
        return;
    }

    view_bills(bills);
    println!("\nEnter the name of the bill to remove: ");
    let name = get_user_input().trim().to_string();

    match bills.remove(&name) {
        Some(amount) => println!("Removed bill: {} - kes{:.2}", name, amount),
        None => println!("Bill not found."),
    }
}

fn edit_bill(bills: &mut HashMap<String, f64>) {
    println!("\n--- Edit a Bill ---");
    
    if bills.is_empty() {
        println!("No bills to edit.");
        return;
    }

    view_bills(bills);
    println!("\nEnter the name of the bill to edit: ");
    let name = get_user_input().trim().to_string();

    match bills.get(&name) {
        Some(&current_amount) => {
            println!("Current amount: kes{:.2}", current_amount);
            println!("Enter new amount (or press Enter to cancel): ");
            let amount_input = get_user_input().trim().to_string();

            if amount_input.is_empty() {
                println!("Edit cancelled.");
                return;
            }

            match amount_input.parse::<f64>() {
                Ok(new_amount) => {
                    if new_amount <= 0.0 {
                        println!("Amount must be positive. Edit cancelled.");
                        return;
                    }
                    bills.insert(name.clone(), new_amount);
                    println!("Bill updated successfully!");
                }
                Err(_) => {
                    println!("Invalid amount. Edit cancelled.");
                }
            }
        }
        None => println!("Bill not found."),
    }
}
