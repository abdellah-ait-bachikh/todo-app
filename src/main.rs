use std::io;

const OPTIONS: [&str; 4] = ["Show todos", "Add todo", "Add multi todo", "exit"];

fn display_options() {
    for (i, option) in OPTIONS.iter().enumerate() {
        println!("{} - {}", i + 1, option);
    }
    println!("Shoose one option");
}
fn display_todos(todos: &mut Vec<String>) {
    match todos.len() {
        0 => {
            println!("-------------------------------- empty ---------------------------");
            println!("-------------------------------- empty ---------------------------");
        }
        _ => {
            println!("-------------------------------- todos ---------------------------");

            for (i, todo) in todos.iter().enumerate() {
                println!("{} - {}", i + 1, todo);
            }
            println!("-------------------------------- todos ---------------------------");
        }
    }
}
fn add_todo(todos: &mut Vec<String>) {
    println!("enter your new todo");
    let mut input: String = String::new();
    loop {
        input.clear();
        io::stdin()
            .read_line(&mut input)
            .expect("failed to read line");
        let input = input.trim();
        if input.len() < 3 {
            println!("pleas unter a valud todo");
        } else {
            todos.push(String::from(input));
            break;
        }
    }
}
fn add_multi_todos(todos: &mut Vec<String>) {
    let mut input: String = String::new();

    loop {
        println!("write how many todos you want to add");
        input.clear();

        io::stdin().read_line(&mut input).expect("error read line");
        let input: usize = match input.trim().parse() {
            Ok(n) if n > 0 => n,
            Ok(_) => {
                println!("write a number begger than 0");
                continue;
            }
            Err(_) => {
                println!("pleas enter a valide number");
                continue;
            }
        };
        let mut i = 1;
        loop {
            let mut todo: String = String::new();
            todo.clear();
            println!("write todo number {}", i);
            io::stdin().read_line(&mut todo).expect("error read line");
            let todo = todo.trim();

            todos.push(todo.to_string());
            if i == input {
                break;
            } else {
                i += 1;
            }
        }
        break;
    }
}
fn start_app(todos: &mut Vec<String>) {
    loop {
        display_options();
        let mut input: String = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("failed to read line");
        let input: i8 = match input.trim().parse() {
            Ok(n) if n > 0 && n < 4 => n,
            Ok(n) => {
                println!(
                    "Pleas enter a  number in the list between 0 & {}",
                    OPTIONS.len()
                );
                n
            }
            Err(_) => {
                println!("pleas eeneter a valide number ");
                0
            }
        };

        match input {
            1 => {
                display_todos(todos);
            }
            2 => {
                add_todo(todos);
            }
            3 => {
                add_multi_todos(todos);
            }
            4 => {
                println!("Have a good day");
                break;
            }
            _ => {}
        }
    }
}

fn main() {
    let mut todos: Vec<String> = Vec::new();
    start_app(&mut todos);
}
