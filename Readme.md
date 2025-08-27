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
curl -L "https://gitlab.com/radziuDev/artengine-cli/-/packages/generic/artengine/latest/artEngineCLI-linux" \
  -o /usr/local/bin/artEngineCLI && chmod +x /usr/local/bin/artEngineCLI
```

### macOS

```bash
curl -L "https://gitlab.com/radziuDev/artengine-cli/-/packages/generic/artengine/latest/artEngineCLI-macos" \
  -o /usr/local/bin/artEngineCLI && chmod +x /usr/local/bin/artEngineCLI
```

### Windows (PowerShell, run as Administrator)

```bash
Invoke-WebRequest `
  -Uri "https://gitlab.com/radziuDev/artengine-cli/-/packages/generic/artengine/latest/artEngineCLI-windows.exe" `
  -OutFile "C:\Program Files\ArtEngine\artEngineCLI.exe"

setx PATH "%PATH%;C:\Program Files\ArtEngine"
```

### 🔧 Usage

After installation you can run:

```bash
artengine --help
```

### 🆕 Updating
Just re-run the installation command with the desired version
