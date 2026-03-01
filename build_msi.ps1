# build_msi.ps1 - Build WinMan MSI Installer
param(
    [switch]$Clean
)

Write-Host "================================" -ForegroundColor Cyan
Write-Host "   WinMan MSI Builder" -ForegroundColor Cyan
Write-Host "================================" -ForegroundColor Cyan
Write-Host ""

$ErrorActionPreference = "Stop"

# Clean build artifacts if requested
if ($Clean)
{
    Write-Host "[Clean] Removing previous build artifacts..." -ForegroundColor Yellow
    if (Test-Path "target")
    { Remove-Item -Recurse -Force "target" 
    }
    if (Test-Path "*.msi")
    { Remove-Item -Force "*.msi" 
    }
    if (Test-Path "*.wixobj")
    { Remove-Item -Force "*.wixobj" 
    }
    if (Test-Path "*.wixpdb")
    { Remove-Item -Force "*.wixpdb" 
    }
    Write-Host "  ✓ Clean complete" -ForegroundColor Green
    Write-Host ""
}

# Step 1: Generate commands.json
Write-Host "[1/5] Checking commands.json..." -ForegroundColor Yellow
if (!(Test-Path "data\commands.json") -or $Clean)
{
    Write-Host "  Generating commands.json..."
    if (Test-Path ".\generate_commands.ps1")
    {
        & .\generate_commands.ps1
    } else
    {
        # Create data directory
        if (!(Test-Path "data"))
        {
            New-Item -ItemType Directory -Path "data" | Out-Null
        }
        # Create a basic commands.json
        @{
            commands = @()
            generated = (Get-Date).ToString("yyyy-MM-dd HH:mm:ss")
        } | ConvertTo-Json | Set-Content -Path "data\commands.json" -Encoding UTF8
        Write-Host "  ✓ Created basic commands.json" -ForegroundColor Green
    }
} else
{
    Write-Host "  ✓ commands.json exists" -ForegroundColor Green
}
Write-Host ""

# Step 2: Build Rust release
Write-Host "[2/5] Building release..." -ForegroundColor Yellow
cargo build --release --bin winman
if ($LASTEXITCODE -ne 0)
{
    Write-Host "  ✗ Build failed!" -ForegroundColor Red
    exit 1
}
Write-Host "  ✓ Build complete" -ForegroundColor Green
Write-Host ""

# Step 3: Verify WiX toolset
Write-Host "[3/5] Checking WiX Toolset..." -ForegroundColor Yellow
$candle = Get-Command candle.exe -ErrorAction SilentlyContinue
$light = Get-Command light.exe -ErrorAction SilentlyContinue

if (!$candle -or !$light)
{
    Write-Host "  ✗ WiX Toolset not found!" -ForegroundColor Red
    Write-Host "  Please install WiX Toolset from: https://wixtoolset.org/releases/" -ForegroundColor Yellow
    Write-Host "  Or install via: dotnet tool install --global wix" -ForegroundColor Yellow
    exit 1
}
Write-Host "  ✓ WiX Toolset found" -ForegroundColor Green
Write-Host ""

# Step 4: Compile WiX source
Write-Host "[4/5] Compiling WiX source..." -ForegroundColor Yellow
& candle.exe winman.wxs
if ($LASTEXITCODE -ne 0)
{
    Write-Host "  ✗ WiX compilation failed!" -ForegroundColor Red
    exit 1
}
Write-Host "  ✓ WiX compilation complete" -ForegroundColor Green
Write-Host ""

# Step 5: Link and create MSI
Write-Host "[5/5] Creating MSI package..." -ForegroundColor Yellow
& light.exe winman.wixobj -out winman.msi
if ($LASTEXITCODE -ne 0)
{
    Write-Host "  ✗ MSI creation failed!" -ForegroundColor Red
    exit 1
}
Write-Host "  ✓ MSI package created: winman.msi" -ForegroundColor Green
Write-Host ""

# Clean up intermediate files
Remove-Item -Force winman.wixobj -ErrorAction SilentlyContinue
Remove-Item -Force winman.wixpdb -ErrorAction SilentlyContinue

Write-Host "================================" -ForegroundColor Cyan
Write-Host "   Build Complete!" -ForegroundColor Green
Write-Host "================================" -ForegroundColor Cyan
Write-Host "MSI Location: $(Resolve-Path winman.msi)" -ForegroundColor Cyan
Write-Host ""
Write-Host "Installation will:" -ForegroundColor Yellow
Write-Host "  • Install winman.exe to C:\Program Files\WinMan\" -ForegroundColor White
Write-Host "  • Install commands.json to C:\Program Files\WinMan\data\" -ForegroundColor White
Write-Host "  • Add C:\Program Files\WinMan\ to system PATH" -ForegroundColor White
Write-Host ""
