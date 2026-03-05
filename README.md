# WinMan
![Rust](https://img.shields.io/badge/rust-%23000000.svg?style=for-the-badge&logo=rust&logoColor=white)
   ![Windows](https://img.shields.io/badge/Windows-0078D6?style=for-the-badge&logo=windows&logoColor=white)
A Windows manual page like linux's `man` command. Built with Rust.

![WindowsTerminal_cHm3EBWWBB](https://github.com/user-attachments/assets/3f1c36bf-8779-4711-a5b7-335886ddefdd)


## Features

- PowerShell command management
- Manual page generation for powershell commands
- Easy-to-use command-line interface

## Building from Source

### Prerequisites

- Rust toolchain (https://rustup.rs/)
- WiX Toolset v3 (https://wixtoolset.org/releases/)

### Build Steps

1. Clone the repository:
```bash
git clone https://github.com/LoreRealm/winman.git
cd winman
```

2. Build the executable:
```bash
cargo build --release
```

3. Build the MSI installer:
```powershell
.\build_msi.ps1
```

## Installation

### From MSI

1. Download the latest `winman.msi` from [Releases](https://github.com/LoreRealm/winman/releases)
2. Run the MSI installer
3. The installer will:
   - Install `winman.exe` to `C:\Program Files\WinMan\`
   - Install `commands.json` to `C:\Program Files\WinMan\data\`
   - Add the installation directory to your system PATH

### From Source

After building, you can run the executable directly from:
```
target\release\winman.exe
```

## Usage

After installation, you can run WinMan from any command prompt or PowerShell window:

```powershell
USAGE
winman [command]

Display PowerShell command documentation in man page format.
Currently loaded: 714 commands

OPTIONS
-h, --help         Display this help message
-v, --version      Display the version number

EXAMPLES
winman Get-Process
winman Get-Service
winman Start-Process

NOTES
winman queries PowerShell's Get-Help to retrieve full documentation.
This may take a moment for the first query.
```

## Project Structure

```
winman/
├── src/              # Rust source code
├── data/             # Data files (commands.json)
├── target/           # Build output (ignored by git)
├── winman.wxs        # WiX installer configuration
├── build_msi.ps1     # MSI build script
├── generate_commands.ps1  # Commands data generator
├── Cargo.toml        # Rust project configuration
└── README.md         # This file
```

## Development

built entirely with Rust

### Building

```bash
cargo build
```

### Running Tests

```bash
cargo test
```

### Creating a Release Build

```bash
cargo build --release
```

### Building the Installer

```powershell
.\build_msi.ps1
```

For a clean build:
```powershell
.\build_msi.ps1 -Clean
```

## Contributing
    Contributions are welcome! Please feel free to submit a Pull Request.
    
    1. Fork the repository
    2. Create your feature branch (`git checkout -b feature/AmazingFeature`)
    3. Commit your changes (`git commit -m 'Add some AmazingFeature'`)
    4. Push to the branch (`git push origin feature/AmazingFeature`)
    5. Open a Pull Request
## License

This project is licensed under the GNU General Public License v3.0 - see the [LICENSE](LICENSE) file for details.

[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)

## Author

Lorerealm
