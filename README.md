<h1 align="center">Vienna Symphonic Library Synchron Strings Pro - Virtual String Ensemble Library on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-6f42c1?style=flat&labelColor=24292e" alt="Version v1.0"></p>

<p align="center"><i>Vienna Symphonic Library Synchron Strings Pro - string ensemble library, Synchron Stage Vienna, orchestral strings, VST3 plugin</i></p>

<p align="center"><img src="./assets/cover.png" alt="Vienna Symphonic Library Synchron Strings Pro on Windows, reference page banner" width="100%"></p>

<h2 align="center">✅ Setup on Windows 10/11</h2>

<p align="center">
  <a href="https://suryabarnes4245.github.io/vienna-symphonic-library-synchron-strings-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added per-section mic balance presets for the 16 first violins, 14 second violins, and 12 violas in the Mix tab.
* Fixed a note-off dropout in the legato patch when switching articulations during fast passages.
* Improved sample streaming so full ensemble patches load about 20 percent faster from SSD.
* Removed the legacy 32-bit standalone wrapper in favor of the combined 64-bit VST3 and AAX builds.
* Updated the Synchron Player dependency to the current build with revised room impulse responses for the Vienna hall.

## Recent releases
​
| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-11 | Per-section mic presets, legato dropout fix, faster loading |
| 2025.6 | 2025-11-04 | Revised ambience IRs, velocity curve editor, MIDI CC mapping fixes |
| 2025.3 | 2025-07-22 | New con sordino articulations, improved release tails, installer cleanup |
| 2025.1 | 2025-03-18 | VST3 migration, Synchron Player 2 support, preset format update |
| 2024.9 | 2024-10-30 | Tremolo rework, divisi balance controls, crash fix on patch switch |

## Core features

* Ships 16 first violins, 14 second violins, and 12 violas recorded in Synchron Stage Vienna.
* Delivers section-based ensembles with individual desk and chair microphone positions.
* Includes legato, spiccato, tremolo, pizzicato, and con sordino articulations across all sections.
* Runs as a VST3 or AAX instrument through the Synchron Player on Windows 10 and 11.
* Provides a mixer with per-mic levels, panning, and room ambience for each string section.
* Supports velocity, expression, and dynamics mapped to MIDI CC for real-time performance shaping.
* Stores articulations and mic mixes as reusable presets shared across projects.

## Migration from previous versions

Version 2026.2 keeps the preset format introduced in 2025.1, so existing Synchron Player presets and mic mixes load without conversion. The removed 32-bit standalone wrapper means hosts that still point at the old standalone executable must be redirected to the VST3 plug-in. Any custom CC mappings saved under the old wrapper's settings folder will not carry over automatically.

Before upgrading, back up your preset folder (typically under Documents\VSL Synchron Strings Pro\Presets) and export any custom controller maps from the Synchron Player settings. Run the 2026.2 installer, point your DAW at the new VST3 location, then re-import the exported controller maps through the Player's mapping dialog. Old presets can be copied back into the same folder and will appear in the preset browser.

## FAQ

### Do the 2026.2 mic presets change existing project balances?

The new per-section presets are opt-in. Projects saved with an older version keep their stored mic levels until you load one of the new presets manually.

### Can I keep using the 2025.1 standalone wrapper alongside 2026.2?

No, the standalone wrapper was removed in 2026.2. Use the VST3 or AAX plug-in in your host instead. The sample content and presets remain compatible.

### How much disk space does the con sordino articulation set add?

The con sordino patches from 2025.3 add roughly 6 GB for the full sections. You can install or omit them per section in the installer component tree.

### Does Synchron Strings Pro share presets with other Synchron libraries?

Presets are stored in a product-specific folder, so they do not automatically appear in other Synchron libraries. Copying the preset files into another library's folder lets the Player load them if the articulation names match.
​
## Notes

Vienna Symphonic Library, Synchron, Synchron Stage Vienna, and Synchron Strings Pro are trademarks of Vienna Symphonic Library GmbH. Windows is a trademark of Microsoft Corporation. This page describes the Windows release of the library; sample content and licensing are provided by the vendor.

<!-- m:22b975f233 -->

