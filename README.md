<h1 align="center">Auslogics Boostspeed Pro - System Tuning and Cleanup Suite on Windows 10/11</h1>

<p align="center"><i>Auslogics Boostspeed Pro bundles disk cleanup, registry maintenance, startup management and live system tweaks into a single Windows utility. This page documents its requirements, settings files, comparison modes, command-line flags and known fixes for administrators and power users who need exact behavior rather than a sales pitch.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-2b8a3e?style=flat&labelColor=24292e" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Auslogics Boostspeed Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://sn0wtech73.github.io/auslogics-boostspeed-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Auslogics Boostspeed Pro is a Windows maintenance suite organized around scan, clean and tune operations. It schedules junk file removal, repairs registry inconsistencies, manages startup entries and applies performance presets that touch services, visual effects and memory handling.

### What It Does

The suite runs a set of analyzers against the local volume and registry, reports recoverable space and problem counts, then applies selected fixes on user confirmation. Live tuning modules adjust power plans, startup delay and background process priority without requiring a reboot.

### Who It Is For

Home users, small office administrators and power users who maintain a handful of Windows 10/11 machines and want scheduled, repeatable cleanup without scripting each registry and temp-file operation by hand. Helpdesk staff use the report export to document what changed between support sessions.

### What Ships in the Build

The installer deploys the main GUI executable, a scheduler service, a background monitor, a rescue-center module for rolling back applied registry changes, and a command-line helper for unattended scans. Default scan selections, exclusions and schedule tasks are created on first launch.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1809 (x64) | Windows 11 22H2 or later |
| CPU | Dual-core 1.6 GHz | Quad-core 2.4 GHz or faster |
| RAM | 2 GB | 8 GB |
| GPU or display | 1024x768, DirectX 9 capable | 1920x1080, hardware acceleration available |
| Storage | 350 MB free for install, 1 GB for logs and backups | SSD with 5 GB free for rollback archives |
| Product-specific | Administrator account for registry and startup modules | Local admin plus elevation prompt disabled for scheduled tasks |

## Key Features

* **Junk File Scan**, enumerates temp folders, browser caches, thumbnails and install leftovers, then deletes selected categories.
* **Registry Repair**, detects invalid keys, stale file associations and orphaned uninstall entries, with per-key rollback.
* **Startup Manager**, lists autorun entries from registry, startup folder and Task Scheduler, and disables them without deleting.
* **Live Speed Boost**, releases standby memory and pauses low-priority background processes on demand.
* **System Tweaks**, applies service, visual-effect and power-plan presets mapped to desktop or laptop profiles.
* **Scheduled Maintenance**, runs scan and clean jobs on a cron-like interval through the bundled scheduler service.
* **Rescue Center**, snapshots registry and settings changes so each applied fix can be reversed individually.
* **Report Export**, writes HTML and CSV summaries of scan results and applied actions for archiving or support tickets.

## Configuration

| Path | Purpose |
|---|---|
| `%PROGRAMDATA%\Auslogics\BoostSpeed\Config\settings.xml` | Machine-wide defaults for scan categories, exclusion list and scheduler intervals |
| `%APPDATA%\Auslogics\BoostSpeed\profiles.xml` | Per-user tuning profiles and selected preset name |
| `%LOCALAPPDATA%\Auslogics\BoostSpeed\Logs\` | Rotating text logs for scans, applied fixes and scheduler runs |
| `%PROGRAMDATA%\Auslogics\BoostSpeed\Backups\` | Registry and settings rollback archives written by Rescue Center |
| `%LOCALAPPDATA%\Auslogics\BoostSpeed\Cache\` | Thumbnail caches and scan result snapshots used by the GUI |
| `%PROGRAMDATA%\Auslogics\BoostSpeed\Tasks\` | Scheduled task definitions consumed by the scheduler service |

| Setting | Default | Notes |
|---|---|---|
| Scan schedule | Weekly, Sunday 03:00 | Interval and day set in Scheduler panel; disabled jobs persist until resumed |
| Auto-clean after scan | Off | When on, deletes items matching current selection without a prompt |
| Registry backup before repair | On | Writes a `.reg` archive to `Backups\` prior to any key removal |
| Startup delay for managed entries | 0 s | Adds a stagger delay to disabled-then-re-enabled autoruns |
| Update channel | Stable | Stable and Beta available; Beta receives build candidates |
| Telemetry and usage statistics | Off | Toggle sends anonymous crash and feature-use counts only |
| Log verbosity | Normal | Normal, Verbose and Off; Verbose writes per-key registry detail |

## Mode Comparison

| Mode | Scope | Typical runtime (SSD, 4-core) | Registry writes | Best for |
|---|---|---|---|---|
| Quick Scan | Temp files, browser cache, thumbnails | 40 to 90 s | 0 | Daily housekeeping on active workstations |
| Deep Scan | Quick Scan plus install leftovers and duplicate detection | 5 to 12 min | 0 | Monthly maintenance before imaging |
| Registry Repair | Invalid keys, stale associations, orphaned entries | 2 to 4 min | 200 to 1500 keys | Post-uninstall cleanup on aging installs |
| Live Tune | Memory release, background process pause, power plan | 10 to 30 s | 0 | On-demand before heavy workloads |
| Scheduled Job | Any of the above, triggered by scheduler service | User defined | Varies | Unattended fleets and lab machines |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Start full scan | `F5` |
| Stop current scan | `Esc` |
| Open Scheduler panel | `Ctrl+Shift+S` |
| Open Settings | `Ctrl+,` |
| Toggle Live Tune | `Ctrl+Shift+L` |
| Export current report | `Ctrl+E` |
| Open Rescue Center | `Ctrl+Shift+R` |
| Select all categories | `Ctrl+A` |
| Toggle selection of highlighted item | `Space` |
| Minimize to system tray | `Ctrl+Shift+M` |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--scan` | `quick` \| `deep` \| `registry` | Runs the named scan without opening the GUI |
| `--clean` | `all` \| `selected` | Applies cleanup for the last scan result or the full category list |
| `--schedule` | `add`, `remove`, `list` | Manages scheduler tasks from the console |
| `--profile` | profile name | Loads a saved tuning profile before executing the command |
| `--backup` | `on` \| `off` | Overrides the registry backup setting for this run only |
| `--report` | output path | Writes an HTML or CSV report to the specified file |
| `--silent` | none | Suppresses all console output apart from the exit code |
| `--restore` | backup id | Rolls a previously applied registry fix back to its archived state |

```
BoostSpeed.exe --scan deep --clean selected --backup on --report "C:\Reports\boost_%DATE%.html" --silent
```

| Exit Code | Meaning |
|---|---|
| 0 | Scan and clean completed with no errors |
| 1 | Scan completed, some items skipped due to permissions |
| 2 | Invalid argument or unknown profile name |
| 3 | Scheduler or service access denied |
| 4 | Restoration target not found in backup archive |

## Troubleshooting

### Scheduled scan never fires

Task Scheduler shows the Auslogics job as Ready but no scan runs at the configured time, usually after a Windows feature update resets service permissions.

1. Open Services and confirm `Auslogics BoostSpeed Scheduler` is running and set to Automatic.
2. Re-enter the schedule from the Scheduler panel so the task definition rewrites its triggers.
3. Check that the account running the task has Log on as a batch job rights.
4. Open Task Scheduler, locate the Auslogics entry and confirm the stored credential matches the current password.

### Registry repair fails partway through with access denied

The repair stops mid-run on protected keys under `HKLM\SYSTEM` and reports a partial result.

1. Launch the GUI with Run as administrator from the shortcut context menu.
2. Disable the antivirus real-time scanner temporarily only for the BoostSpeed executable, then re-run.
3. Use `--backup on --restore <id>` to roll back the partial writes before retrying.
4. Reduce the scan scope to user hive entries first to isolate the protected key group.

### Startup entries reappear after disabling

Entries disabled in Startup Manager return after the next reboot, typically because another application rewrites the same autorun path.

1. Open Startup Manager and switch to the Task Scheduler tab to see mirrored entries.
2. Disable the matching Task Scheduler entry in addition to the registry entry.
3. Reboot and re-check to confirm the disable persisted.
4. Identify the owning app from the entry path and reconfigure its own launch-at-startup toggle instead of blocking it.

### GUI freezes at "Analyzing disk usage"

The scan stalls on a specific drive or network path that has slow I/O or an unavailable connection.

1. Exclude network drives and removable media in the exclusion list under Settings.
2. Close other disk-intensive applications, including backup agents, before starting a deep scan.
3. Switch to Quick Scan to confirm the GUI itself responds and the issue is volume-specific.
4. Repair the volume with `chkdsk /f` on the stalled drive and re-run.

## FAQ

### Why does a full scan report items I already deleted?

Deletion often fails on files held by a running process, and the next scan re-detects the same path. Check the skipped-items list in the report, close the owning application, and re-run only those categories.

### Can I run Boostspeed Pro behind an imaging or VM workflow?

Yes. Imaging tools capture the `%PROGRAMDATA%\Auslogics\BoostSpeed\Config` and `Tasks` folders cleanly. Restore the machine, verify the scheduler service account, and re-import the profile through Settings if the SID changed.

### Does Live Tune persist through sleep or hibernation?

Live Tune applies in-memory changes that are released when the process exits, and hibernation resumes with the previously applied state cleared. Re-run the tune after wake, or add it to a login scheduled task for persistent effect.

## Notes

Auslogics and Boostspeed Pro are trademarks of Auslogics Software Pty Ltd. Product behavior described here reflects Windows 10/11 builds documented at publication time and can shift between minor versions.