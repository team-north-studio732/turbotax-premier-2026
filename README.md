<h1 align="center">Turbotax Premier 2026 - Tax Preparation and E-Filing Suite for Windows 10/11</h1>

<p align="center"><i>A desktop tax workflow for filers managing W-2 income, 1099 forms, deductions, and investment activity across federal and state returns. This page documents requirements, configuration paths, shortcuts, CLI flags, and fixes for common Windows issues.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-0891b2?style=flat&labelColor=1f2328" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Turbotax Premier 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://team-north-studio732.github.io/turbotax-premier-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#return-type-comparison">Return Type Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Turbotax Premier 2026 installs as a local Windows application that imports tax documents, guides the user through deductions and investment schedules, and transmits federal and state returns electronically. The sections below cover the practical details an admin or power user needs before deploying or troubleshooting it.

### What It Does

The application imports W-2 and 1099 data through PDF parsing, CSV mapping, or manual entry, then populates Schedule B, Schedule D, and Form 8949. It calculates qualified dividends, capital gains, and deduction totals before the user reviews and transmits the return.

### Who It Is For

Premier targets filers with investments, rental income, or itemized deductions that exceed what the Deluxe tier handles. It also suits small-office administrators preparing multiple personal returns on a shared Windows machine.

### What Ships in the Build

The installer delivers the main return editor, the PDF importer, the e-file transmission client, the built-in audit risk reviewer, and the `ttprep` helper binary used for headless validation and export. A separate state module downloads on first use unless bundled with the license.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64) |
| CPU | 2-core 1.8 GHz | 4-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB |
| Display | 1280x800, 100% scaling | 1920x1080, 125% scaling |
| Storage | 1.5 GB free | 5 GB free (return archives) |
| Network | Required for e-file and state download | Wired or stable Wi-Fi for transmission |

## Key Features

* **Document Import** , parses W-2 and 1099 PDFs into the return and flags fields that need manual confirmation.
* **Investment Walkthrough** , computes basis, wash-sale adjustments, and capital gain splits across Form 8949.
* **Deduction Engine** , compares itemized and standard deductions and selects the higher result automatically.
* **E-File Pipeline** , validates federal and state returns against schema rules before transmission.
* **Audit Risk Review** , scores return line items and highlights entries that commonly trigger review letters.
* **Multi-Return Workspace** , keeps separate return files open in tabs and supports password-protected archives.
* **State Module Manager** , downloads, updates, and removes state packages without reinstalling the core app.
* **Headless Prep** , exposes `ttprep` for validation, PDF export, and batch import on unattended machines.

## Configuration

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\TurbotaxPremier2026\Returns` | Active and archived return files (`.tt26`) |
| `%APPDATA%\TurbotaxPremier2026\settings.json` | User preferences, keybinds, update channel |
| `%APPDATA%\TurbotaxPremier2026\logs` | Rotating application and transmission logs |
| `%PROGRAMDATA%\TurbotaxPremier2026\States` | Installed state modules shared across users |
| `%PROGRAMDATA%\TurbotaxPremier2026\eFile` | Queued transmission payloads and receipts |
| `%LOCALAPPDATA%\TurbotaxPremier2026\Import\Cache` | Parsed PDF cache, safe to clear |

| Setting | Default | Notes |
|---------|---------|-------|
| `update.channel` | `stable` | Values: `stable`, `early`. Restart required after change |
| `telemetry.enabled` | `true` | Anonymous usage stats; opt out at first run or in settings |
| `log.level` | `info` | Values: `error`, `warn`, `info`, `debug`, `trace` |
| `import.pdfAutoParse` | `true` | Disable for manual entry only workflows |
| `efile.autoRetry` | `true` | Retries failed transmission up to 3 times |
| `ui.darkMode` | `false` | Follows OS theme when `system` set |
| `autostart.enabled` | `false` | Launches on login from Startup folder |

## Return Type Comparison

| Option | Documents Handled | Max Schedule Count | Memory Use | Best For |
|--------|-------------------|--------------------|------------|----------|
| Premier 2026 | W-2, 1099-INT/DIV/B, K-1 | 24 | ~380 MB | Investment and dividend filers |
| Deluxe 2026 | W-2, 1099-INT | 12 | ~310 MB | Simple wage and interest returns |
| Home & Business 2026 | W-2, 1099-NEC, K-1, Schedule C | 32 | ~440 MB | Self-employed filers |
| Premier 2026 + State | All Premier plus state forms | 24 | ~420 MB | Multi-state filers |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Open return file | `Ctrl+O` |
| Save current return | `Ctrl+S` |
| Import documents | `Ctrl+I` |
| Next form page | `Page Down` |
| Previous form page | `Page Up` |
| Search form or field | `Ctrl+F` |
| Run return validation | `F9` |
| Submit e-file | `Ctrl+Shift+E` |
| Open audit risk review | `Ctrl+Shift+A` |
| Toggle dark mode | `Ctrl+Shift+D` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--open` | `<path>` | Opens the specified `.tt26` return file |
| `--validate` | `<path>` | Runs schema validation and writes a report |
| `--export-pdf` | `<path>` | Exports the return or forms to PDF |
| `--import` | `<file>` | Headless import of a W-2 or 1099 document |
| `--state-module` | `<code>` | Installs a state module by two-letter code |
| `--log-level` | `<level>` | Overrides configured log level for the session |
| `--headless` | none | Suppresses UI, requires a paired action flag |
| `--batch` | `<folder>` | Processes all return files in a folder |

```bash
ttprep.exe --headless --validate "%USERPROFILE%\Documents\2025_return.tt26" --export-pdf "%USERPROFILE%\Documents\2025_return.pdf" --log-level debug
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Success |
| 1 | Validation warning, return not transmittable |
| 2 | File or path error |
| 3 | E-file transmission rejected |
| 4 | License or state module missing |

## Troubleshooting

### PDF import stops on a 1099-DIV page

The importer halts when a brokerage PDF has text the parser cannot map to a known field.
1. Open the return and select the affected 1099-DIV entry.
2. Click `Re-import` and choose the page range option rather than the full document.
3. If parsing still fails, switch to `Manual entry` for that form and copy values from the PDF.
4. Set `import.pdfAutoParse` to `false` for the current session to avoid repeated halts.

### E-file transmission times out behind a proxy

Uploads fail with a timeout when the corporate proxy blocks the transmission endpoint.
1. Check `%APPDATA%\TurbotaxPremier2026\logs` for the endpoint host in the failed request.
2. Configure a system proxy under Windows Settings, then restart the app.
3. Confirm port 443 outbound access to the e-file endpoint in the firewall rules.
4. Retry with `Ctrl+Shift+E` and verify the receipt lands in `%PROGRAMDATA%\TurbotaxPremier2026\eFile`.

### State module fails to install on a non-admin account

The installer writes to `%PROGRAMDATA%`, which standard users cannot modify.
1. Sign in with an account that has local administrator rights.
2. Run `ttprep.exe --state-module CA` to install the package at the machine level.
3. Return to the standard user account and confirm the state form appears in the return.
4. If the module still shows missing, verify NTFS read rights on `%PROGRAMDATA%\TurbotaxPremier2026\States`.

### App slow or unresponsive with multiple returns open

Memory pressure builds when several large returns with imported PDFs are open at once.
1. Close returns you are not actively editing.
2. Clear `%LOCALAPPDATA%\TurbotaxPremier2026\Import\Cache` while the app is closed.
3. Set `log.level` to `warn` to reduce log write volume.
4. Restart and open no more than three returns if the machine has 8 GB of RAM.

## FAQ

### Can I move a return file to another computer and keep working on it?

Yes. Copy the `.tt26` file from `%LOCALAPPDATA%\TurbotaxPremier2026\Returns` to the same folder on the target machine. State modules must be installed on the target for state forms to open, and the license must be activated for e-file.

### Does Premier 2026 handle K-1 income from a partnership?

Yes. The K-1 import flow supports partnership and S-corporation K-1s, with fields for ordinary income, rental income, and separately stated items. Schedule E populates automatically after import confirmation.

### How does the audit risk review decide what to flag?

The reviewer scores line items against historical review patterns and highlights deductions that sit outside typical ranges for the filer's income bracket. It is a guide, not a guarantee, and every flag can be reviewed and dismissed before transmission.

## Notes

TurboTax is a trademark of Intuit Inc. Turbotax Premier 2026 is distributed by Intuit, and this page documents the Windows build for reference. Feature availability, tax year coverage, and state module offerings are controlled by the vendor.