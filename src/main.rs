use chrono::Local;
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command as ProcessCommand;

#[derive(Debug, Deserialize)]
struct Command {
    #[serde(rename = "Name")]
    name: String,
    #[serde(rename = "Description")]
    description: String,
}

#[derive(Debug, Deserialize)]
struct PowerShellHelp {
    #[serde(rename = "Synopsis")]
    synopsis: Option<String>,
    #[serde(rename = "Description")]
    description: Option<Description>,
    #[serde(rename = "Syntax")]
    syntax: Option<Syntax>,
    #[serde(rename = "Parameters")]
    parameters: Option<serde_json::Value>,
    #[serde(rename = "Examples")]
    examples: Option<Examples>,
}

#[derive(Debug, Deserialize)]
struct Description {
    #[serde(rename = "Text")]
    text: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Syntax {
    #[serde(rename = "syntaxItem")]
    syntax_item: Option<Vec<SyntaxItem>>,
}

#[derive(Debug, Deserialize)]
struct SyntaxItem {
    #[serde(rename = "name")]
    name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Examples {
    #[serde(rename = "example")]
    example: Option<Vec<Example>>,
}

#[derive(Debug, Deserialize)]
struct Example {
    #[serde(rename = "title")]
    title: Option<String>,
    #[serde(rename = "code")]
    code: Option<String>,
    #[serde(rename = "remarks")]
    remarks: Option<Remarks>,
}

#[derive(Debug, Deserialize)]
struct Remarks {
    #[serde(rename = "Text")]
    text: Option<String>,
}

// ANSI color codes
const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const CYAN: &str = "\x1b[36m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const DIM: &str = "\x1b[2m";
const RED: &str = "\x1b[31m";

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

// Get commands.json relative to exe location
fn get_commands_json_path() -> PathBuf {
    let exe_path = std::env::current_exe().expect("Failed to get executable path");
    let install_dir = exe_path
        .parent()
        .expect("Failed to get executable parent directory");
    install_dir.join("data").join("commands.json")
}

fn load_commands() -> HashMap<String, String> {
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

    let commands: Vec<Command> = match serde_json::from_str(json_data) {
        Ok(cmds) => cmds,
        Err(e) => {
            eprintln!("Error parsing commands.json: {}", e);
            std::process::exit(1);
        }
    };

    commands
        .into_iter()
        .map(|cmd| (cmd.name, cmd.description))
        .collect()
}

fn get_powershell_help_raw(command: &str) -> Option<String> {
    let ps_script = format!(
        r#"
        $help = Get-Help '{}' -ErrorAction SilentlyContinue
        if ($help) {{
            @{{
                Synopsis = $help.Synopsis
                Description = if ($help.Description) {{ $help.Description.Text -join ' ' }} else {{ '' }}
                Syntax = ($help.Syntax.syntaxItem | Select-Object -First 3 | ForEach-Object {{ $_.name }})
                Parameters = ($help.Parameters.parameter | Select-Object -First 10 | ForEach-Object {{
                    @{{
                        Name = $_.Name
                        Type = $_.Type.Name
                        Required = $_.Required
                        Description = $_.Description.Text -join ' '
                    }}
                }})
                Examples = ($help.Examples.example | Select-Object -First 5 | ForEach-Object {{
                    @{{
                        Title = $_.title
                        Code = $_.code
                        Remarks = $_.remarks.Text -join ' '
                    }}
                }})
            }} | ConvertTo-Json -Depth 4 -Compress
        }}
        "#,
        command
    );

    let output = ProcessCommand::new("powershell")
        .args(&["-NoProfile", "-Command", &ps_script])
        .output()
        .ok()?;

    if !output.status.success() {
        eprintln!("{RED}PowerShell error:{RESET}");
        eprintln!("{}", String::from_utf8_lossy(&output.stderr));
        return None;
    }

    let result = String::from_utf8_lossy(&output.stdout).to_string();

    if result.trim().is_empty() {
        return None;
    }

    Some(result)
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

    if !commands.contains_key(command) {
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

    eprint!("Loading help for {}...", command);
    std::io::Write::flush(&mut std::io::stderr()).ok();

    let help_json = match get_powershell_help_raw(command) {
        Some(json) => {
            eprint!("\r{}\r", " ".repeat(50));
            std::io::Write::flush(&mut std::io::stderr()).ok();
            json
        }
        None => {
            eprintln!("\r{}\r", " ".repeat(50));
            return format!(
                "{BOLD}winman:{RESET} Could not retrieve help for {YELLOW}{}{RESET}\n\
                            \nTry running: {CYAN}Get-Help {}{RESET} in PowerShell directly.",
                command, command
            );
        }
    };

    let help: serde_json::Value = match serde_json::from_str(&help_json) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("{RED}JSON parse error: {}{RESET}", e);
            eprintln!("Raw output: {}", &help_json[..help_json.len().min(200)]);
            return format!(
                "{BOLD}winman:{RESET} Failed to parse help data for {YELLOW}{}{RESET}",
                command
            );
        }
    };

    let current_date = Local::now().format("%B %Y");
    let mut output = String::new();

    // Header
    output.push_str(&format!(
        "{BOLD}{}(1){RESET}                    PowerShell Manual                    {BOLD}{}(1){RESET}\n\n",
        command.to_uppercase(),
        command.to_uppercase()
    ));

    // NAME
    output.push_str(&format!("{BOLD}NAME{RESET}\n"));
    output.push_str(&format!("       {GREEN}{}{RESET}", command));
    if let Some(synopsis) = help.get("Synopsis").and_then(|s| s.as_str()) {
        let clean = synopsis.lines().next().unwrap_or("").trim();
        if !clean.is_empty() && clean.len() < 100 {
            output.push_str(&format!(" - {}", clean));
        }
    }
    output.push_str("\n\n");

    // SYNOPSIS
    output.push_str(&format!("{BOLD}SYNOPSIS{RESET}\n"));
    if let Some(syntax) = help.get("Syntax").and_then(|s| s.as_array()) {
        for (i, item) in syntax.iter().take(3).enumerate() {
            if i > 0 {
                output.push_str("\n       ");
            } else {
                output.push_str("       ");
            }
            if let Some(name) = item.as_str() {
                output.push_str(&format!("{CYAN}{}{RESET}", name));
            }
        }
        if syntax.len() > 3 {
            output.push_str(&format!(
                "\n       {DIM}... and {} more syntax variations{RESET}",
                syntax.len() - 3
            ));
        }
    } else {
        output.push_str(&format!("       {CYAN}{}{RESET}", command));
    }
    output.push_str("\n\n");

    // DESCRIPTION
    output.push_str(&format!("{BOLD}DESCRIPTION{RESET}\n"));
    if let Some(desc) = help.get("Description").and_then(|d| d.as_str()) {
        if !desc.is_empty() {
            output.push_str(&wrap_text(desc, 70, 7));
            output.push_str("\n\n");
        } else {
            output.push_str("       No description available.\n\n");
        }
    } else {
        output.push_str("       No description available.\n\n");
    }

    // PARAMETERS
    if let Some(params) = help.get("Parameters").and_then(|p| p.as_array()) {
        if !params.is_empty() {
            output.push_str(&format!("{BOLD}PARAMETERS{RESET}\n"));
            for param in params.iter() {
                if let Some(name) = param.get("Name").and_then(|n| n.as_str()) {
                    let type_name = param.get("Type").and_then(|t| t.as_str()).unwrap_or("");
                    let required = param
                        .get("Required")
                        .and_then(|r| r.as_bool())
                        .unwrap_or(false);
                    let req_str = if required { " (required)" } else { "" };
                    let type_str = if !type_name.is_empty() {
                        format!(" <{}>", type_name)
                    } else {
                        String::new()
                    };
                    output.push_str(&format!(
                        "       {YELLOW}-{}{}{RESET}{DIM}{}{RESET}\n",
                        name, type_str, req_str
                    ));
                    if let Some(desc) = param.get("Description").and_then(|d| d.as_str()) {
                        if !desc.is_empty() {
                            output.push_str(&wrap_text(desc, 65, 14));
                            output.push_str("\n\n");
                        }
                    }
                }
            }
        }
    }

    // EXAMPLES
    if let Some(examples) = help.get("Examples").and_then(|e| e.as_array()) {
        if !examples.is_empty() {
            output.push_str(&format!("{BOLD}EXAMPLES{RESET}\n"));
            for (i, example) in examples.iter().enumerate() {
                if let Some(title) = example.get("Title").and_then(|t| t.as_str()) {
                    output.push_str(&format!("       {GREEN}{}{RESET}\n", title));
                }
                if let Some(code) = example.get("Code").and_then(|c| c.as_str()) {
                    output.push_str(&format!("              {CYAN}{}{RESET}\n", code.trim()));
                }
                if let Some(remarks) = example.get("Remarks").and_then(|r| r.as_str()) {
                    if !remarks.is_empty() {
                        output.push_str(&wrap_text(remarks, 65, 14));
                        output.push_str("\n");
                    }
                }
                if i < examples.len() - 1 {
                    output.push_str("\n");
                }
            }
            output.push_str("\n");
        }
    }

    // SEE ALSO
    output.push_str(&format!("{BOLD}SEE ALSO{RESET}\n"));
    output.push_str(&format!("       {CYAN}Get-Help {} -Full{RESET}\n", command));
    output.push_str(&format!(
        "       {CYAN}Get-Help {} -Online{RESET}\n",
        command
    ));
    output.push_str(&format!("       {CYAN}about_PowerShell(7){RESET}\n\n"));

    // Footer
    output.push_str(&format!("{BOLD}PowerShell{RESET}                       {}                           {BOLD}{}(1){RESET}", Local::now().format("%B %Y"), command.to_uppercase()));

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
               winman queries PowerShell's Get-Help to retrieve full documentation.\n\
               This may take a moment for the first query.",
        count
    )
}

fn version() {
    let version = env!("CARGO_PKG_VERSION");
    println!("{BOLD}winman{RESET} version {GREEN}{}{RESET}", version);
}
