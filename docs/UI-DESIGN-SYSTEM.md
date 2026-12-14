# Visual and interaction system

![Approved blue S-arrow and pixel wordmark](assets/logo.png)

The approved mark is the blue S formed by opposing arrows with the lowercase pixel wordmark. Use the symbol alone for compact surfaces. The raster sheet is a reference. Validate production exports at 26, 32, 48, 64 and 128 logical pixels on light and dark surfaces. Keep pixel lettering confined to branding.

## Approved home language

Use the [home reference](UI-SCREENS.md) for visual hierarchy. A white top bar holds brand, labeled navigation, active underline and a Settings button. The left workspace occupies 60% of the content width. The right 40% uses a pale blue background, a location illustration and plain-language guidance. Blue-tinted inline controls carry the sentence. Place readiness and actions together at the bottom.

## Production UI library · baseline 1.0

The four themes and core visual direction are frozen. The following engineering selections define the implementation baseline. The standalone HTML prototype uses system fallbacks and simulated data. It is a reference for layout and behavior. Validate the production typefaces against the frozen screens before release.

| Layer | Selection | Responsibility |
|---|---|---|
| Views | React and TypeScript inside Tauri | Render state and issue typed user actions. Keep transfer policy in the engine. |
| Accessible primitives | [React Aria Components](https://react-aria.adobe.com/) | Buttons, selects, list boxes, menus, dialogs, radio groups, tabs and keyboard interaction. Prefer native HTML for simple elements. |
| Styling | CSS Modules and shared CSS custom properties | Component-local styles with centralized semantic tokens for all themes. |
| Regular typography | [Inter](https://github.com/rsms/inter) | Sentence controls, headings, help, labels and navigation. |
| Terminal and technical typography | [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono) | Terminal themes, exact paths, checksums and diagnostic codes. |
| Symbols | [Lucide React](https://lucide.dev/guide/react) | Named imports through one typed icon registry. |
| Transfer animation | Native SVG paths, CSS and structured progress events | Shared junctions, particles and grids, isolated from transfer execution. |

### Typography

Bundle fonts with the application. Load locally at startup. Fall back to system UI and system monospace, then platform glyph fallback for uncovered scripts. Display filenames exactly as supplied, including multilingual paths. Disable programming ligatures in filenames, commands, hashes and codes. Use tabular numerals for changing statistics.

| Role | Size / line height at default zoom | Weight |
|---|---|---|
| Home sentence | 32–44 / 1.25, terminal 26–36 / 1.3 | 600 |
| Page heading | 32 / 40 | 700 |
| Section heading | 24 / 32 | 600 |
| Primary statistic | 32 / 40 | 700 |
| Body and explanations | 17 / 26 | 400 |
| Controls and navigation | 16 / 24 | 600 |
| Paths, metadata and table cells | 14 / 21 minimum | 400 or 500 |

Use scalable units. Long paths may wrap or use middle truncation with a full selectable value on focus. Preserve the filename and extension. Keep the pixel wordmark as artwork.

### Geometry and states

Use 4, 8, 12, 16, 24, 32 and 48 logical pixels for spacing. Standard controls have 44 px minimum targets, 10 px corners and a 1 px border. Use 16 px panel corners in regular themes and 3 px corners in terminal themes. At narrow widths stack the explanation after the controls and before final authorization. Keep every control reachable at 200% zoom.

Provide default, hover, focus-visible, pressed, selected, disabled, busy and error states where applicable. Use a 3 px focus ring with 3 px offset and a contrasting outer edge when required. Focus returns to the opener after a dialog closes. Pair state colors with text and icons. Test normal text at 4.5:1 and significant controls at 3:1 against adjacent colors. Announce phase changes without narrating every file.

### Icon registry

Use 16 px inline, 20 px on controls and 24 px in prominent navigation. Default stroke is 2 units on a 24-unit viewBox. Keep the hit area independent of glyph size. Give every icon-only action a visible tooltip and an accessible name. Decorative icons are hidden from assistive technology.

| Area | Meaning → Lucide export |
|---|---|
| Navigation | Home → House, Activity → Activity, Connections → Plug, History → History, Settings → Settings |
| Jobs | Copy → Copy, Move → FolderInput, Back up → Archive, Sync → ArrowLeftRight, Mirror → PanelsLeftRight, Compare → GitCompare, Verify → ShieldCheck |
| Locations | Computer → Laptop, server → Server, disk → HardDrive, cloud → Cloud, folder → Folder, file → File |
| Actions | Add → Plus, pause → Pause, resume → Play, stop → Square, retry → RotateCw, report → FileSpreadsheet |
| Status | Success → CircleCheck, warning → TriangleAlert, error → CircleX, disconnected → WifiOff, help → CircleHelp |

Keep the custom S-arrow as the app icon. Use provider names with a generic cloud icon until individual brand assets are approved.

### Shared components and ownership

Keep primitive wrappers, domain components and screens separate. Screens compose components. Only the application boundary communicates with Tauri.

| Component group | Shared behavior |
|---|---|
| Sentence controls | Operation menu, source and destination selectors, schedule, keyboard selection and scoped explanations |
| Location picker | Dual panes, breadcrumbs, connection state, mapping preview and collision alerts |
| Readiness summary | Per-route checks, combined capacity, speed estimate and review gate |
| Transfer map | Size, file and folder totals, 10 × 10 grids, shared curved branches and destination controls |
| Recovery | Error code, saved state, safe next action, diagnostic disclosure and retry |
| Reports | Run history, filters, CSV explanation, export action and completion summary |

Use 120–180 ms for control transitions. Animate only running branches. Pause motion on hidden windows and respect reduced motion. Preserve numeric amounts and direction when movement is disabled. The grid represents selected data. Only confirmed removals reduce the source during Move.

## Appearance · approved four-theme set

Settings → Appearance presents four mutually exclusive choices with sample text and progress swatches. Regular Light is the initial default. Apply a selection in place, retain keyboard focus and remember the preference locally where available. Resetting sample jobs does not reset appearance.

| Theme | Visual direction |
|---|---|
| Regular Light | Approved white canvas, pale blue guidance panel and cobalt controls |
| Regular Dark | Charcoal navy surfaces, pale text and periwinkle controls |
| Terminal White | White canvas, monospace type, ink text, blue accents and squared edges |
| Terminal Dark | Near-black canvas, monospace type, mint accents and blue source grids |

Keep the pixel wordmark, screen layout, labels and shortcuts consistent. Terminal is a visual style. All interactions remain available with a pointer or keyboard. Honor reduced motion independently.

### Semantic palette

| Token | Regular Light | Regular Dark | Terminal White | Terminal Dark |
|---|---|---|---|---|
| Surface | #FFFFFF | #111526 | #FFFFFF | #0B1115 |
| Text | #101327 | #F1F4FF | #14212D | #E2EEE9 |
| Secondary text | #535D75 | #BBC3DA | #455568 | #A4B9BF |
| Inline action | #163CF2 | #ABC0FF | #1549B6 | #78E8BD |
| Guidance panel | #E8EFFF | #202E50 | #EDF4FB | #11252A |
| Primary button | #173CF1 | #173CF1 | #1646AF | #78E8BD |
| Button label | #FFFFFF | #FFFFFF | #FFFFFF | #08261C |
| Success text | #08753C | #64DDA0 | #00684B | #88EDAA |

### Distribution and review

Pin dependency versions at implementation. Include notices for [React Aria](https://github.com/adobe/react-spectrum) (Apache-2.0), Inter and JetBrains Mono (SIL OFL 1.1), and [Lucide](https://lucide.dev/license) (ISC and applicable MIT notices). Check the actual packages and bundled assets at release. Maintain a component gallery using synthetic data, including long paths, empty lists, errors, slow connections and high file counts. Check each theme on supported webviews, using keyboard, screen reader, zoom and reduced motion.
