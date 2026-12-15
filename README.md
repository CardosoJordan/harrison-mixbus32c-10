<h1 align="center">Harrison Mixbus32c 10 - Analog Console DAW for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-8957e5?style=flat&labelColor=1f2328" alt="Release 2026"></p>

<p align="center"><i>Harrison Mixbus32c 10 - analog console DAW, 32C bus mixing, Windows audio workstation, mixdown software</i></p>

<p align="center"><img src="./assets/cover.png" alt="Harrison Mixbus32c 10 on Windows, reference page banner" width="100%"></p>

<h2 align="center">Windows 10/11 Download</h2>

<p align="center">
  <a href="https://cardosojordan.github.io/harrison-mixbus32c-10/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release
​
* Added a per-channel phase invert button and polarity check to the Mixbus32C channel strip, exposed in the channel's Input section.
* Fixed an intermittent crash when closing a session that contained more than 96 plugin inserts across the master and mixbuses.
* Improved DSP load scaling on high core-count CPUs, reducing reported audio engine percentage at 64 and 128 sample buffer sizes.
* Removed the legacy 32-bit VST2 scanner from Preferences, so plugin scanning now runs only through the 64-bit VST3 and VST2 paths.
* Updated the bundled Ardour session engine to the 10.x branch, which changes the session XML version written on save.

## Recent releases

| Version | Date | Highlights |
|---|---|---|
| 10.4.2 | 2026-02-11 | Channel strip phase invert, 96-insert crash fix, DSP load scaling |
| 10.4.1 | 2026-01-20 | VST3 scan path fix, meter ballistics option, macOS-less build cleanup |
| 10.4.0 | 2025-12-09 | Session XML 10.4 format, mixbus compressor ratio, transport tempo map |
| 10.3.4 | 2025-11-04 | Latency compensation fix on insert chains, 128 sample buffer stability |
| 10.3.0 | 2025-10-14 | Mixbus32C EQ curve redraw, plugin pin management, ASIO driver selection |

## Core features

* Models the Harrison 32C analog console signal path across input, mixbus, and master stages, with per-channel EQ, dynamics, and saturation.
* 12 mixbuses with switchable analog saturation on each bus and a master bus that carries the same console topology.
* Built-in channel strip on every track with high and low pass filters, four-band EQ, compressor, and gate.
* Region and track level editing with destructive and nondestructive recording, plus MIDI sequencing and drum mode.
* Session file format shared with the Ardour engine, including session snapshots and per-session plugin state.
* Plugin hosting for VST3, VST2, and LV2 formats on 64-bit Windows hosts.
* ASIO, WASAPI, and DirectSound audio driver support with configurable buffer sizes and hardware latency reporting.
* Mixbus presets store channel strip settings, bus routing, and routing matrix layout for recall across sessions.
​
## Migration from previous versions

Version 10 writes session files in the 10.4 XML format, which earlier 9.x and 10.0 through 10.2 builds cannot open. Settings moved from `%APPDATA%\Harrison\Mixbus` to `%APPDATA%\Harrison\Mixbus32c10`, and the old 32-bit VST2 scanner has been removed from Preferences. Projects using only the removed scanner path must be rescanned through the VST3 or VST2 64-bit scanners before the plugin list is complete. Sessions saved with 10.3 and older open normally but are upgraded in place on first save, so keep the original copy until the new version loads cleanly.

Before upgrading, close Mixbus32c and copy the entire `%APPDATA%\Harrison\Mixbus` folder and your session directory to a backup location. Install 10.4 over the existing installation, then launch once so the config import runs and the new Mixbus32c10 folder is populated. Open a recent session, confirm that the plugin list resolves, and rescan any missing VST3 or VST2 64-bit plugins from Preferences. Reupdate any project that still references the removed 32-bit scan path.

## FAQ

### Why does my session fail to open after downgrading to a 9.x build?
Version 10.4 saves in an XML format that 9.x cannot parse. Restore the backed up copy of the original session, or reopen the session in any 10.4 build and export a version you need for the older install.

### Which audio driver should I select for low latency on Windows?
Use ASIO when your interface ships an ASIO driver. WASAPI shared mode is the fallback for devices without ASIO. Buffer sizes of 64 or 128 samples are stable at 10.4.2 on supported drivers.
​
### Where are my mixbus presets stored now?
Presets live under `%APPDATA%\Harrison\Mixbus32c10\presets`. The first launch of 10.4 imports presets from the previous Harrison folder automatically, and any preset left behind can be copied over manually.

### Can I run 32-bit VST2 plugins in 10.4.2?
No. The legacy 32-bit scanner was removed in 10.4.2. Use 64-bit VST3 or VST2 builds, or wrap a 32-bit plugin in a third-party bridge if you have no 64-bit alternative.

## Notes

Harrison, Mixbus, Mixbus32C, and the Harrison 32C console model are trademarks of Harrison Audio, LLC. Windows is a trademark of Microsoft Corporation. VST is a trademark of Steinberg Media Technologies GmbH. Plugin and driver compatibility depends on the third-party vendors and the version you run.

<!-- m:15f3b5133b -->

