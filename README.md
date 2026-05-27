[中文文档](README.zh.md)

# md-maker

A lightweight desktop Markdown file creator built with Tauri 2 + Svelte 5 + Milkdown.

---

## Features

- **Markdown Editor** -- Rich-text editing powered by Milkdown (CommonMark)
- **Quick Create** -- Save `.md` files to any folder with one click or `Ctrl+Enter`
- **Chinese / English UI** -- Toggle language with one click, preference persisted
- **Security** -- Path traversal protection, file overwrite prevention, filename sanitization, 10MB content limit, restrictive CSP

---

## Tech Stack

| Layer | Technology |
|---|---|
| Frontend | Svelte 5 |
| Build | Vite 6 |
| Desktop | Tauri 2.0 |
| Editor | Milkdown (CommonMark) |
| Backend | Rust |

---

## Project Structure

```
md-maker/
├── index.html                 # Entry HTML
├── package.json               # Dependencies
├── vite.config.js             # Vite config
├── svelte.config.js           # Svelte config
├── src/
│   ├── main.js                # Svelte entry
│   └── App.svelte             # Main component
├── src-tauri/
│   ├── Cargo.toml             # Rust dependencies
│   ├── build.rs               # Tauri build script
│   ├── tauri.conf.json        # Tauri config
│   ├── capabilities/
│   │   └── default.json       # Permissions
│   ├── src/
│   │   ├── main.rs            # Rust entry
│   │   └── lib.rs             # Tauri commands
│   └── icons/                 # App icons
└── dist/                      # Build output
```

---

## Getting Started

### Prerequisites

- [Node.js](https://nodejs.org/) >= 18
- [Rust](https://rustup.rs/) >= 1.70
- [Tauri Prerequisites](https://v2.tauri.app/start/prerequisites/) -- Platform-specific dependencies (WebView2, etc.)

### Install & Run

```bash
# Install dependencies
npm install

# Development mode
npm run tauri dev

# Production build
npm run tauri build
```

---

## Usage

1. Enter a file title in the input field
2. Click "Select Folder" to choose a save location
3. Write your Markdown content in the editor
4. Click "Create .md File" or press `Ctrl+Enter`

---

## Keyboard Shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl+Enter` | Create file |

---

## Security

- **Path Traversal Protection** -- Directory path is canonicalized; post-join containment check ensures the file stays inside the chosen directory
- **Filename Sanitization** -- Illegal characters (`/\:*?"<>|`), control characters, Unicode BiDi overrides, zero-width characters, and full-width lookalikes are all stripped
- **Atomic File Creation** -- Uses `create_new(true)` to atomically prevent overwriting existing files (no TOCTOU race)
- **Content Size Limit** -- File content is capped at 10MB (bytes)
- **Minimal Permissions** -- Only `core:default` and `dialog:allow-open` are granted to the frontend
- **Content Security Policy** -- Restrictive CSP blocks external scripts, connections, images, fonts, objects, and inline scripts

---

## License

MIT
