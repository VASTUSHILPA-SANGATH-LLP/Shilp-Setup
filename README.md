# Shilp Setup

Desktop project-folder and studio-template manager built with **Tauri v2**, **React + TypeScript**, and **Rust** for macOS (Universal) and Windows.

## What It Does

- **Consistent Studio Folder Structure**: Creates `<ProjectID>_<ABV>` projects and `<SubID>_<Sub_Name>` sub-projects from [template.json](src-tauri/resources/template.json) (`01_PLN`, `02_Documentation`, `03_Correspondance`, `04_Site`, `05_Other`, and their subfolders), with a live folder tree preview before creation.
- **Two-Way Filesystem Sync**: Watches `<root>/<UserName>/projects/` with `notify` (300 ms debounce) and rescans on launch and window focus so folders created, renamed, or moved in Finder/Explorer appear automatically.
- **In-Place Editing with Disk Sync**: Edit Project Name, Project ID, Abbreviation, and Sub-project ID/Name directly in the detail view — matching folders on disk are renamed automatically and checked for collisions.
- **Repair & Cleanup**: Detects missing template folders (`Create missing folders`), tracks extra folders (`extra`), and supports confirmed deletion of individual sub-project folders or entire projects.
- **macOS & Windows Ready**: Supports macOS Universal (`.dmg`) and Windows (`.exe` / `.msi`), light and dark themes, and small/split-screen window resizing down to `640x480`.

## Tech Stack

- **Frontend**: React, TypeScript, Vite, Lucide icons (`src/`)
- **Backend**: Rust, Tauri v2, `notify`, `chrono`, `uuid`, `serde` (`src-tauri/`)

## Local Development

```bash
npm install
npm run tauri dev
```

To build a production installer locally:

```bash
npm run tauri build
```

## Releases

Tagged releases (`v*`) are built automatically via [.github/workflows/release.yml](.github/workflows/release.yml) for:

- **macOS**: Universal `.dmg` and `.app.tar.gz`
- **Windows**: x64 NSIS `.exe` and `.msi`

> **macOS Gatekeeper note**: Builds are currently unsigned. On first launch on macOS, right-click **Shilp Setup.app** -> **Open**, or run `xattr -cr "/Applications/Shilp Setup.app"` in Terminal if macOS blocks the unverified app.
