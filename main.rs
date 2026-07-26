use std::io::{self, BufRead};

// TODO (tokenize): implement per the lesson description.

fn main() {
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let l = line.unwrap();
        if l.is_empty() { continue; }

        let tokens = tokenize(l);

        let tokenized_commands:Vec<String> = tokens.iter()
            .map(|tok| tok[1..tok.len()-1].to_string()).collect();


        // println!("{}",tokenized_commands.join(" "));

pipeline(tokenized_commands);

    }
}

fn pipeline(tokens:Vec<String>){
    // println!("Input:{:?}",tokens);

    let mut pipeline_tokens:Vec<String> = vec![];
let mut pipe_found = false;
let mut token_exist = false;

        for token in tokens.iter(){
match token.as_str() {
                "|"=>{
                pipeline_tokens.push(token.to_string());
                },
                _ =>{
                pipeline_tokens.push(token.to_string());
            }
            }
        }

    if pipeline_tokens[0] == "|" || pipeline_tokens[pipeline_tokens.len()-1] == "|" {
                    println!("ERR syntax error: empty command in pipeline");
    }else{
        println!("{}",pipeline_tokens.join(" "));
    }

}

fn tokenize(l:String)->Vec<String>{

        let mut tokens:Vec<String> = vec![];
        let mut token = String::new();
        let mut is_inside_double_quote = false;
        let mut is_inside_single_quote = false;
        let mut is_escape = false;
        let mut unterminated_quote = false;
        let mut has_token = false;


        for char in l.chars() {

            match char {
                ' ' => {

                    if is_inside_double_quote || is_inside_single_quote || is_escape{
                        token.push(char);
                        is_escape = false;
                        has_token = true;
                        continue;
                    }

                    if has_token {
                    tokens.push(format!("[{}]",token.clone()));
                    token.clear();
                        has_token = false;

                    }
                },
                '"' => {
if is_escape {
                        token.push(char);
                        is_escape = false;
                        continue;
                    }

                    if is_inside_double_quote {
                        unterminated_quote = false;
                    }else{
                        unterminated_quote = true;
                    }
                is_inside_double_quote = !is_inside_double_quote;
                    has_token = true;
                },
                '\''=>{
                    if is_inside_single_quote {
                        unterminated_quote = false;
                    }else{
                        unterminated_quote = true;
                    }
is_inside_single_quote = !is_inside_single_quote;
                    has_token = true;
                },
                '\\'=>{
                    is_escape = true;
                    has_token = true;
                },
                _ => {
                    token.push(char);
                    has_token = true;
                },
            }
        }

        if has_token{
                    tokens.push(format!("[{}]",token));
        }

        if unterminated_quote {
            println!("ERR unterminated quote");
        }else{

        // println!(
        //     "{}",
        // tokens.join(" "));
        }

    tokens
}
