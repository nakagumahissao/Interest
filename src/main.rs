use std::io::{self, Write};

// --- DATA STRUCTURES ---

#[derive(Debug)]
struct FixedInterest {
    principal: f64,
    rate: f64,
    time: f64,
    interest: f64,
    cumulative_principal: f64,
}

impl FixedInterest {
    fn new(principal: f64, rate: f64, time: f64, interest: f64, cumulative_principal: f64) -> Self {
        FixedInterest { principal, rate, time, interest, cumulative_principal }
    }

    fn calculate_interest(&mut self) {
        self.interest = self.principal * self.rate * self.time / 100.0;
    }

    fn calculate_cumulative_principal(&mut self) {
        self.cumulative_principal = self.principal + self.interest;
    }

    fn evaluate_rate(&mut self) {
        self.rate = (self.cumulative_principal - self.principal) * 100.0 / (self.principal * self.time);
    }

    fn evaluate_time(&mut self) {
        self.time = (self.cumulative_principal - self.principal) * 100.0 / (self.principal * self.rate);
    }

    fn evaluate_principal(&mut self) {
        self.principal = (self.cumulative_principal - self.principal) * 100.0 / (self.rate * self.time);
    }

    fn display(&self) {
        println!("\nRESULTS:");
        println!("-------\n");
        println!("Principal:    {:.2}", self.principal);
        println!("Rate:         {:.2}%", self.rate);
        println!("Time:         {:.2} years", self.time);
        println!("Interest:     {:.2}", self.interest);
        println!("Total Amount: {:.2}", self.cumulative_principal);
        println!("--------------------------------------");
    }
}

#[derive(Debug)]
struct CompoundInterest {
    principal: f64,
    rate: f64,
    time: f64,
    interest: f64,
    cumulative_principal: f64,
}

impl CompoundInterest {
    fn new(principal: f64, rate: f64, time: f64, interest: f64, cumulative_principal: f64) -> Self {
        CompoundInterest { principal, rate, time, interest, cumulative_principal }
    }

    fn calculate_interest(&mut self) {
        self.interest = self.principal * (1.0 + self.rate / 100.0).powf(self.time) - self.principal;
    }

    fn calculate_cumulative_principal(&mut self) {
        self.cumulative_principal = self.principal + self.interest;
    }

    fn evaluate_rate(&mut self) {
        self.rate = ((self.cumulative_principal / self.principal).powf(1.0 / self.time) - 1.0) * 100.0;
    }

    fn evaluate_time(&mut self) {
        self.time = (self.cumulative_principal / self.principal).log(1.0 + self.rate / 100.0);
    }

    fn evaluate_principal(&mut self) {
        self.principal = self.cumulative_principal / (1.0 + self.rate / 100.0).powf(self.time);
    }

    fn display(&self) {
        println!("\nRESULTS:");
        println!("-------\n");
        println!("Principal:    {:.2}", self.principal);
        println!("Rate:         {:.2}%", self.rate);
        println!("Time:         {:.2} years", self.time);
        println!("Interest:     {:.2}", self.interest);
        println!("Total Amount: {:.2}", self.cumulative_principal);
        println!("--------------------------------------");
    }
}

// --- UTILITY FUNCTIONS ---

fn clear_screen() {
    // Clears screen and moves cursor to top-left (0,0)
    print!("{}[2J{}[1;1H", 27 as char, 27 as char);
    // let _ = io::stdout().flush();
}

fn get_f64_from_user(prompt: &str) -> f64 {
    loop {
        print!("{} ", prompt);
        io::stdout().flush().expect("Failed to flush stdout");

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line");
        match input.trim().parse::<f64>() {
            Ok(value) => return value,
            Err(_) => println!("Invalid input. Please enter a valid number."),
        }
    }
}

fn display_menu() -> i32 { 
    println!("");
    println!("=== INTEREST CALCULATOR ===\n");
    println!("1. Fixed Interest");
    println!("2. Compound Interest");
    println!("3. Exit");
    print!("Selection: ");
    io::stdout().flush().ok();

    let mut choice = String::new();
    io::stdin().read_line(&mut choice).ok();
    choice.trim().parse::<i32>().unwrap_or(0)
}

fn display_sub_menu(interest_type: i32) -> i32 {
    let name = if interest_type == 1 { "FIXED INTEREST" } else { "COMPOUND INTEREST" };
    println!("\n--- {} MENU ---\n", name);
    println!("1. Calculate Interest & Total");
    println!("2. Calculate Cumulative Principal");
    println!("3. Evaluate Rate");
    println!("4. Evaluate Time");
    println!("5. Evaluate Principal");
    println!("7. Back to Main Menu");
    print!("Selection: ");
    io::stdout().flush().ok();    

    let mut choice = String::new();
    io::stdin().read_line(&mut choice).ok();
    choice.trim().parse::<i32>().unwrap_or(0)
}

// --- MAIN LOGIC ---

fn main() {
    loop {
        clear_screen();

        let choice = display_menu();

        println!("\n");

        if choice == 3 {
            println!("Goodbye!");
            break;
        }
        if choice < 1 || choice > 2 {
            clear_screen();
            println!("Invalid option, try again.\n");
            continue;
        }

        loop {
            let sub_choice = display_sub_menu(choice);

            println!("\n");

            if sub_choice == 7 {
                clear_screen();
                break;
            }

            match (choice, sub_choice) {
                // FIXED INTEREST CASES
                (1, 1) | (1, 2) => {
                    match (choice, sub_choice) {
                        (1,1) => println!("Fixed Interest - Calculating Interest & Total Amount\n"),
                        (1,2) => println!("Fixed Interest - Calculating Cumulative Principal\n"),
                        _ => println!("Fixed Interest - Error\n"),
                    }

                    let p = get_f64_from_user("Enter Principal:");
                    let r = get_f64_from_user("Enter Rate (%):");
                    let t = get_f64_from_user("Enter Time (years):");
                    let mut fi = FixedInterest::new(p, r, t, 0.0, 0.0);
                    fi.calculate_interest();
                    fi.calculate_cumulative_principal();
                    fi.display();
                }
                (1, 3) => {
                    println!("Fixed Interest - Calculating Rate\n");
                    let p = get_f64_from_user("Enter Principal:");
                    let t = get_f64_from_user("Enter Time:");
                    let cp = get_f64_from_user("Enter Total Amount (Principal + Interest):");
                    let mut fi = FixedInterest::new(p, 0.0, t, 0.0, cp);
                    fi.evaluate_rate();
                    fi.calculate_interest();
                    fi.display();
                }
                (1, 4) => {
                    println!("Fixed Interest - Calculating Time\n");
                    let p = get_f64_from_user("Enter Principal:");
                    let r = get_f64_from_user("Enter Rate (%):");
                    let cp = get_f64_from_user("Enter Total Amount:");
                    let mut fi = FixedInterest::new(p, r, 0.0, 0.0, cp);
                    fi.evaluate_time();
                    fi.calculate_interest();
                    fi.display();
                }
                (1, 5) => {
                    println!("Fixed Interest - Calculating Principal\n");
                    let r = get_f64_from_user("Enter Rate (%):");
                    let t = get_f64_from_user("Enter Time:");
                    let cp = get_f64_from_user("Enter Total Amount:");
                    let mut fi = FixedInterest::new(0.0, r, t, 0.0, cp);
                    fi.evaluate_principal();
                    fi.calculate_interest();
                    fi.display();
                }

                // COMPOUND INTEREST CASES
                (2, 1) | (2, 2)  => {
                    match (choice, sub_choice) {
                        (2,1) => println!("Compound Interest - Calculating Interest & Total Amount\n"),
                        (2,2) => println!("Compound Interest - Calculating Cumulative Principal\n"),
                        _ => println!("Compound Interest - Error\n"),
                    }

                    let p = get_f64_from_user("Enter Principal:");
                    let r = get_f64_from_user("Enter Rate (%):");
                    let t = get_f64_from_user("Enter Time (years):");
                    let mut ci = CompoundInterest::new(p, r, t, 0.0, 0.0);
                    ci.calculate_interest();
                    ci.calculate_cumulative_principal();
                    ci.display();
                }
                (2, 3) => {
                    println!("Compound Interest - Calculating Rate\n");
                    let p = get_f64_from_user("Enter Principal:");
                    let t = get_f64_from_user("Enter Time:");
                    let cp = get_f64_from_user("Enter Total Amount:");
                    let mut ci = CompoundInterest::new(p, 0.0, t, 0.0, cp);
                    ci.evaluate_rate();
                    ci.calculate_interest();
                    ci.display();
                }
                (2, 4) => {
                    println!("Compound Interest - Calculating Time\n");
                    let p = get_f64_from_user("Enter Principal:");
                    let r = get_f64_from_user("Enter Rate (%):");
                    let cp = get_f64_from_user("Enter Total Amount:");
                    let mut ci = CompoundInterest::new(p, r, 0.0, 0.0, cp);
                    ci.evaluate_time();
                    ci.calculate_interest();
                    ci.display();
                }
                (2, 5) => {
                    println!("Compound Interest - Calculating Principal\n");
                    let r = get_f64_from_user("Enter Rate (%):");
                    let t = get_f64_from_user("Enter Time:");
                    let cp = get_f64_from_user("Enter Total Amount:");
                    let mut ci = CompoundInterest::new(0.0, r, t, 0.0, cp);
                    ci.evaluate_principal();
                    ci.calculate_interest();
                    ci.display();
                }
                _ => println!("Invalid selection."),
            }

            println!("\nPress Enter to return to menu...");
            let mut _pause = String::new();
            io::stdin().read_line(&mut _pause).ok();
            clear_screen();
        }
    }
}