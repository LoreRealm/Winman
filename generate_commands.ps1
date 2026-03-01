# generate_commands.ps1 - Generates commands.json from PowerShell help
Write-Host "  Generating commands.json from PowerShell cmdlets..."

# Create data directory if it doesn't exist
$dataDir = "data"
if (!(Test-Path $dataDir))
{
    New-Item -ItemType Directory -Path $dataDir | Out-Null
}

# Get all PowerShell commands
$commands = Get-Command -CommandType Cmdlet, Function | Select-Object Name, CommandType, Module

# Create a simplified commands structure
$commandsData = @{
    commands = $commands | ForEach-Object {
        @{
            name = $_.Name
            type = $_.CommandType.ToString()
            module = if ($_.Module)
            { $_.Module.Name 
            } else
            { "Built-in" 
            }
        }
    }
    generated = (Get-Date).ToString("yyyy-MM-dd HH:mm:ss")
}

# Convert to JSON and save
$commandsData | ConvertTo-Json -Depth 3 | Set-Content -Path "$dataDir\commands.json" -Encoding UTF8

Write-Host "  ✓ Generated commands.json with $($commands.Count) commands"
