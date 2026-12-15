<h1 align="center">Magix Vegas DVD Architect - DVD and Blu-ray Authoring on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-3178c6?style=flat&labelColor=24292e" alt="Version 2026"></p>

<p align="center"><i>Magix Vegas DVD Architect - DVD authoring, Blu-ray menus, disc burning, video encoding</i></p>

<p align="center"><img src="./assets/cover.png" alt="Magix Vegas DVD Architect on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Install on Windows 10/11</h2>

<p align="center">
  <a href="https://petersonantonio476.github.io/magix-vegas-dvd-architect/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added H.265/HEVC encoding for Blu-ray projects, with automatic bitrate suggestion based on timeline duration and target disc capacity.
* Fixed a crash in the menu editor when a text block referenced a font that had been uninstalled after the project was saved.
* Improved subtitle import for SRT and SUB files, including correct handling of overlapping entries and forced-style markers.
* Added per-button audio feedback for menu navigation sounds, previewed live in the menu editor before burning.
* Removed the legacy MPEG-1 encoding profile from the burn dialog; existing projects using it fall back to MPEG-2 on open.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 24.0.3 | 2026-02-11 | HEVC Blu-ray encoding, subtitle import fixes |
| 24.0.2 | 2026-01-14 | Menu undo/redo, font cache rebuild |
| 24.0.1 | 2025-12-03 | Burn progress dialog, AVCHD timeline fix |
| 24.0.0 | 2025-11-05 | New menu editor, project format bump |
| 23.2.1 | 2025-09-16 | SRT encoding fix, audio sync drift |
​
## Core features

* Builds multi-page DVD and Blu-ray menus with buttons, text blocks, and background layers.
* Imports AVI, MOV, MP4, WMV, and AVCHD footage onto timelines with per-clip trimming.
* Encodes projects to MPEG-2, H.264, and HEVC with adjustable bitrate and quality presets.
* Writes authored projects to optical discs or ISO images through the burn dialog.
* Supports chapter markers, subtitles, and multiple audio tracks with selectable streams.
* Previews menus and timeline playback in a window before encoding begins.
* Saves projects in a native format that links media files by path and checks them on open.
* Offers undo and redo in the menu editor for button placement and text edits.

## Migration from previous versions

Projects saved in the 23.x format open in 24.0 with media paths and chapter markers intact, but the file version is upgraded on first save and cannot be reopened in 23.x afterward. The legacy MPEG-1 profile is no longer offered, so projects that used it are re-encoded as MPEG-2, and custom menu templates copied into the old templates folder must be re-added from the new template browser.

Before upgrading, back up your project files and export any custom menu templates to a separate folder outside the application directory. After installing 24.0, run the template import under Settings, Menu Templates and point it at that backup folder, then open each project once and confirm that linked media resolves before burning.

## FAQ

### Why does my 23.x project show a re-encode warning on open?

The MPEG-1 profile was removed in 24.0, so projects that referenced it are reassigned to MPEG-2 and will encode again on the next burn. Preview and adjust bitrate settings before burning to a disc.

### Where did my custom menu templates go after upgrading?

They remain in the old templates folder but are not loaded automatically. Use the Menu Templates import option under Settings to re-register them, or copy them into the new templates directory manually.

### Can I burn a Blu-ray project without a physical drive?

Yes, the burn dialog offers ISO output as a target. The resulting image can be written to disc later or mounted for preview in a media player that supports Blu-ray structure.
​
### Why does a menu button use the wrong font after reopening a project?
​
If the font was removed from Windows after the project was saved, the menu editor substitutes a default font and flags the text block. Reinstall the font or pick a replacement, then rebuild the font cache from the Tools menu.

## Notes

Magix Vegas DVD Architect is a product of Magix Software GmbH. Windows is a trademark of Microsoft Corporation. Blu-ray Disc is a trademark of the Blu-ray Disc Association. Other product and format names are the property of their respective owners.

<!-- m:85eebf617d -->

