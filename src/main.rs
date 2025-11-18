use std::collections::HashMap;
use std::env::args;
use std::fs;
use std::io::Read;

#[derive(PartialEq)]
enum Token {
    Forward,   // >
    Back,      // <
    Plus,      // +
    Minus,     // -
    Print,     // .
    Read,      // ,
    LoopOpen,  // [
    LoopClose, // ]
}

fn tokenise(input: &String) -> Vec<Token> {
    let mut loop_ratio: i32 = 0;
    let mut result = Vec::new();
    for c in input.chars() {
        match c {
            '>' => result.push(Token::Forward),
            '<' => result.push(Token::Back),
            '+' => result.push(Token::Plus),
            '-' => result.push(Token::Minus),
            '.' => result.push(Token::Print),
            ',' => result.push(Token::Read),
            '[' => {
                loop_ratio += 1;
                result.push(Token::LoopOpen)
            }
            ']' => {
                loop_ratio -= 1;
                result.push(Token::LoopClose)
            }
            _ => {}
        }
    }
    if loop_ratio != 0 {
        if loop_ratio.is_negative() {
            println!("extra closing bracket");
        } else {
            println!("unclosed loop");
        }
        return Vec::new();
    }
    result
}

#[derive(Debug, Clone, Copy)]
struct VM {
    index: usize,
    memory: [u8; 1024],
}

fn parse(vm: &mut VM, input: Vec<Token>) {
    let mut index = 0;
    let mut stack = Vec::new();
    let mut jump_table: HashMap<usize, usize> = HashMap::new();

    // Build jump table for loops
    for (i, token) in input.iter().enumerate() {
        match token {
            Token::LoopOpen => {
                stack.push(i);
            }
            Token::LoopClose => {
                if let Some(open_pos) = stack.pop() {
                    jump_table.insert(open_pos, i);
                    jump_table.insert(i, open_pos);
                }
            }
            _ => {}
        }
    }

    while index < input.len() {
        match input[index] {
            Token::Forward => {
                vm.index = vm.index.wrapping_add(1);
            }
            Token::Back => {
                vm.index = vm.index.wrapping_sub(1);
            }
            Token::Plus => {
                vm.memory[vm.index] = vm.memory[vm.index].wrapping_add(1);
            }
            Token::Minus => {
                vm.memory[vm.index] = vm.memory[vm.index].wrapping_sub(1);
            }
            Token::Print => {
                print!("{}", vm.memory[vm.index] as char);
                std::io::Write::flush(&mut std::io::stdout()).unwrap();
            }
            Token::Read => {
                let mut buf = [0; 1];
                std::io::stdin().read_exact(&mut buf).unwrap();
                vm.memory[vm.index] = buf[0];
            }
            Token::LoopOpen => {
                if vm.memory[vm.index] == 0 {
                    index = *jump_table.get(&index).unwrap();
                }
            }
            Token::LoopClose => {
                if vm.memory[vm.index] != 0 {
                    index = *jump_table.get(&index).unwrap();
                }
            }
        }
        index += 1;
    }
}

fn main() {
    let mut vm = VM {
        index: 0,
        memory: [0; 1024],
    };

    if args().collect::<Vec<_>>().len() != 1 {
        let tokens = tokenise(&fs::read_to_string(&args().collect::<Vec<String>>()[1]).unwrap());
        parse(&mut vm, tokens);
    } else {
        loop {
            let mut input = String::new();
            std::io::stdin().read_line(&mut input).unwrap();

            if input == "exit" {
                break;
            }

            let tokens = tokenise(&input);
            if tokens.contains(&Token::Print) {
                println!()
            }
            parse(&mut vm, tokens)
        }
    }
}
