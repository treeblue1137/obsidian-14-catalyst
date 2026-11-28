<h1 align="center">Obsidian 14 Catalyst - Linked Knowledge Base Builder on Windows 10/11</h1>

<p align="center"><i>Obsidian 14 Catalyst builds and links local notes into a searchable knowledge base with backlinks, tags, and graph views. This page documents install requirements, vault configuration files, CLI flags, shortcuts, and fixes for researchers, writers, and admins running it on Windows.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-166534?style=flat" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Obsidian 14 Catalyst on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://treeblue1137.github.io/obsidian-14-catalyst/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Obsidian 14 Catalyst is a local-first note application that compiles a folder of Markdown files into a linked, queryable workspace. It runs on Windows 10/11 and stores everything on disk, with an index layer that powers search, backlinks, and graph traversal.

### What It Does

The app watches a vault directory, parses Markdown links and tags, and maintains a graph index that resolves backlinks and unlinked mentions. Search runs against that index and falls back to raw file scanning when the watcher is disabled.

### Who It Is For

It targets researchers, long-form writers, and documentation teams who accumulate hundreds to thousands of notes and need bidirectional linking without a cloud dependency. Admins use the CLI and config files to script vault creation, indexing, and export.

### What Ships in the Build

The installer includes the desktop client, a headless `obsidian-catalyst.exe` helper for indexing and export, and default themes. No network services are installed, and the vault itself stays where you put it.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz |
| RAM | 4 GB | 16 GB |
| Display | 1280x720, 100% scaling | 1920x1080 or higher, per-monitor DPI |
| Storage | 500 MB app + vault size | SSD, 2 GB free for cache |
| Vault scale | 5,000 notes | 50,000 notes with graph indexing |

## Key Features

* **Bidirectional Linking** , resolves `[[wikilinks]]` and Markdown links into backlink panels and unlinked mention lists per note.
* **Graph Index** , builds a local graph database that powers the graph view, tag clusters, and orphan detection.
* **Vault Watcher** , detects file changes on disk and re-indexes only modified notes within the sync interval.
* **Full-Text Search** , queries note bodies, headings, tags, and frontmatter with field-scoped operators.
* **Tag Registry** , normalizes nested tags and reports tag conflicts across the vault.
* **Template Expansion** , inserts templated frontmatter and link blocks at note creation time.
* **Headless Export** , converts vaults or note subsets to HTML and PDF through the CLI helper.
* **Workspace Layouts** , saves pane arrangements per workspace and restores them on launch.

## Configuration

### Configuration files and folders

| Path | Purpose |
| --- | --- |
| `%APPDATA%\Obsidian14Catalyst\app.json` | Global app settings: theme, locale, workspace persistence |
| `%APPDATA%\Obsidian14Catalyst\hotkeys.json` | User keybind overrides and custom command bindings |
| `%LOCALAPPDATA%\Obsidian14Catalyst\Cache\index-v3.db` | Compiled graph and search index, rebuildable |
| `%LOCALAPPDATA%\Obsidian14Catalyst\Logs\catalyst.log` | Runtime log, rotates at 10 MB |
| `%PROGRAMDATA%\Obsidian14Catalyst\defaults.json` | Machine-wide defaults applied before user settings |
| `<Vault>\.obsidian\workspace.json` | Per-vault pane layout, open files, and graph viewport |

### Key settings

| Setting | Default | Notes |
| --- | --- | --- |
| `graph.indexRefreshSeconds` | `30` | Lower to `5` for active editing; raise for large vaults |
| `search.fullTextBackend` | `sqlite-fts` | Options: `sqlite-fts`, `memory`, `off` |
| `update.channel` | `stable` | Set `beta` to opt into pre-release builds |
| `log.level` | `warn` | `debug` or `trace` for support diagnostics |
| `telemetry.enabled` | `false` | Sends anonymous usage counters only; no note content |
| `watcher.enabled` | `true` | Disable if an external sync client causes index churn |
| `editor.vimMode` | `false` | Enables modal keybindings in the editor |

## Engine Comparison

| Index backend | Peak RAM (50k notes) | Index build time | Query latency (p95) | Best for |
| --- | --- | --- | --- | --- |
| `sqlite-fts` | ~420 MB | ~3m 10s | 18 ms | Default; balanced vaults with disk headroom |
| `memory` | ~1.9 GB | ~55s | 4 ms | Workstations with 16 GB+ RAM, fastest search |
| `off` | ~90 MB | n/a | 90+ ms | Very small vaults or troubleshooting index faults |
| `hybrid` | ~650 MB | ~1m 40s | 9 ms | Large vaults needing speed and low disk write load |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| Open quick switcher | `Ctrl+O` |
| Command palette | `Ctrl+Shift+P` |
| Global search | `Ctrl+Shift+F` |
| Toggle backlink pane | `Ctrl+Shift+B` |
| Open graph view | `Ctrl+G` |
| Insert wikilink | `Ctrl+K` |
| Toggle reading mode | `Ctrl+E` |
| New note in current folder | `Ctrl+N` |
| Rebuild vault index | `Ctrl+Alt+R` |
| Open settings | `Ctrl+,` |

## Command-Line Options

| Flag | Argument | Purpose |
| --- | --- | --- |
| `--vault` | `path` | Target vault directory for the operation |
| `--reindex` | `none` | Force a full rebuild of the graph and search index |
| `--export` | `html\|pdf` | Export notes to the given format |
| `--query` | `string` | Run a search expression and print matching note paths |
| `--backend` | `sqlite-fts\|memory\|off\|hybrid` | Override the index backend for this run |
| `--log-level` | `warn\|info\|debug\|trace` | Set console verbosity for the invocation |
| `--no-watcher` | `none` | Skip file watching, useful for batch operations |

```
obsidian-catalyst.exe --vault "D:\Notes\Research" --reindex --backend hybrid --log-level info
```

| Exit Code | Meaning |
| --- | --- |
| `0` | Operation completed successfully |
| `2` | Vault path missing or unreadable |
| `4` | Index rebuild failed, partial index left in place |
| `7` | Export target not writable |

## Troubleshooting

### Graph view shows orphan nodes after a sync

An external sync client rewrote files while the watcher held stale handles, producing phantom backlinks.
1. Close Obsidian 14 Catalyst to release file handles.
2. Run `obsidian-catalyst.exe --vault "<path>" --reindex --no-watcher`.
3. Set `graph.indexRefreshSeconds` to `5` and restart.
4. Confirm `%LOCALAPPDATA%\Obsidian14Catalyst\Cache\index-v3.db` mtime updated.

### Search returns no results but notes exist

The active backend is set to `off` or the index file is corrupt.
1. Check `search.fullTextBackend` in `app.json`.
2. Force a rebuild with `--reindex --backend sqlite-fts`.
3. Verify the vault path in `workspace.json` matches disk.
4. If the index file exceeds 4 GB, switch to `hybrid`.

### Editor freezes on large notes

Full-text indexing runs on the UI thread when the memory backend is active.
1. Switch `search.fullTextBackend` to `sqlite-fts`.
2. Set `watcher.enabled` to `false` during bulk edits.
3. Cap note size by splitting files over 5 MB.
4. Restart and rebuild the index.

### Export produces empty PDF files

The PDF renderer needs per-monitor DPI scaling above 100%.
1. Set display scaling to 100% or launch with `/highdpi` compatibility override.
2. Re-run `--export pdf` with `--log-level debug`.
3. Check `catalyst.log` for renderer errors.
4. Update to the latest stable channel build.

## FAQ

### Does Obsidian 14 Catalyst store note content in the index database?

No note body text is written outside the vault. The index at `index-v3.db` stores term and link metadata only; deleting it forces a rebuild without data loss.

### Can I run multiple vaults at once from the CLI?

Yes. The helper accepts one `--vault` per invocation, so run parallel processes with distinct vault paths. Avoid overlapping `--reindex` runs on the same vault.

### What happens to my settings when the update channel changes?

Changing `update.channel` from `stable` to `beta` preserves `app.json` and `hotkeys.json`. Beta builds may bump the index schema version, which triggers an automatic rebuild on first launch.

## Notes

Obsidian 14 Catalyst is an independent Windows build. Obsidian is a trademark of its respective owner; this project is not affiliated with or endorsed by that vendor. Refer to the bundled defaults for version-specific behavior.