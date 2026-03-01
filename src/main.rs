use chrono::Local;
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Deserialize)]
struct CommandsData {
    generated: String,
    total_commands: usize,
    commands: Vec<Command>,
}

#[derive(Debug, Deserialize, Clone)]
struct Command {
    name: String,
    #[serde(rename = "type")]
    cmd_type: String,
    module: String,
    description: String,
    syntax: Vec<String>,
    examples: Vec<Example>,
}

#[derive(Debug, Deserialize, Clone)]
struct Example {
    code: String,
    description: String,
}

const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const CYAN: &str = "\x1b[36m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const DIM: &str = "\x1b[2m";

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        println!("{}", help());
        return;
    }

    let input = &args[1];

    match input.as_str() {
        "-h" | "--help" => println!("{}", help()),
        "-v" | "--version" => version(),
        _ => {
            println!("{}", winman(input));
        }
    }
}

fn get_commands_json_path() -> PathBuf {
    let exe_path = std::env::current_exe().expect("Failed to get executable path");
    let install_dir = exe_path
        .parent()
        .expect("Failed to get executable parent directory");
    install_dir.join("data").join("commands.json")
}

fn load_commands() -> HashMap<String, Command> {
    let json_path = get_commands_json_path();

    let json_data = match fs::read_to_string(&json_path) {
        Ok(data) => data,
        Err(_) => {
            eprintln!(
                "Error: commands.json not found at {}\nEnsure the MSI installed it correctly.",
                json_path.display()
            );
            std::process::exit(1);
        }
    };

    let json_data = json_data.trim_start_matches('\u{FEFF}');

    let commands_data: CommandsData = match serde_json::from_str(json_data) {
        Ok(data) => data,
        Err(e) => {
            eprintln!("Error parsing commands.json: {}", e);
            eprintln!("Try regenerating commands.json with: .\\generate_commands.ps1");
            std::process::exit(1);
        }
    };

    commands_data
        .commands
        .into_iter()
        .map(|cmd| (cmd.name.clone(), cmd))
        .collect()
}

fn wrap_text(text: &str, width: usize, indent: usize) -> String {
    let indent_str = " ".repeat(indent);
    let mut result = String::new();
    let mut current_line = String::new();

    for word in text.split_whitespace() {
        if current_line.len() + word.len() + 1 > width {
            if !current_line.is_empty() {
                result.push_str(&indent_str);
                result.push_str(&current_line);
                result.push('\n');
                current_line.clear();
            }
        }

        if !current_line.is_empty() {
            current_line.push(' ');
        }
        current_line.push_str(word);
    }

    if !current_line.is_empty() {
        result.push_str(&indent_str);
        result.push_str(&current_line);
    }

    result
}

fn winman(command: &str) -> String {
    let commands = load_commands();

    let cmd = match commands.get(command) {
        Some(c) => c,
        None => {
            let similar: Vec<String> = commands
                .keys()
                .filter(|k| k.to_lowercase().contains(&command.to_lowercase()))
                .take(5)
                .cloned()
                .collect();

            if similar.is_empty() {
                return format!(
                    "{BOLD}winman:{RESET} No manual entry for {YELLOW}{}{RESET}\n\
                    \n\
                    Try '{GREEN}winman --help{RESET}' for usage information.",
                    command
                );
            } else {
                return format!(
                    "{BOLD}winman:{RESET} No manual entry for {YELLOW}{}{RESET}\n\
                    \n\
                    Did you mean one of these?\n{}\n",
                    command,
                    similar
                        .iter()
                        .map(|s| format!("       {CYAN}{}{RESET}", s))
                        .collect::<Vec<_>>()
                        .join("\n")
                );
            }
        }
    };

    let mut output = String::new();

    output.push_str(&format!(
        "{BOLD}{}(1){RESET}                    PowerShell Manual                    {BOLD}{}(1){RESET}\n\n",
        command.to_uppercase(),
        command.to_uppercase()
    ));

    output.push_str(&format!("{BOLD}NAME{RESET}\n"));
    output.push_str(&format!("       {GREEN}{}{RESET}", cmd.name));

    let synopsis = cmd.description.lines().next().unwrap_or(&cmd.description);
    if !synopsis.is_empty() && synopsis.len() < 100 {
        output.push_str(&format!(" - {}", synopsis));
    }
    output.push_str("\n\n");

    output.push_str(&format!("{BOLD}SYNOPSIS{RESET}\n"));
    if !cmd.syntax.is_empty() {
        for (i, syntax) in cmd.syntax.iter().take(3).enumerate() {
            if i > 0 {
                output.push_str("\n       ");
            } else {
                output.push_str("       ");
            }
            output.push_str(&format!("{CYAN}{}{RESET}", syntax));
        }
        if cmd.syntax.len() > 3 {
            output.push_str(&format!(
                "\n       {DIM}... and {} more syntax variations{RESET}",
                cmd.syntax.len() - 3
            ));
        }
    } else {
        output.push_str(&format!("       {CYAN}{}{RESET}", cmd.name));
    }
    output.push_str("\n\n");

    output.push_str(&format!("{BOLD}DESCRIPTION{RESET}\n"));
    if !cmd.description.is_empty() {
        output.push_str(&wrap_text(&cmd.description, 70, 7));
        output.push_str("\n\n");
    } else {
        output.push_str("       No description available.\n\n");
    }

    output.push_str(&format!("{BOLD}MODULE{RESET}\n"));
    output.push_str(&format!("       {CYAN}{}{RESET}\n", cmd.module));
    output.push_str(&format!(
        "       Type: {}{}{RESET}\n\n",
        YELLOW, cmd.cmd_type
    ));

    if !cmd.examples.is_empty() {
        output.push_str(&format!("{BOLD}EXAMPLES{RESET}\n"));
        for (i, example) in cmd.examples.iter().enumerate() {
            output.push_str(&format!("       {GREEN}Example {}{RESET}\n", i + 1));
            output.push_str(&format!(
                "              {CYAN}{}{RESET}\n",
                example.code.trim()
            ));
            if !example.description.is_empty() {
                output.push_str(&wrap_text(&example.description, 65, 14));
                output.push_str("\n");
            }
            if i < cmd.examples.len() - 1 {
                output.push_str("\n");
            }
        }
        output.push_str("\n");
    }

    output.push_str(&format!("{BOLD}SEE ALSO{RESET}\n"));
    output.push_str(&format!(
        "       {CYAN}Get-Help {} -Full{RESET}\n",
        cmd.name
    ));
    output.push_str(&format!(
        "       {CYAN}Get-Help {} -Online{RESET}\n",
        cmd.name
    ));
    output.push_str(&format!("       {CYAN}about_PowerShell(7){RESET}\n\n"));

    output.push_str(&format!(
        "{BOLD}PowerShell{RESET}                       {}                           {BOLD}{}(1){RESET}",
        Local::now().format("%B %Y"),
        command.to_uppercase()
    ));

    output
}

fn help() -> String {
    let commands = load_commands();
    let count = commands.len();

    format!(
        "{BOLD}winman{RESET} - PowerShell Command Manual\n\
        \n\
        {BOLD}USAGE{RESET}\n\
               {GREEN}winman{RESET} [command]\n\
        \n\
        Display PowerShell command documentation in man page format.\n\
        Currently loaded: {YELLOW}{}{RESET} commands\n\
        \n\
        {BOLD}OPTIONS{RESET}\n\
               {CYAN}-h, --help{RESET}         Display this help message\n\
               {CYAN}-v, --version{RESET}      Display the version number\n\
        \n\
        {BOLD}EXAMPLES{RESET}\n\
               {GREEN}winman Get-Process{RESET}\n\
               {GREEN}winman Get-Service{RESET}\n\
               {GREEN}winman Start-Process{RESET}\n\
        \n\
        {BOLD}NOTES{RESET}\n\
               winman uses preloaded command data for instant access.\n\
               Commands are loaded from: data/commands.json",
        count
    )
}

fn version() {
    let version = env!("CARGO_PKG_VERSION");
    println!("{BOLD}winman{RESET} version {GREEN}{}{RESET}", version);
}
