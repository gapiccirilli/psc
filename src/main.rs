use std::{env, io::{Error}};



const SKIPPED_ARG_COUNT: usize = 1;

fn main() {

    let mut args_iter = env::args().skip(SKIPPED_ARG_COUNT);

    while let Some(arg) = args_iter.next() {
        match arg.as_str() {
            "cs" => {
                let command_arg1 = validate_command_arg(args_iter.next(), "Project name is not provided").unwrap();
                let command_arg2 = validate_command_arg(args_iter.next(), "No structure given").unwrap();
                psc::create(command_arg1, command_arg2);
            },
            "ls" => psc::list(),
            "new" => {
                let command_arg = validate_command_arg(args_iter.next(), "No project name provided").unwrap();
                psc::new(&command_arg);
            },
            _ => println!("Unknown command: {}", arg)
        }
        
    }
}

// validate command has required arguments

fn validate_command_arg(arg: Option<String>, err_msg: &str) -> Result<String, Error> {
    if let Some(name) = arg {
        Ok(name)
    } else {
        Err(Error::new(std::io::ErrorKind::InvalidInput, err_msg))
    }
}