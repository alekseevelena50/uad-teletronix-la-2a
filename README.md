<h1 align="center">Uad Teletronix La 2a - Optical Compressor Plugin for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-e11d48?style=flat&labelColor=1f2328" alt="Version 2026.1"></p>

<p align="center"><i>Uad Teletronix La 2a - optical compressor, leveling amplifier, vocal compression, bass compression, Windows plugin</i></p>

<p align="center"><img src="./assets/cover.png" alt="Uad Teletronix La 2a on Windows, reference page banner" width="100%"></p>

<h2 align="center">💾 Grab the Installer</h2>

<p align="center">
  <a href="https://alekseevelena50.github.io/uad-teletronix-la-2a/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Uad Teletronix La 2a

Uad Teletronix La 2a is a Windows plugin from Universal Audio that recreates the Teletronix LA-2A leveling amplifier. It models the hardware's optical compression with two modes (Compress and Limit) behind a simplified interface aimed at vocals and bass.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Intel or AMD dual-core | Quad-core or higher |
| RAM | 8 GB | 16 GB |
| GPU or network | No GPU required, internet for activation | Internet for license and updates |
| Storage | 500 MB free | 1 GB free |
| Host | VST3, AAX, or VST2 compatible DAW | 64-bit DAW with plugin scanning enabled |

## Recipes

### Recipe 1: Insert the plugin on a vocal track

Get the LA-2A onto a lead vocal channel in your DAW.

1. Open your DAW's mixer and select the vocal track.
2. Open the insert or FX slot list and choose the Uad Teletronix La 2a entry under Universal Audio.
3. Confirm the plugin window appears and the meter reads input level.
4. Save the project so the insert is stored with the session.

**Gotcha:** If the plugin is missing from the insert list, rescan your plugin folders before assuming the install failed.

### Recipe 2: Set gain reduction with the Peak Reduction knob

Dial in compression strength on a track that exceeds the target reduction.

1. Play the loudest section of the vocal or bass part on loop.
2. Turn Peak Reduction clockwise until the gain reduction meter shows 3 to 5 dB on peaks.
3. Adjust the input gain so the meter stays in that range during the loud passage.
4. Stop playback and listen back to check the level is even.

**Gotcha:** Peak Reduction is not a threshold control, so lowering it lessens compression rather than raising the trigger point.

### Recipe 3: Switch to Limit mode for transient control

Use the Limit setting when you need stricter peak handling rather than gentle leveling.

1. Click the Compress/Limit switch in the plugin window.
2. Set the switch to Limit.
3. Raise Peak Reduction while watching the gain reduction meter on drum hits or plosive peaks.
4. Compare against Compress mode by toggling the switch during playback.

**Gotcha:** Limit mode reacts faster than Compress, so overdoing Peak Reduction here can flatten dynamics you wanted to keep.

### Recipe 4: Use the two-stage release for a bass line

Match the release behavior to a sustained bass part.

1. Insert the plugin on the bass track and set the switch to Compress.
2. Play the bass line and watch the gain reduction meter recover between notes.
3. Let the program-dependent release settle, then adjust Peak Reduction until recovery feels natural.
4. Print or bounce the part and check the level consistency.

**Gotcha:** The optical release is program-dependent, so short staccato notes and long sustains recover at different rates by design.
​
### Recipe 5: Save a vocal chain as a preset

Store your LA-2A settings so the next vocal session starts from the same point.
​
1. Set Peak Reduction and the mode switch to your preferred vocal settings.
2. Open the plugin's preset menu.
3. Choose Save As and name the preset, for example Lead Vocal Gentle.
4. Load the preset on a second vocal track to confirm it recalls the same state.

**Gotcha:** Presets store plugin parameters only, not your DAW's track gain, so recheck level after loading.

### Recipe 6: A/B the plugin against a bypassed signal

Hear what the compression is actually doing to the source.

1. Set your compression settings on the track.
2. Use the DAW's plugin bypass button to toggle the insert on and off during playback.
3. Match loudness roughly by ear so the comparison is fair.
4. Note whether the plugin adds leveling you want and adjust Peak Reduction accordingly.

**Gotcha:** Bypass switching with level mismatch makes the compressed version sound quieter, which biases the comparison.

## FAQ

### Why does the gain reduction meter barely move on my vocal?

Quiet sources may never push the optical element into reduction. Turn Peak Reduction up and raise the track level into the plugin until the meter responds.

### Can I run two instances of the LA-2A on the same track?
​
Yes, the plugin can be stacked, but each instance adds more optical compression. Use one on a vocal and a second sparingly, or commit settings from the first before adding the next.

### Does the Compress/Limit switch change the sound on bass?

It does. Compress gives gentler leveling for sustained notes, while Limit catches peaks harder. Try both on the bass part before committing.

### Where does the plugin store its presets?

Presets live in the Universal Audio preset location for your user account and are accessible from the plugin's preset menu. Back up that folder before reinstalling.

## Notes

Teletronix, LA-2A, and Universal Audio are trademarks of their respective owners. Uad Teletronix La 2a is a Universal Audio product, and this page only documents workflows for the Windows plugin.

<!-- m:4bb5751e91 -->

