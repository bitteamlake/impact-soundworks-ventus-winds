<h1 align="center">Impact Soundworks Ventus Winds - Expressive Woodwind Sample Library for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-1668b0?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Impact Soundworks Ventus Winds - woodwind sample library, cinematic solo winds, breath-driven articulations, phrase-based performances, Kontakt instruments</i></p>

<p align="center"><img src="./assets/cover.png" alt="Impact Soundworks Ventus Winds on Windows, reference page banner" width="100%"></p>

<h2 align="center">Windows 10/11 Download</h2>

<p align="center">
  <a href="https://bitteamlake.github.io/impact-soundworks-ventus-winds/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added legato re-bowing for the alto flute and bassoon slots, including a new portamento depth slider in the Articulations panel.
* Fixed phrasal release tails truncating when the sustain pedal was held across phrase switches in the standalone player.
* Improved disk streaming for the multi-mic ensemble patches, cutting initial load times by roughly 30 percent on NVMe drives.
* Renamed the "Expressions" tab to "Dynamics" and moved the breath controller response curve into it.
* Updated the bundled Kontakt library format to version 8.2 and migrated all NKI files to the new snapshot container.
​
## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-09-18 | Legato re-bowing, faster multi-mic streaming, Dynamics tab rename |
| 2026.1 | 2026-06-27 | Bassoon phrase expansion, breath curve presets, NKI snapshot fix |
| 2025.4 | 2025-11-05 | Clarinet harmonic patch, round-robin fix, installer signing update |
| 2025.3 | 2025-08-14 | Oboe vibrato depth control, mic merge tool, streaming buffer default |
| 2025.2 | 2025-04-02 | New ensemble mics, portamento smoothing, phrase browser search |

## Core features

* Samples solo woodwind articulations across flute, oboe, clarinet, bassoon, and alto flute.
* Records phrase-based performances with natural breath transitions and key-switched starts.
* Provides velocity and breath controller mapping for standalone and DAW-hosted play.
* Includes multi-mic positions with per-microphone mix controls and level memory.
* Supports round-robin triggering and legato intervals for sustained phrases.
* Ships a phrase browser with search, favorites, and tag filtering by mood and tempo.
* Stores articulation snapshots per preset for restoring custom performances later.

## Migration from previous versions

Version 2026.2 changes the library container format from the legacy NKI layout to the snapshot container introduced in Kontakt 8.2, so projects saved with 2025.x instruments will prompt for a re-save the first time they open. Custom breath curves and articulation snapshots now live under the Dynamics tab rather than the old Expressions tab, and any per-slot expression maps that pointed to the old tab index are reset to defaults.

To upgrade, close the player and back up your Ventus Winds user folder at `%APPDATA%\Impact Soundworks\Ventus Winds` to a separate location on Windows. Run the 2026.2 installer, let it rebuild the library database, then reopen each project and re-save it. Use the "Import Legacy Snapshots" command in the Library menu to bring forward your saved articulation states from the backup, then re-check your breath curves in the Dynamics tab.

## FAQ

### Which woodwind instruments are covered by the current phrase library?

The library covers flute, alto flute, oboe, clarinet, and bassoon as solo instruments, with an ensemble patch drawn from the same multisamples. Each instrument has its own articulation set and phrase recordings.

### Can I use a breath controller or wind controller with the phrases?
​
Yes. Breath controller input drives dynamics and attack intensity across the phrase patches, and the response curve is adjustable in the Dynamics tab. MIDI CC numbers can be remapped per instrument in the MIDI settings panel.

### How do the multi-mic channels affect memory use on Windows?

Each active microphone position adds memory pressure, so enabling all five positions at once will raise RAM usage noticeably on 16 GB systems. The mic merge tool in the Tools menu bakes a chosen mix down into a single slot, which lowers both load and memory.
​
### Are the phrase recordings tied to a fixed tempo?

Phrases can follow host tempo when the Sync to Host switch is on, otherwise they play back at their recorded speed. Tempo-synced phrases stretch within a limited range, so large tempo jumps can change the character of the transition.
​
## Notes

Impact Soundworks and Ventus Winds are trademarks of Impact Soundworks LLC. Native Instruments and Kontakt are trademarks of Native Instruments GmbH. Windows is a trademark of Microsoft Corporation. This page is provided by the publisher; product spec

<!-- m:41f39ab256 -->
