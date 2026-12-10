# Shilp Setup UI Audit

Audit date: 2026-12-10  
Source root: `D:\Sangath Intenship\Project 4\shilp-setup`  
Capture method: Because the Tauri desktop window could not be screenshotted directly from headless automation without modifying app code, screenshots and `getComputedStyle` measurements were captured by running the Vite dev server (`http://127.0.0.1:4173`) in headless Chromium via Playwright with an in-memory `window.__TAURI_INTERNALS__` mock using the real `src-tauri/resources/template.json`, at `1000x680` (default) and `820x560` (minimum) in both `prefers-color-scheme: light` and `prefers-color-scheme: dark`. Note that Windows `data-platform` defaults to solid surfaces; macOS overlay title bar and vibrancy (`NSVisualEffectMaterial::Sidebar`) are macOS-only runtime behaviors and are documented from source.

---

## A. Window Setup

From `src-tauri/tauri.conf.json`, `src-tauri/tauri.macos.conf.json`, and `src-tauri/src/lib.rs`:

| Setting | Base (`tauri.conf.json`) | macOS Override (`tauri.macos.conf.json` / `lib.rs`) | Active on Windows |
| --- | --- | --- | --- |
| Product name | `"Shilp Setup"` | Inherited | Yes (`"Shilp Setup"`) |
| Identifier | `"com.shilp.setup"` | Inherited | Yes |
| Window title | `"Shilp Setup"` | `"Shilp Setup"` | Yes |
| Default size | `1000 x 680` | `1000 x 680` | Yes (`1000 x 680`) |
| Minimum size | `820 x 560` | `820 x 560` | Yes (`820 x 560`) |
| Title bar style | Native OS default (omitted) | `"Overlay"` | **No** (native Win32 title bar) |
| Hidden title | Not set (`false`) | `true` | **No** |
| Transparent | Not set (`false`) | `true` | **No** (opaque window) |
| `macOSPrivateApi` | Not set (`false`) | `true` (`tauri` `macos-private-api` feature under `target_os = "macos"`) | **No** |
| Window vibrancy | None | `#[cfg(target_os = "macos")] window_vibrancy::apply_vibrancy(&window, NSVisualEffectMaterial::Sidebar, None, None)` | **No** (plain solid sidebar) |
| Translucent sidebar CSS | Solid `--bg-sidebar` | Triggered only when `navigator.platform.toUpperCase().includes("MAC")` sets `html[data-platform="macos"]` | **No** |

---

## B. Design Tokens

Defined in `src/App.css` on `:root` and overridden inside `@media (prefers-color-scheme: dark)`:

| Token | Light Mode Value | Light Computed (`rgb/rgba`) | Dark Mode Value | Dark Computed (`rgb/rgba`) |
| --- | --- | --- | --- | --- |
| `--font-sans` | `-apple-system, BlinkMacSystemFont, "SF Pro Text", system-ui, sans-serif` | Same | Same | Same |
| `--font-mono` | `ui-monospace, "SF Mono", Menlo, monospace` | Same | Same | Same |
| `--bg` | `#ffffff` | `rgb(255, 255, 255)` | `#1e1e1e` | `rgb(30, 30, 30)` |
| `--bg-sidebar` | `#f4f4f2` (macOS translucent override: `rgba(244, 244, 242, 0.72)`) | `rgb(244, 244, 242)` | `#262626` (macOS translucent override: `rgba(38, 38, 38, 0.72)`) | `rgb(38, 38, 38)` |
| `--text` | `#1d1d1f` | `rgb(29, 29, 31)` | `#f2f2f2` | `rgb(242, 242, 242)` |
| `--text-secondary` | `#6e6e73` | `rgb(110, 110, 115)` | `#9a9aa0` | `rgb(154, 154, 160)` |
| `--border` | `rgba(0, 0, 0, 0.08)` | `rgba(0, 0, 0, 0.08)` | `rgba(255, 255, 255, 0.10)` | `rgba(255, 255, 255, 0.1)` |
| `--field-border` | `rgba(0, 0, 0, 0.12)` | `rgba(0, 0, 0, 0.12)` | `rgba(255, 255, 255, 0.12)` | `rgba(255, 255, 255, 0.12)` |
| `--field-bg` | `#ffffff` | `rgb(255, 255, 255)` | `#2a2a2a` | `rgb(42, 42, 42)` |
| `--accent` | `#5e8e6e` | `rgb(94, 142, 110)` | `#6fa383` | `rgb(111, 163, 131)` |
| `--accent-hover` | `#4f7d5f` | `rgb(79, 125, 95)` | `#7fb293` | `rgb(127, 178, 147)` |
| `--accent-tint` | `#dcebdf` | `rgb(220, 235, 223)` | `rgba(111, 163, 131, 0.20)` | `rgba(111, 163, 131, 0.2)` |
| `--text-on-tint` | `#2e5a3d` | `rgb(46, 90, 61)` | `#a9d1b7` | `rgb(169, 209, 183)` |
| `--danger` | `#c0392b` | `rgb(192, 57, 43)` | `#e5675b` | `rgb(229, 103, 91)` |
| `--danger-tint` | `rgba(192, 57, 43, 0.10)` | `rgba(192, 57, 43, 0.1)` | `rgba(229, 103, 91, 0.15)` | `rgba(229, 103, 91, 0.15)` |
| `--radius` | `8px` | `8px` | `8px` | `8px` |
| `--field-height` | `30px` | `30px` | `30px` | `30px` |
| `--button-height` | `32px` | `32px` | `32px` | `32px` |
| `--transition-fast` | `120ms` | `0.12s` | `120ms` | `0.12s` |

Spacing values in CSS (not tokenized as CSS variables): `2px`, `3px`, `4px`, `6px`, `8px`, `10px`, `12px`, `14px`, `16px`, `18px`, `20px`, `22px` (`sidebar-drag-space`), `24px`, `26px` (`sidebar-subprojects` left pad), `28px`.

---

## C. Typography

Base font family on `:root`: `-apple-system, BlinkMacSystemFont, "SF Pro Text", system-ui, sans-serif` (note: `<button>` elements without explicit `font-family` inherit browser default `Arial` at `13.3333px`, observed on `.sidebar-chevron-btn` and `.icon-btn-round`).  
Monospace stack: `ui-monospace, "SF Mono", Menlo, monospace`.

| Text Style | Class / Selector | Font Family | Size | Weight | Line Height (CSS / Computed) | Letter Spacing | Light Color | Dark Color |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Screen title | `.screen-title` | `--font-sans` | `20px` | `600` | `1.25` / `25px` | `normal` | `#1d1d1f` | `#f2f2f2` |
| Body / base | `:root`, `.step-prompt`, `.dialog-message` | `--font-sans` | `13px` | `400` | `1.45` / `18.85px` | `normal` | `#1d1d1f` | `#f2f2f2` |
| Section heading | `.section-heading` | `--font-sans` | `13px` | `600` | `1.45` / `18.85px` | `normal` | `#1d1d1f` | `#f2f2f2` |
| Labels / info labels | `.field-label`, `.info-label` | `--font-sans` | `11px` | `500` | `1.45` / `15.95px` | `normal` | `#6e6e73` | `#9a9aa0` |
| Sidebar / Preview header labels | `.sidebar-label`, `.preview-header` | `--font-sans` | `11px` | `600` | `1.45` / `15.95px` | `normal` | `#6e6e73` | `#9a9aa0` |
| Field input text | `.text-input` | `--font-sans` | `13px` | `400` | `normal` (inside `30px` box) | `normal` | `#1d1d1f` | `#f2f2f2` |
| Primary / Secondary / Text / Danger buttons | `.btn`, `.btn-text` | `--font-sans` | `13px` | `500` | `normal` | `normal` | `#ffffff` (primary/danger), `#1d1d1f` (secondary), `#5e8e6e` (text) | `#ffffff` (primary/danger), `#f2f2f2` (secondary), `#6fa383` (text) |
| Quiet remove button | `.btn-text-danger` | `--font-sans` | `12px` | `500` | `normal` | `normal` | `#6e6e73` (hover `#c0392b`) | `#9a9aa0` (hover `#e5675b`) |
| Sidebar project name | `.sidebar-project-name` | `--font-sans` | `13px` | `500` | `1.3` / `16.9px` | `normal` | `#1d1d1f` (selected `#2e5a3d`) | `#f2f2f2` (selected `#a9d1b7`) |
| Sidebar project folder | `.sidebar-project-folder` | `--font-sans` | `11px` | `400` | `1.25` / `13.75px` | `normal` | `#6e6e73` (selected `#2e5a3d`, `opacity: 0.85`) | `#9a9aa0` (selected `#a9d1b7`, `opacity: 0.85`) |
| Sidebar sub-project row | `.sidebar-subproject-item` | `--font-sans` | `12px` | `400` | `1.45` / `17.4px` | `normal` | `#6e6e73` | `#9a9aa0` |
| Info value | `.info-value` | `--font-sans` | `13px` | `500` | `1.45` / `18.85px` | `normal` | `#1d1d1f` (danger `#c0392b`) | `#f2f2f2` (danger `#e5675b`) |
| Info value mono | `.info-value.is-mono` | `--font-mono` | `12px` | `500` | `1.45` / `17.4px` | `normal` | `#1d1d1f` | `#f2f2f2` |
| Detail sub-project folder | `.detail-sub-folder` | `--font-mono` | `12px` | `400` | `1.45` / `17.4px` | `normal` | `#6e6e73` | `#9a9aa0` |
| Detail folder count / preview footer | `.detail-sub-count`, `.preview-footer` | `--font-sans` | `12px` / `11px` | `400` | `17.4px` / `15.95px` | `normal` | `#6e6e73` (missing `#c0392b`) | `#9a9aa0` (missing `#e5675b`) |
| Preview tree row | `.tree-node-row` | `--font-mono` | `12px` | `400` | `1.4` / `16.8px` | `normal` | `#1d1d1f` (placeholder `#6e6e73`) | `#f2f2f2` (placeholder `#9a9aa0`) |
| Path preview box | `.path-preview` | `--font-mono` | `12px` | `400` | `1.45` / `17.4px` | `normal` | `#6e6e73` | `#9a9aa0` |
| Field error text | `.field-error` | `--font-sans` | `11px` | `400` | `1.35` / `14.85px` | `normal` | `#c0392b` | `#e5675b` |
| Error banner / path | `.error-banner` / `.error-banner-path` | `--font-sans` / `--font-mono` | `12px` / `11px` | `400` | `16.8px` / `15.4px` | `normal` | `#c0392b` | `#e5675b` |
| Inline success banner | `.inline-success-banner` | `--font-sans` | `12px` | `500` | `1.45` | `normal` | `#2e5a3d` | `#a9d1b7` |

---

## D. Per-Screen Element Inventory

Note: "Light / Dark" values are stated as `Light / Dark` wherever colors differ. Unless noted, `box-shadow: none`, no animations exist (only CSS `transition`), and icons come from `lucide-react`.

### Screen 1: First launch, step 1 (name)
File: `src/components/FirstLaunch.tsx` (`FirstLaunch`) + `src/App.css`

- `main.centered-screen`: `1000 x 680px`, `padding: 24px`, `margin: 0`, `display: flex; align-items: center; justify-content: center`, bg `#ffffff / #1e1e1e`, border none, radius `0`.
- `div.card`: `380 x 190.94px`, `padding: 24px`, `margin: 0`, bg `#ffffff / #1e1e1e`, border `1px solid rgba(0,0,0,0.08) / rgba(255,255,255,0.10)`, radius `8px`, shadow `none`.
- `h1.screen-title` ("Welcome to Shilp Setup"): `330 x 25px`, `padding: 0`, `margin: 0 0 16px`, `20px` weight `600`, color `#1d1d1f / #f2f2f2`.
- `div.field-group`: `330px` wide, `display: flex; flex-direction: column; gap: 6px; margin-bottom: 16px`.
- `label.field-label` ("Your name"): `330 x 15.94px`, `11px` weight `500`, color `#6e6e73 / #9a9aa0`.
- `input#user-name-input.text-input`: `330 x 30px`, `padding: 0 10px`, bg `#ffffff / #2a2a2a`, border `1px solid rgba(0,0,0,0.12) / rgba(255,255,255,0.12)`, radius `8px`, `13px` weight `400`, color `#1d1d1f / #f2f2f2`, transition `border-color 120ms ease`. Focus: `border-color: #5e8e6e / #6fa383`. Error (`.has-error`): `border-color: #c0392b / #e5675b`. No `:hover`, `:active`, or `:disabled` style.
- `span.field-error` (when invalid): `11px` weight `400`, line-height `1.35`, color `#c0392b / #e5675b`.
- `button.btn.btn-primary` ("Continue"): `330 x 32px`, `padding: 0 14px`, `gap: 6px`, bg `#5e8e6e / #6fa383`, border `1px solid transparent`, radius `8px`, `13px` weight `500`, color `#ffffff`, transition `background-color 120ms ease, color 120ms ease`. Hover: bg `#4f7d5f / #7fb293`. Focus-visible: `outline: 2px solid var(--accent); outline-offset: 2px`. No `:active` or `:disabled` style.

### Screen 2: First launch, step 2 (choose folder)
File: `src/components/FirstLaunch.tsx` (`FirstLaunch`)

- `main.centered-screen`: `1000 x 680px` (same as Screen 1).
- `div.card`: `380 x 253.23px` (with chosen path visible), `padding: 24px`, border `1px solid rgba(0,0,0,0.08) / rgba(255,255,255,0.10)`, radius `8px`.
- `h1.screen-title` ("Welcome to Shilp Setup"): `330 x 25px`, `margin: 0 0 16px`, `20px` weight `600`.
- `p.step-prompt` ("Choose where to keep your projects"): `330 x 18.84px`, `margin: 0 0 12px`, `13px` weight `400`, color `#1d1d1f / #f2f2f2`.
- `div.field-group`: `330px` wide, `gap: 6px`, `margin-bottom: 16px`.
- `button.btn.btn-secondary` ("Choose folder"): `330 x 32px` (stretches full card inner width inside flex column), `padding: 0 14px`, `gap: 6px`, bg `#ffffff / #2a2a2a`, border `1px solid rgba(0,0,0,0.12) / rgba(255,255,255,0.12)`, radius `8px`, `13px` weight `500`, color `#1d1d1f / #f2f2f2`, transition `background-color 120ms ease, color 120ms ease`. Hover: bg `#f4f4f2 / #262626`. Focus-visible: `2px` accent outline. No `:active` or `:disabled`.
- `p.path-preview` (when folder chosen): `330 x 35.39px` (1 line), `padding: 8px 10px`, `margin: 10px 0 0`, bg `#f4f4f2 / #262626`, border `1px solid rgba(0,0,0,0.08) / rgba(255,255,255,0.10)`, radius `8px`, `--font-mono`, `12px`, line-height `17.4px`, color `#6e6e73 / #9a9aa0`.
- `button.btn.btn-primary` ("Get started"): `330 x 32px` (same tokens as Step 1 primary button).

### Screen 3: Main window empty state (no projects)
Files: `src/App.tsx`, `src/components/Sidebar.tsx`, `src/components/EmptyState.tsx`

- `div.main-layout`: `1000 x 680px`, `display: flex`, bg `#ffffff / #1e1e1e`.
- `aside.sidebar`: `240 x 680px`, `padding: 12px 10px`, bg `#f4f4f2 / #262626`, `border-right: 1px solid rgba(0,0,0,0.08) / rgba(255,255,255,0.10)`.
  - `div.sidebar-drag-space`: `219 x 22px`.
  - `div.sidebar-label` ("Projects"): `219 x 23.94px`, `padding: 0 8px 8px`, `11px` weight `600`, color `#6e6e73 / #9a9aa0`.
  - `div.sidebar-list`: `flex: 1`, `gap: 2px`, empty.
  - `div.sidebar-footer`: `padding-top: 8px`, `border-top: 1px solid var(--border)`.
  - `button.sidebar-new-btn` ("New project"): `219 x 32px`, `padding: 0 10px`, `gap: 8px`, bg `transparent`, radius `8px`, `13px` weight `500`, color `#1d1d1f / #f2f2f2`, transition `background-color 120ms ease, color 120ms ease`. Hover: bg `var(--border)`. Icon: `lucide-react` `Plus` (`size={15}`).
- `main.main-area`: `760 x 680px`, `display: flex; flex-direction: column`, bg `#ffffff / #1e1e1e`.
- `div.empty-state`: `760 x 680px`, `padding: 24px`, centered flex column.
  - `h1.screen-title` ("Start your first project"): `199.92 x 25px`, `margin: 0 0 8px`, `20px` weight `600`.
  - `p.empty-state-body`: `332.61 x 18.84px`, `max-width: 340px`, `margin: 0 0 18px`, `13px` weight `400`, color `#6e6e73 / #9a9aa0`.
  - `button.btn.btn-primary` ("New project"): `101.7 x 32px` (`width: auto` override), `padding: 0 14px`, radius `8px`, bg `#5e8e6e / #6fa383`, color `#ffffff`.

### Screen 4: Sidebar with several projects, one expanded, one selected
File: `src/components/Sidebar.tsx` (`Sidebar`)

- `aside.sidebar`: `240 x 680px`, `padding: 12px 10px`, bg `#f4f4f2 / #262626`, `border-right: 1px solid var(--border)`.
- `div.sidebar-project-group`: vertical flex column.
- `div.sidebar-project-row` (unselected): `219 x 43.64px`, `padding: 6px 8px`, `gap: 4px`, bg `transparent`, radius `8px`, color `#1d1d1f / #f2f2f2`, transition `background-color 120ms ease, color 120ms ease`. Hover: bg `var(--border)`.
- `div.sidebar-project-row.is-selected`: `219 x 43.64px`, `padding: 6px 8px`, `gap: 4px`, bg `#dcebdf / rgba(111,163,131,0.20)`, color `#2e5a3d / #a9d1b7`, radius `8px`.
- `button.sidebar-chevron-btn`: `18 x 18px`, `margin: 1px 0 0`, `padding: 0`, radius `4px`, bg `transparent` (hover `var(--border)`), color `#6e6e73 / #9a9aa0` (when parent selected: `#2e5a3d / #a9d1b7`), transition `background-color 120ms ease, color 120ms ease`. Icons: `lucide-react` `ChevronRight` / `ChevronDown` (`size={13}`).
- `div.sidebar-project-text`: `flex: 1`, `gap: 1px`.
  - `span.sidebar-project-name`: `181 x 16.89px`, `13px` weight `500`, line-height `16.9px`, ellipsis truncation.
  - `span.sidebar-project-folder`: `181 x 13.75px`, `11px` weight `400`, line-height `13.75px`, color `#6e6e73 / #9a9aa0` (selected: `#2e5a3d / #a9d1b7`, `opacity: 0.85`), ellipsis truncation.
- `div.sidebar-subprojects`: `padding: 2px 0 4px 26px`, `gap: 1px`.
  - `div.sidebar-subproject-item`: `193 x 23.39px`, `padding: 3px 6px`, radius `5px`, `12px` weight `400`, line-height `17.4px`, color `#6e6e73 / #9a9aa0`, non-interactive (`div`), ellipsis truncation.
- `button.sidebar-new-btn`: `219 x 32px` at bottom footer (`border-top: 1px solid var(--border)`, `padding-top: 8px`). Selected state (`.is-selected`) uses `--accent-tint` / `--text-on-tint`. Icon: `lucide-react` `Plus` (`size={15}`).

### Screen 5: New project screen, empty
File: `src/components/NewProject.tsx` (`NewProject`, `PreviewTreeNode`)

- Default `1000 x 680`: `sidebar` (`240px`) + `mainArea` (`760 x 680px`), split into `newProjectFormCol` (`460px` wide) + `previewColumn` (`300px` wide).
- Minimum `820 x 560`: `sidebar` (`240px`) + `mainArea` (`580 x 560px`), split into `newProjectFormCol` (`280px` wide) + `previewColumn` (`300px` wide).
- `div.new-project-scroll`: `padding: 24px 28px 16px`, `overflow-y: auto`.
  - `h1.screen-title` ("New project"): `404 x 25px` (at 1000px), `margin: 0 0 16px`, `20px` weight `600`.
  - `div.field-group` ("Project name"): `gap: 6px`, `margin-bottom: 16px`. Label `11px` weight `500`. `input#project-name-input.text-input`: `404 x 30px` (`autoFocus` green border `#5e8e6e / #6fa383` on open).
  - `div.field-row-2` ("Project ID" + "Abbreviation"): 2-col CSS grid (`repeat(2, 1fr)` -> `1fr 1fr`), `gap: 12px`, each input `196 x 30px` at 1000px (`106 x 30px` at 820px).
  - `div.field-group` ("Sub-projects"): `span.field-label` + `div.subproject-rows` (`gap: 8px`, `margin-bottom: 8px`).
    - `div.subproject-row`: grid `112px 1fr 28px`, `gap: 8px`, `align-items: start`.
      - ID input: `112 x 30px`.
      - Name input: `248 x 30px` at 1000px (`68 x 30px` at 820px).
      - `button.icon-btn-round` (`-`): `28 x 30px`, `border-radius: 999px`, bg `#ffffff / #2a2a2a`, border `1px solid var(--field-border)`, color `#6e6e73 / #9a9aa0`, transition `background-color 120ms ease, color 120ms ease`. Hover (enabled): bg `var(--bg-sidebar)`, color `var(--text)`. Disabled (at 1 row): `opacity: 0.4`, `cursor: default`. Icon: `lucide-react` `Minus` (`size={14}`).
    - `button.btn-text` ("Add sub-project"): `127.63 x 28px`, `padding: 0 6px`, `gap: 6px`, bg `transparent`, radius `8px`, `13px` weight `500`, color `#5e8e6e / #6fa383`, transition `background-color 120ms ease, color 120ms ease`. Hover: bg `var(--accent-tint)`, color `var(--text-on-tint)`. Icon: `lucide-react` `Plus` (`size={14}`).
- `div.new-project-footer`: `460 x 65px` at 1000px (`280 x 65px` at 820px), `padding: 12px 28px 20px`, `border-top: 1px solid var(--border)`, bg `#ffffff / #1e1e1e`.
  - `button.btn.btn-primary` ("Create project"): `404 x 32px` at 1000px (`224 x 32px` at 820px).
- `aside.preview-column`: `300 x 680px` (`300 x 560px` at min size), bg `#f4f4f2 / #262626`, `border-left: 1px solid var(--border)`.
  - `div.preview-header` ("Live preview"): `299 x 42.94px`, `padding: 16px 16px 10px`, `11px` weight `600`, color `#6e6e73 / #9a9aa0`, `border-bottom: 1px solid var(--border)`.
  - `div.preview-tree-scroll`: `flex: 1; overflow-y: auto; padding: 10px 8px`.
    - `button.tree-node-row`: `283 x 22.8px`, `padding: 3px 6px` (+ `depth * 14px` left inline padding), `gap: 4px`, radius `5px`, bg `transparent`, `--font-mono` `12px` line-height `16.8px`. Non-placeholder color: `#1d1d1f / #f2f2f2`. Placeholder (`.is-placeholder`, e.g. `ID_ABV`, `SubID_Sub_Name`): `#6e6e73 / #9a9aa0`. Hover (non-leaf): bg `var(--border)`, transition `background-color 120ms ease`. Icons: `ChevronDown` / `ChevronRight` (`size={12}`) + `Folder` (`size={13}`, `opacity: 0.7`).
  - `div.preview-footer`: `299 x 36.94px`, `padding: 10px 16px`, `11px` weight `400`, color `#6e6e73 / #9a9aa0`, `border-top: 1px solid var(--border)`. Shows `51 folders` (1 empty row).

### Screen 6: New project screen, filled in with 2 sub-projects and live preview populated
File: `src/components/NewProject.tsx`

- Identical layout tokens to Screen 5, with 2 `.subproject-row` entries (`gap: 8px`), enabled `button.icon-btn-round` (`opacity: 1`, `Minus` icon), live preview top node `2044_RFR` (`isPlaceholder: false`, primary text color `#1d1d1f / #f2f2f2`), two sub-project branches (`101_Tower_A`, `102_MEPF_Block`), and `.preview-footer` showing `102 folders`.
- At `820x560` (`06_new_project_filled_820x560_light.png`): the second sub-project Name input (`68px` wide) visually truncates `"MEPF block"` to `"MEPF bl"`.

### Screen 7: New project screen with validation errors showing
File: `src/components/NewProject.tsx` + `src/lib/validation.ts`

- Triggered on field blur or `Create project` click.
- Invalid `.text-input.has-error`: `border: 1px solid #c0392b / #e5675b`, height remains `30px`, radius `8px`.
- `span.field-error` / `div.field-error`: `11px` weight `400`, line-height `14.85px`, color `#c0392b / #e5675b`, placed below input via parent `div` / `.field-group` (`gap: 6px`).
- Inside `.subproject-row`, `112px` ID column wraps multi-word error (`"That ID is already used in this project."`) onto 2 lines (`29.69px` height), increasing row height dynamically.

### Screen 8: Error banner
Files: `src/components/FirstLaunch.tsx`, `src/components/NewProject.tsx`, `src/components/ProjectCreated.tsx`, `src/components/ProjectDetail.tsx`, `src/App.tsx`

- `div.error-banner`: `404 x 74.98px` (on `NewProject` at `1000px`), `padding: 10px 12px`, `margin: 0 0 16px`, bg `rgba(192, 57, 43, 0.10) / rgba(229, 103, 91, 0.15)`, border `1px solid #c0392b / #e5675b`, radius `8px`, `12px` weight `400`, line-height `16.8px`, color `#c0392b / #e5675b`.
- `div.error-banner-path` (shown when `err.path` exists): `378 x 15.39px`, `margin: 4px 0 0`, `--font-mono`, `11px` weight `400`, line-height `15.4px`, `word-break: break-all`.
- On `ProjectCreated`, `.error-banner` receives inline `style={{ width: "100%", textAlign: "left" }}`.

### Screen 9: Success screen
File: `src/components/ProjectCreated.tsx` (`ProjectCreated`)

- `div.success-screen`: `760 x 680px` inside `.main-area`, `padding: 24px`, centered flex container.
- `div.success-card`: `360px` (`max-width: 100%`), vertical centered flex column.
- `div.success-circle`: `48 x 48px`, `margin: 0 0 16px`, `border-radius: 999px`, bg `#dcebdf / rgba(111,163,131,0.20)`, color `#2e5a3d / #a9d1b7`. Icon: `lucide-react` `Check` (`size={22}`).
- `h1.screen-title` ("Project created"): `136.33 x 25px`, `margin: 0 0 6px`, `20px` weight `600`.
- `p.success-subtitle` ("102 folders created and checked"): `186.11 x 18.84px`, `margin: 0 0 20px`, `13px` weight `400`, color `#6e6e73 / #9a9aa0`.
- `div.success-actions`: horizontal flex, `gap: 8px`.
  - `button.btn.btn-primary` ("Open in Finder"): `117.34 x 32px` (`width: auto`), `padding: 0 14px`, bg `#5e8e6e / #6fa383`, color `#ffffff`.
  - `button.btn.btn-secondary` ("Done"): `61.59 x 32px`, `padding: 0 14px`, bg `#ffffff / #2a2a2a`, border `1px solid var(--field-border)`, color `#1d1d1f / #f2f2f2`.

### Screen 10: Project detail page
File: `src/components/ProjectDetail.tsx` (`ProjectDetail`)

- `div.detail-scroll`: `760 x 680px` (`580 x 560px` at `820x560`), `padding: 24px 28px`, `overflow-y: auto`, flex column.
- `div.detail-header`: `704 x 32px`, `margin: 0 0 20px`, `gap: 16px`, `justify-content: space-between; align-items: center`.
  - `h1.screen-title`: `20px` weight `600`, `margin: 0`.
  - `button.btn.btn-secondary` ("Open in Finder"): `117.34 x 32px`, `padding: 0 14px`.
- `div.info-grid`: `704 x 168.34px`, `padding: 16px`, `margin: 0 0 24px`, 2-col grid `repeat(2, minmax(0, 1fr))`, `gap: 12px 24px`, bg `#ffffff / #1e1e1e`, border `1px solid var(--border)`, radius `8px`.
  - 6 `.info-item` blocks (`gap: 2px`): `span.info-label` (`11px`, weight `500`, secondary text) + `span.info-value` (`13px`, weight `500`). `Folder name` adds `.is-mono` (`12px` mono). `Folders` adds `.is-danger` (`#c0392b / #e5675b`) when missing.
- `h2.section-heading` ("Sub-projects"): `704 x 18.84px`, `margin: 0 0 10px`, `13px` weight `600`.
- `div.inline-success-banner` (visible after adding a sub-project): `padding: 8px 12px`, `margin-bottom: 12px`, bg `var(--accent-tint)`, color `var(--text-on-tint)`, radius `8px`, `12px` weight `500`.
- `div.detail-subprojects-table`: `border: 1px solid var(--border)`, radius `8px`, `margin-bottom: 12px`, `overflow: hidden`.
  - `div.detail-subproject-row`: `702 x 39.84px`, grid `88px 1fr 1.1fr auto`, `gap: 12px`, `padding: 10px 14px`, `border-bottom: 1px solid var(--border)` (removed on `:last-child`). Cells: ID (`13px` weight `500`), Name (`13px` weight `400`), Folder name (`12px` mono secondary), Count (`12px` secondary or `.is-danger` weight `500`).
- `button.btn-text` ("Add sub-project"): `127.63 x 28px`, `padding: 0 6px`, `lucide-react` `Plus` (`size={14}`).
- `div.detail-danger-footer`: `margin-top: auto`, `padding-top: 24px`, `border-top: 1px solid var(--border)`.
  - `button.btn-text-danger` ("Remove from list"): `92.34 x 24px`, `padding: 4px 0`, bg `transparent`, `12px` weight `500`, color `#6e6e73 / #9a9aa0`, transition `color 120ms ease`. Hover: color `#c0392b / #e5675b`.

### Screen 11: Project detail with Add sub-project row open
File: `src/components/ProjectDetail.tsx` (`ProjectDetail`)

- Replaces `Add sub-project` button with `form.add-subproject-inline`: `704 x 56px`, `padding: 12px`, `margin: 0 0 12px`, bg `#f4f4f2 / #262626`, border `1px solid var(--border)`, radius `8px`.
- `div.add-subproject-fields`: grid `112px 1fr auto auto`, `gap: 8px`, `align-items: start`.
  - ID input: `112 x 30px`, `autoFocus` green focus border.
  - Name input: `428 x 30px` at 1000px (`248 x 30px` at 820px).
  - `button.btn.btn-primary` ("Add"): `54.41 x 30px` (`height: var(--field-height)` override!).
  - `button.btn.btn-secondary` ("Cancel"): `69 x 30px` (`height: var(--field-height)` override!).

### Screen 12: Remove confirmation dialog
File: `src/components/ProjectDetail.tsx` (`ProjectDetail`)

- `div.dialog-backdrop`: `position: fixed; inset: 0; z-index: 50; padding: 24px; background-color: rgba(0, 0, 0, 0.25)`, flex centered.
- `div.dialog-card`: `360 x 129.69px`, `padding: 20px`, bg `#ffffff / #1e1e1e`, border `1px solid rgba(0,0,0,0.08) / rgba(255,255,255,0.10)`, radius `8px`, `box-shadow: 0 8px 24px rgba(0, 0, 0, 0.14)`.
- `p.dialog-message` ("Remove Marina Heights from Shilp Setup? Your folders stay where they are."): `318 x 37.69px`, `margin: 0 0 18px`, `13px` weight `400`, line-height `18.85px`.
- `div.dialog-actions`: flex `justify-content: flex-end`, `gap: 8px`.
  - `button.btn.btn-secondary` ("Cancel"): `32px` tall.
  - `button.btn.btn-danger` ("Remove"): `77.34 x 32px`, `padding: 0 14px`, bg `#c0392b / #e5675b`, color `#ffffff`, radius `8px`, border `1px solid transparent`. Hover: `opacity: 0.92` (no transition declared on `.btn-danger:hover`, `.btn` only transitions `background-color` & `color`).

---

## E. Layout Measurements

- **Sidebar width:** `240px` fixed (`flex-shrink: 0`), `1px` right border, `12px 10px` padding (`219px` inner row width).
- **Window title bar area:** Native Win32 title bar outside webview on Windows; `22px` `.sidebar-drag-space` + `12px` top sidebar padding = `34px` top clearance before `Projects` label (`57.94px` before first project row). Main area top padding starts at `24px` (`detail-scroll` / `new-project-scroll`) and `16px` (`preview-header`).
- **Main area width:** `760px` at `1000x680`; `580px` at `820x560`.
- **Main area padding:** `24px 28px` on `ProjectDetail` (`detail-scroll`), `24px 28px 16px` on `NewProject` form scroll + `12px 28px 20px` on footer. `EmptyState` and `ProjectCreated` use `24px` outer padding.
- **New Project form column width:** `460px` (`404px` inner content) at `1000px`; shrinks to `280px` (`224px` inner content) at `820px`.
- **Preview panel width:** Fixed `300px` (`299px` inner after `1px` left border).
- **Form section spacing:** `16px` bottom margin between `.field-group` blocks (`6px` label-to-input gap, `12px` gap between Project ID & Abbreviation, `8px` vertical gap between sub-project rows and `Add sub-project`).
- **Scroll behavior:** `.sidebar-list`, `.new-project-scroll`, `.preview-tree-scroll`, and `.detail-scroll` scroll independently (`flex: 1; min-height: 0; overflow-y: auto`). Main window itself never scrolls (`html, body, #root` at `100%` height, `.main-area` has `overflow: hidden`).

---

## F. Differences, Bugs, and Visual Issues Found

1. **CRITICAL CLICK BUG — First click on `Add sub-project` can miss on `NewProject` (`NewProject.tsx`):**
   - `#project-name-input` is `autoFocus` and starts empty. Clicking `+ Add sub-project` fires `mousedown` -> `onBlur` on Project name (`markTouched("name")`) -> React immediately renders `<span className="field-error">Enter a project name.</span>`, pushing `+ Add sub-project` downward by `~21px` before `mouseup` arrives. Reproduced in Playwright: Playwright's real mouse click left 1 row instead of 2 because the button moved downward under the cursor mid-click.
2. **Minimum window `820x560` cramps New Project sub-project name input (`App.css` / `NewProject.tsx`):**
   - At `820px`, `sidebar (240px)` + `previewColumn (300px)` leave `280px` (`224px` inside padding) for the form — making `.preview-column` wider than the form column itself, and squeezing the sub-project Name field to `68px` (`112px + 8px + 68px + 8px + 28px`). In `06_new_project_filled_820x560_light.png`, `"MEPF block"` clips visually to `"MEPF bl"`.
3. **Preview column and Form column dividers/headers are misaligned (`App.css` / `NewProject.tsx`):**
   - Top: `.new-project-scroll` uses `24px` top padding (`New project` title), `.preview-header` uses `16px 16px 10px` (`42.94px` height), `.sidebar-label` sits at `y = 34px`. All three column tops sit at different vertical baselines.
   - Bottom: `.new-project-footer` (`65px` tall) has a `border-top` at `y = 615px`, while `.preview-footer` (`36.94px` tall) has a `border-top` at `y = 643px` — creating a visible `28px` stepped mismatch across the dividing line.
4. **Live preview hides second sub-project below scroll fold (`NewProject.tsx` + §7.4):**
   - Section 7.4 states: *"The top folder and each sub-project folder are always visible. Template folders are expanded to two levels by default"*. Because template level 1 + level 2 already contain 32 visible rows inside the first sub-project, `102_MEPF_Block` is pushed completely off-screen below `y = 643px` in `06_new_project_filled_light.png` / `_dark.png`.
5. **Button height inconsistency on `ProjectDetail` inline `Add` / `Cancel` (`App.css`):**
   - Section 6 specifies `buttons 32px high`, `fields 30px high`. `.add-subproject-fields .btn-primary` and `.btn-secondary` override height to `30px` instead of `32px`.
6. **`.sidebar-drag-space` (`22px`) renders unconditionally on Windows (`Sidebar.tsx` / `App.css`):**
   - Section 7.2 specifies top space for macOS window traffic lights. On Windows (where overlay title bar is off), `Sidebar.tsx` still inserts the `22px` blank spacer above `Projects`, and on macOS `34px` top distance (`12px + 22px`) may still sit slightly close to traffic light controls (`~28–38px`).
7. **Missing `:active` and `:disabled` styles + `.btn-danger` hover transition gap (`App.css` / §6):**
   - `.btn-primary`, `.btn-secondary`, `.btn-text`, `.btn-danger` lack `:active` states; `.btn` and `.text-input` lack `:disabled` styles (only `.icon-btn-round:disabled` exists).
   - `.btn-danger:hover` uses `opacity: 0.92` without `opacity` in `.btn`'s `transition` list (and dims `#ffffff` label contrast slightly; Section 6 specifies transitions only on `color` and `background`).
   - `.text-input` transitions `border-color 120ms`, whereas Section 6 says *"only on color and background"*.
8. **`Choose folder` button stretches full card width on First Launch Step 2 (`FirstLaunch.tsx` / `App.css`):**
   - Inside `.field-group` (`display: flex; flex-direction: column`), `.btn-secondary` stretches to `330px` instead of content width (contrast with `EmptyState` and `ProjectDetail`, where secondary/primary buttons size to text). Step 2 also repeats `Welcome to Shilp Setup` heading without a `Back` button to fix a typo in `Your name`.
9. **Icon font fallback on icon-only `<button>` elements:**
   - `.sidebar-chevron-btn` and `.icon-btn-round` lack `font-family: var(--font-sans)` (`Arial 13.3333px` UA default appears in `getComputedStyle`).
10. **Dark mode focus / error-hover & contrast notes:**
    - `Remove` button (`#e5675b` bg with `#ffffff` text) has ~3.1:1 contrast for `13px` medium text.
    - On `07_new_project_validation_errors`, the `112px` sub-project ID input wraps `"That ID is already used in this project."` across two lines cleanly, though adjacent `1fr` error sits close (`8px` gap).
11. **Placeholder bundle icons remain in `src-tauri/icons/`:**
    - Default Tauri placeholder icons are still bundled until custom Shilp Setup artwork replaces them.

---

## G. Screenshot Inventory

Captured in `D:\Sangath Intenship\Project 4\shilp-setup\screenshots\` (`30` PNG files):

- `01_first_launch_name_light.png`, `01_first_launch_name_dark.png` (1000x680)
- `02_first_launch_folder_light.png`, `02_first_launch_folder_dark.png` (1000x680)
- `03_empty_state_light.png`, `03_empty_state_dark.png` (1000x680)
- `04_sidebar_expanded_light.png`, `04_sidebar_expanded_dark.png` (1000x680)
- `05_new_project_empty_light.png`, `05_new_project_empty_dark.png` (1000x680)
- `05_new_project_empty_820x560_light.png`, `05_new_project_empty_820x560_dark.png` (820x560)
- `06_new_project_filled_light.png`, `06_new_project_filled_dark.png` (1000x680)
- `06_new_project_filled_820x560_light.png`, `06_new_project_filled_820x560_dark.png` (820x560)
- `07_new_project_validation_errors_light.png`, `07_new_project_validation_errors_dark.png` (1000x680)
- `08_error_banner_light.png`, `08_error_banner_dark.png` (1000x680)
- `09_success_screen_light.png`, `09_success_screen_dark.png` (1000x680)
- `10_project_detail_light.png`, `10_project_detail_dark.png` (1000x680)
- `10_project_detail_820x560_light.png`, `10_project_detail_820x560_dark.png` (820x560)
- `11_project_detail_add_subproject_light.png`, `11_project_detail_add_subproject_dark.png` (1000x680)
- `12_remove_dialog_light.png`, `12_remove_dialog_dark.png` (1000x680)
