<h1 align="center">
  <img src="docs/images/ed-compass-banner.png" alt="ED-Compass — Elite Dangerous audio steganography detector" width="820">
</h1>

**Elite Dangerous hides signals in its audio. This listens for them while you fly.**

[![Licence][badge-licence]](./LICENSE)
[![Rust][badge-rust]](https://www.rust-lang.org/)
[![Status](https://img.shields.io/badge/STATUS-BETA%20RELEASE-F07B05?style=for-the-badge)](../../releases)
[![Elite Dangerous][badge-ed]](https://www.elitedangerous.com/)
[![Patreon](docs/images/patreon.svg)](https://patreon.com/k_dutch)


> [!IMPORTANT]
> ## BETA RELEASE
>
> The application is stable, and your settings and recordings carry forward from
> one version to the next. What it *detects* is still provisional: detector
> thresholds are being refined as more recordings come in. Try it, and please do
> report what you find.

There is something in the black that transmits. The
[Landscape Signal](https://canonn.science/codex/cartographics/the-landscape-signal/)
is a picture drawn in sound — mountains, a horizon, a repeating pattern — audible
from anywhere in the galaxy, discovered by commanders who happened to look at a
spectrogram. Nobody knows how many others there are.

ED-Compass watches for them so you don't have to. Three lamps in your cockpit,
lit when something is out there.

<img src="docs/images/ed-compass.png" alt="The ED-Compass analysis window: a live spectrogram of Elite's audio, with the direction compass, periodicity meter and detection log below it" width="820">

<sub>The full view — everything heard in the last few minutes.</sub>

<img src="docs/images/ed-compass-overlay.png" alt="The ED-Compass in-game overlay view: the same live spectrogram and lamp indicators" width="820">

<sub>The overlay — the same spectrogram and lamps, over the cockpit. This is what you fly with.</sub>
<!-- More screenshots -->

---

## Install

**[⬇ Download the latest release](../../releases)** — run
`ED-Compass-Setup-x.x.x.exe` and you're done. No administrator rights, nothing else to
install.

Windows will say *"unknown publisher"*. Click **More info → Run anyway**. That
warning appears for every small free tool that hasn't paid for a signing
certificate.

Then start Elite. The overlay appears by itself whenever the game is in front of
you, and gets out of the way when it isn't.

Two settings in Elite are worth changing:

> **Graphics → Display Mode: Borderless.** Not exclusive fullscreen — no overlay
> of any kind can draw over it.
>
> **Audio → Music: 0.** ED-Compass listens to everything your speakers play, and
> the soundtrack is loud, broadband and full of exactly the sustained tones and
> drifting notes a real signal looks like. Turning it off is the single biggest
> thing you can do for detection quality. Ship and effects audio can stay on.

By default it hears your whole sound output, not just the game — so anything
else playing lands in the recording alongside the signal. Worth silencing before
a serious listen: **Discord or any voice chat**, **music players and Spotify**,
**video in a browser tab**, and **Windows notification sounds**. A voice on
Discord looks much like a transmission to a detector, and a paused video that
resumes itself will sit in the middle of your capture.

**On Windows 11 there's a cleaner answer:** choose **Elite Dangerous** under
**Programs** in the device list, and ED-Compass hears the game and nothing else.

## What you'll see

Three lamps, reading upward as a ladder. Each rung is stronger evidence than the
one below it, and they light together — so what matters is **how far up it
goes**, not which one is lit.

| | |
|---|---|
| **SIGNAL** | The strongest claim, and the rarest: something it can *name* — the Landscape Signal by its period, or a keyed transmission such as Thargoid Sensor Morse. The line beneath says which. |
| **CYPHER** | Something carries deliberate structure the tool cannot name: tones keyed on and off, or a repeating shape in the spectrogram. |
| **ANOMALY** | Something departed from the background, or a line was traced across the spectrogram. The quietest rung, and the most often lit — ordinary ship noise sets it off regularly, which is why it is coloured to be ignorable. |

Beside them, a live spectrogram of what the game is playing, marked up as it
goes:

* **Outlines** around anything it found — yellow where something crossed a
  threshold, cyan around a stroke it followed across the picture.
* **A strip along the bottom** showing when things happened, on the same
  left-to-right timeline as the spectrogram above it. A lamp tells you about now;
  the strip tells you about the last couple of minutes, so a detection that fired
  while you were watching the instruments is still there when you look up.

When something fires, the audio is saved automatically, tagged with the star
system and coordinates you were at.

**ANOMALY on its own means very little.** Ordinary ship noise departs from the
background constantly, which is why that rung is the quietest colour on the
panel. It is worth glancing at when the ladder climbs above it.

**The drawn-structure detector is not yet dependable.** It cannot reliably tell a
real signal apart from ship noise, so do not read anything into it either way.

The period reading under SIGNAL is the one to act on. It is the measurement that
has been checked against a real recording of a known signal.

## Is this allowed?

Yes. It listens to sound your speakers are already playing and reads the journal
files the game writes for exactly this purpose — the same things EDDiscovery,
EDMC and every other companion tool use. It never touches the game process, its
memory, or its files, and it gives you no advantage over any other commander. It
only notices things you could have noticed yourself with headphones and patience.

## Does it actually work?

Partly, and it is worth knowing which parts.

Given the community's published recording of the Landscape Signal, ED-Compass
recovers its period from the audio alone — no template, nothing to match
against — and agrees with the figure Canonn documented. Keyed transmissions are
detected the same way.

Flying with it is harder than analysing a clean recording. In the black it lights
SIGNAL when it recognises the Landscape Signal or a keyed transmission, and marks
anything else unusual on the quieter lamps — but it will not always name what it
has found, and its detection of shapes drawn into the spectrogram is not yet
dependable. Treat what it reports as a lead, not a finding.

It costs a fraction of one CPU core and about 40 MB, so you can leave it
running.

## Finding something

If you catch a signal nobody has catalogued, that's a find worth sharing.

1. Note the system and where you were pointing.
2. Press **Export**. It saves the audio and the spectrogram image together.
3. Take it to the [Canonn Research Group](https://canonn.science/) — they are the
   people who found the Landscape Signal in the first place.

Every detection keeps a small JSON record with the system, coordinates, scores
and period — kept forever, even after the audio itself is cleaned up, so your
observations accumulate into something you can triangulate from.

## Questions

**Will it fill my disk?** No. Recordings are FLAC and capped (about 2 GB by
default, roughly 350 captures). When it's full the **oldest** automatic
recordings are removed first, and **anything you kept yourself with Export goes
last of all**. The written record of every observation survives regardless, even
after its audio is gone. There's a usage bar in the control panel, and an **erase
all** button for when you want the whole folder back at once — that one takes
your Export-kept recordings too.

**Do I need 7.1 surround?** No. Direction finding is an optional extra that needs
it; detection works fine in stereo, which is what almost everyone should use.

**Does it make any sound?** No, deliberately — an audio alert would be picked up
by its own microphone-equivalent and detected as a signal.

**Can I just unzip it?** Yes, there's a portable zip on the releases page.
Settings and recordings stay in that folder. The portable copy doesn't update
itself — when a new version is out, it points you to the download instead.

**Does it update itself?** When you installed it with the installer, yes — but
only when you say so. A banner at the top of the window offers a new version;
one click downloads it, checks it, installs it and reopens ED-Compass. To stop
it checking at all, set `check_for_updates = false` in `config.toml`.

**Something went wrong — what should I send?** `ed-compass.log`, which sits next
to `config.toml`. The run before is kept as `ed-compass.log.old`, so after a crash
and a restart, send that one too.

## More

- **[Technical reference](docs/reference.md)** — how it works, how it was
  validated, every setting, and what it deliberately does not do.
- **[Changelog](CHANGELOG.md)** — what changed in each release, and why.
- **[The Landscape Signal](https://canonn.science/codex/cartographics/the-landscape-signal/)** —
  Canonn's write-up of the thing this was built to find.
- Bugs and ideas: [open an issue](../../issues).

## Credits

The research is the [Canonn Research Group](https://canonn.science/)'s. The
Landscape Signal was found by CMDR PublicStaticVoid in 2019 and triangulated by
CMDR Seventh_Circle; the reference recording that this tool was validated
against is CMDR Serbanstein's. None of their material is redistributed here.

MIT licensed — see [LICENSE](LICENSE). Elite Dangerous is a trademark of Frontier
Developments plc; this is an unofficial tool, not affiliated with or endorsed by
Frontier.

o7



[badge-licence]: https://img.shields.io/github/license/kay-dutch/ed-compass?style=for-the-badge
[badge-rust]: https://img.shields.io/badge/Rust-%23000000.svg?style=for-the-badge&logo=rust&logoColor=white
[badge-ed]: https://img.shields.io/badge/ELITE%20DANGEROUS-unofficial%20tool-F07B05?style=for-the-badge&logo=data:image/svg%2Bxml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyMDAwIDIwMDAiPjxnPjxwb2x5Z29uIGZpbGw9IiNGMDdCMDUiIHBvaW50cz0iOTk5Ljc3NCwxMDUzLjY4NSAxMDY1LjUwNiw5OTUuOTU0IDExODEuNzgxLDk5NS45NTQgMTE1MS4wODQsOTY5LjQxNyAxMDczLjI4MSw5NTUuOTQ1IDEwNzEuMzgzLDkyOC4xNDIgMTEyNS40NTEsOTI4LjE0MiAxMDk0LjQ0LDkwMi4yMzggMTA1OC4yNzMsODk2LjA5IDEwNDkuMjMxLDg0MC4zMDMgMTA2NC42MDIsODI3LjA1NyAxMDQzLjUzNSw1NzEuOTk0IDEwMzMuMDAxLDYyOS41NDMgMTAyNy4yNiw3NzQuNTI1IDk5OS42ODQsNzk1LjIzIDk3Mi40NjgsNzc0LjUyNSA5NjYuNzI3LDYyOS41NDMgOTU2LjE5NCw1NzEuOTk0IDkzNS4xMjYsODI3LjA1NyA5NTAuNDUxLDg0MC4zMDMgOTQxLjQxLDg5Ni45OTQgOTA1LjI4OSw5MDIuMjM4IDg3NC4yNzcsOTI4LjE0MiA5MjguMyw5MjguMTQyIDkyNi40MDIsOTU1Ljk0NSA4NDguNTk4LDk2OS40MTcgODE3LjkwMyw5OTUuOTU0IDkzNC4yMjIsOTk1Ljk1NCAiLz48cGF0aCBmaWxsPSIjRjA3QjA1IiBkPSJNMTE4OC4xNTYsODIwLjU0N2gtMC40NTJ2MzIuNzc2YzAsMCw2MS4zOTMsNDguMzI3LDYxLjM5MywxMDYuMzc0bC02Ny4yMjUsNjcuODEyaC02OC45ODdsLTUxLjY3Myw1MC40NTIgdjAuMzYybDAsMGwtMy41MjYsMTcuMTc5SDk0Mi41ODZsLTMuNTI2LTE3LjEzNGwwLDB2LTAuMzYxbC01MS42NzMtNTAuMzE3aC02OS4wMzNsLTY3LjIyNC02Ny44MTIgYzAtNTcuODY2LDYxLjQzOC0xMDYuMTAzLDYxLjQzOC0xMDYuMTAzdi0zMy40MDloLTAuNDUyTDAsODYuMzI1QzAuNDUyLDI2MS40NiwwLjQ1MiwyOTEuNzA0LDc1LjMxNywzNjEuNjg3IGMxLjY3MywxLjQ5Miw2Ni45MDcsNjMuMjkxLDc2LjIyMSw3MC42MTR2MS4yNjZjMCwxNjIuMDI1LDAsMTYyLjAyNSw2My4yOTEsMjE2Ljk5OWMxLjk4OSwxLjc2Myw3My43MzQsNjguOTQxLDczLjczNCw2OC45NDEgcy0wLjI3MSwyMi45MjEsMCwzMC4yNDRjMCwxMTYuNDExLDAsMTE3Ljc2OCw1My4zLDE3NS40MDdjMTkuODkyLDIxLjUyLDEwMi43MTIsOTkuNDU4LDE4My45NTEsMTc0LjU5M0gyNjguMTczbDI4OC41MTgsMjU3LjY4NiBoMzE1LjgyM2wtMjguMjEsNDkuNzI5SDYwOC44NjFsNzguOTc5LDY3LjgxM2gyMDUuMjg5bDEwNi45NjItMjEwLjI2M2wxMDkuMjIzLDIxMC4yNjNoMjAyLjI2bDc4Ljk3OS02Ny44MTNoLTIzMi41MDQgbC0yOC4yMS00OS43MjloMzE2LjgxN2wyODUuNDg4LTI1Ny42ODZoLTI1Ny42ODZjODEuMzc1LTc1LjMxNiwxNjMuOTY5LTE1My4wNzQsMTgzLjkwNi0xNzQuNTQ4IGM1My4zOTEtNTcuNjQsNTMuMjU1LTU4Ljc3MSw1My4yNTUtMTc1LjM2MWMwLTcuMzY5LDAtMzAuMjg5LDAtMzAuMjg5czcxLjc0NS02Ny4xMzQsNzMuNzMzLTY4Ljg5NyBjNjMuMjkyLTU1LjE1Myw2My4yOTItNTUuMTUzLDYzLjI5Mi0yMTYuOTk4di0xLjI2NmM5LjQwMy03LjAwNyw3NC4zNjYtNjkuMDc4LDc2LjA0LTcwLjU3IGM3NC44NjMtNjkuOTM3LDc0Ljg2My0xMDAuMjI2LDc1LjMxNi0yNzUuNDk3TDExODguMTU2LDgyMC41NDd6Ii8%2BPHBhdGggZD0iTTEwMDEuNDQ3LDE5MTMuNjc2TDEwMDEuNDQ3LDE5MTMuNjc2TDEwMDEuNDQ3LDE5MTMuNjc2eiIvPjxwYXRoIGZpbGw9IiNGMDdCMDUiIGQ9Ik0xMDAxLjk0NCwxNDAyLjczNWwtMTAyLjAzNCwyNDMuMjY0bDcwLjE2Myw2OC4xMjljLTkuMzEzLDU4LjU0NC0xOC4wODQsMTE3LjEzNC0xOC41MzUsMTI5LjQ3NiBjLTAuNjM0LDI1LjQ5Nyw0Ny40MjMsNjcuODEyLDQ5LjcyOSw3MC4wNzJjMi4zOTYtMi4wOCw1MC40MDYtNDQuNTc1LDQ5LjcyOS03MC4wNzJjLTAuMzE2LTExLjk4LTguNzI1LTY3LjgxMy0xNy43NjctMTI0LjYzOSBsNzAuMTYzLTcyLjk2NkwxMDAxLjk0NCwxNDAyLjczNXoiLz48L2c%2BPC9zdmc%2B