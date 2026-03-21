#![no_std]
#![no_main]

use libos::{print, println, read_line, exit};
use libc::{strcmp, strlen};

const MAX_INPUT_LEN: usize = 256;
const MAX_ARGS: usize = 10;

struct Command {
    name: &'static str,
    help: &'static str,
    handler: fn(&[&str]) -> i32,
}

fn cmd_help(args: &[&str]) -> i32 {
    println!("Available commands:");
    println!("  help     - Show this help message");
    println!("  echo     - Echo arguments");
    println!("  clear    - Clear the screen");
    println!("  exit     - Exit the shell");
    println!("  version  - Show shell version");
    0
}

fn cmd_echo(args: &[&str]) -> i32 {
    for (i, arg) in args.iter().enumerate() {
        if i > 0 {
            print!(" ");
        }
        print!("{}", arg);
    }
    println!();
    0
}

fn cmd_clear(_args: &[&str]) -> i32 {
    print!("\x1b[2J\x1b[H");
    0
}

fn cmd_exit(_args: &[&str]) -> i32 {
    println!("Goodbye!");
    -1
}

fn cmd_version(_args: &[&str]) -> i32 {
    println!("AIiX Shell v0.1.0");
    println!("Built for AIiX Microkernel OS");
    0
}

const COMMANDS: [Command; 5] = [
    Command {
        name: "help",
        help: "Show help message",
        handler: cmd_help,
    },
    Command {
        name: "echo",
        help: "Echo arguments",
        handler: cmd_echo,
    },
    Command {
        name: "clear",
        help: "Clear the screen",
        handler: cmd_clear,
    },
    Command {
        name: "exit",
        help: "Exit the shell",
        handler: cmd_exit,
    },
    Command {
        name: "version",
        help: "Show shell version",
        handler: cmd_version,
    },
];

fn parse_input(input: &str, args: &mut [&str; MAX_ARGS]) -> usize {
    let mut arg_count = 0;
    let mut in_quotes = false;
    let mut start = 0;
    let mut i = 0;
    
    while i < input.len() && arg_count < MAX_ARGS {
        let c = input.as_bytes()[i];
        
        match c {
            b'\"' => {
                in_quotes = !in_quotes;
                i += 1;
            }
            b' ' | b'\t' | b'\n' | b'\r' => {
                if !in_quotes {
                    if i > start {
                        args[arg_count] = &input[start..i];
                        arg_count += 1;
                    }
                    start = i + 1;
                }
                i += 1;
            }
            _ => {
                i += 1;
            }
        }
    }
    
    if i > start && arg_count < MAX_ARGS {
        args[arg_count] = &input[start..i];
        arg_count += 1;
    }
    
    arg_count
}

fn execute_command(name: &str, args: &[&str]) -> i32 {
    for cmd in &COMMANDS {
        if strcmp(name.as_ptr(), cmd.name.as_ptr()) == 0 {
            return (cmd.handler)(args);
        }
    }
    
    println!("Command not found: {}", name);
    println!("Type 'help' for available commands");
    1
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    println!("AIiX Shell v0.1.0");
    println!("Type 'help' for available commands");
    
    loop {
        print!("$ ");
        
        let mut input_buffer = [0u8; MAX_INPUT_LEN];
        let input_len = read_line(&mut input_buffer);
        
        if input_len == 0 {
            continue;
        }
        
        let input_str = unsafe {
            core::str::from_utf8_unchecked(&input_buffer[..input_len])
        };
        
        let mut args = [""; MAX_ARGS];
        let arg_count = parse_input(input_str, &mut args);
        
        if arg_count > 0 {
            let result = execute_command(args[0], &args[1..arg_count]);
            if result < 0 {
                break;
            }
        }
    }
    
    exit(0);
}

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    println!("Shell panic: {}", info);
    exit(1);
}