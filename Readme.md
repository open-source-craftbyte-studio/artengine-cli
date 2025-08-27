# ArtEngine CLI

Command-line interface for ArtEngine.

## 📦 Requirements

- **Java 17+**
- **Maven 3.8+**

Make sure `java -version` and `mvn -version` work.

---

## 🚀 Installation

Prebuilt binaries are available in the **GitLab Package Registry**.  
You can install them with a single command depending on your system.

### Linux

```bash
sudo curl -L "https://gitlab.com/api/v4/projects/radziuDev%2Fartengine-cli/packages/generic/artengine/latest/artEngineCLI-linux" -o /usr/local/bin/artEngineCLI && sudo chmod +x /usr/local/bin/artEngineCLI
```

### macOS

```bash
sudo curl -L "https://gitlab.com/api/v4/projects/radziuDev%2Fartengine-cli/packages/generic/artengine/latest/artEngineCLI-macos" -o /usr/local/bin/artEngineCLI && sudo chmod +x /usr/local/bin/artEngineCLI
```

### Windows (PowerShell, run as Administrator and restart shell after)

```bash
$url = "https://gitlab.com/api/v4/projects/radziuDev%2Fartengine-cli/packages/generic/artengine/latest/artEngineCLI-windows.exe"
[System.Net.ServicePointManager]::SecurityProtocol = [System.Net.SecurityProtocolType]::Tls12
Invoke-WebRequest $url -OutFile "$env:ProgramFiles\artEngineCLI.exe"

$path = [Environment]::GetEnvironmentVariable('PATH', 'User')
[Environment]::SetEnvironmentVariable('PATH', "$path;$env:ProgramFiles", 'User')
```

### 🔧 Usage

After installation you can run:

```bash
artEngineCLI --help
```

### 🆕 Updating
Just re-run the installation command with the desired version
