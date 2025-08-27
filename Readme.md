# ArtEngine CLI

Command-line interface for ArtEngine.

## 📦 Requirements

- **Java 17+**
- **Maven 3.8+**
- Git, curl/wget (for installation scripts)

Make sure `java -version` and `mvn -version` work.

---

## 🚀 Installation

Prebuilt binaries are available in the **GitLab Package Registry**.  
You can install them with a single command depending on your system.

### Linux

```bash
curl -L "https://gitlab.com/radziuDev/artengine-cli/-/packages/generic/artengine/latest/artEngineCLI-linux" \
  -o /usr/local/bin/artengine && chmod +x /usr/local/bin/artengine
```

### macOS

```bash
curl -L "https://gitlab.com/radziuDev/artengine-cli/-/packages/generic/artengine/latest/artEngineCLI-macos" \
  -o /usr/local/bin/artengine && chmod +x /usr/local/bin/artengine
```

### Windows (PowerShell, run as Administrator)

```bash
Invoke-WebRequest `
  -Uri "https://gitlab.com/radziuDev/artengine-cli/-/packages/generic/artengine/latest/artEngineCLI-windows.exe" `
  -OutFile "C:\Program Files\ArtEngine\artengine.exe"

setx PATH "%PATH%;C:\Program Files\ArtEngine"
```

### 🔧 Usage

After installation you can run:

```bash
artengine --help
```

### 🆕 Updating
Just re-run the installation command with the desired version
