<p align="right"><a href="README.md">Русский</a> · <b>English</b></p>

<h1 align="center">Glass Widgets</h1>

<p align="center"><b>Native Liquid-Glass desktop widgets for Windows 10/11, with no WebView and no Electron.</b><br>
Translucent cards refract your wallpaper, live ones too. Drawn with Direct2D, the installer is about 1.3 MB.</p>

<p align="center">
<a href="https://github.com/chvdbhcx-del/glass-widgets/releases/latest"><img src="https://img.shields.io/github/v/release/chvdbhcx-del/glass-widgets?label=version&color=3b82f6&labelColor=3a3f47" alt="Version"></a>
<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078d4?labelColor=3a3f47" alt="Windows 10 and 11">
<a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-6e7681?labelColor=3a3f47" alt="License: MIT"></a>
</p>

<p align="center">
<a href="#download"><b>Download: Windows</b></a>
</p>

<p align="center">
<a href="#features">Features</a> · <a href="#limitations">Limitations</a> · <a href="#license">License</a>
</p>

## Download

| | What | File | Version |
|---|---|---|---|
| **Windows** | Windows 10/11 x64, installer `GlassWidgets_<version>_x64-setup.exe`, no administrator rights needed | [Download](https://github.com/chvdbhcx-del/glass-widgets/releases/latest) | ![version](https://img.shields.io/github/v/release/chvdbhcx-del/glass-widgets?label=&color=3b82f6) |

- **Windows** — the installer works per user and can start Glass Widgets with Windows. It is not code-signed, so SmartScreen may ask you to confirm: "More info" → "Run anyway".

Older builds: [all releases](https://github.com/chvdbhcx-del/glass-widgets/releases). Project page: [chvdbhcx-del.github.io/glass-widgets](https://chvdbhcx-del.github.io/glass-widgets/). Changelog: [CHANGELOG](CHANGELOG.md).

<p align="center"><img src="docs/images/hero.png" width="100%" alt="Glass Widgets on the desktop: glass cards over a wallpaper"></p>

<sub>Screenshots are in demo mode, the data is made up.</sub>

## Who it is for

For anyone who wants a clock, calendar, weather, system stats and notes on the Windows desktop in one tidy glass look. The widgets are drawn natively, with no WebView and no Electron, and use little of your computer's resources. Live wallpapers keep working.

## Features

The cards float above the wallpaper (an animated one too) and under your windows, like desktop widgets should. It is one transparent layered window, drawn on the GPU.

| Real glass | Dark, light or auto | Live wallpapers |
|---|---|---|
| Each card refracts and blurs the wallpaper behind it, with a chromatic fringe, a specular highlight that follows the light and a soft materialise animation. Cards that touch merge into one liquid blob | Dark, light or automatic glass, crisp Medeo Sans typography (bundled, SIL OFL), a hover light that follows the pointer | The glass reads the wallpaper window itself (Windows Graphics Capture), so it follows videos and animated wallpapers |

| Visible to screen recorders | Light on resources | Widgets and layouts |
|---|---|---|
| The layer never captures itself, so the cards show up in screenshots and recordings | About 8–9 % of one CPU core and about 145 MB of RAM with a video wallpaper. The desk sleeps while nobody can see it | S / M / L sizes on a snap grid, drag and drop, named layouts, several monitors |

<p align="center"><img src="docs/images/grid-appearance.en.png" width="100%" alt="Edit mode and widget gallery, light glass"></p>

<p align="center"><img src="docs/images/widgets.png" width="100%" alt="More widgets on the desktop"></p>

<sub>Screenshots are in demo mode, the data is made up.</sub>

**Widgets.** Cards snap to a grid, can be dragged, resized from the right-click menu and merge when they touch. A click on a card opens the matching Windows tool: Task Manager, This PC, Alarms & Clock, the calendar app, a weather search for the shown city, the Bluetooth settings, the Sound and Display settings. Nothing opens in edit mode, while a card is dragged, or in previews.

<p align="center"><img src="docs/images/clicks.png" width="100%" alt="What a click on a card opens"></p>

<sub>Screenshots are in demo mode, the data is made up.</sub>

<details>
<summary>All widgets (27)</summary>

| Widget | Shows | Click |
|---|---|---|
| **Clock** | analog face; M adds the digital time and date, L adds world clocks | Alarms & Clock |
| **World Clock** | city columns with mini analog clocks (light by day, dark by night) | city removes it, `+` adds one |
| **Calendar** | month grid with today marked; L pages months with the chevrons | calendar app (Google Calendar if none is installed) |
| **Next event** | upcoming events from a local `.ics` file or a calendar subscription link | calendar; `Ctrl`+click changes the source |
| **Reminders** | tasks with due times | tick off, add new |
| **Countdown** | days left to a date, with a progress ring | set date and title |
| **Timer** | timer, stopwatch and Pomodoro | start / pause / reset |
| **Music** | now playing from the Windows media controls, cover, prev / play / next | media buttons |
| **Weather** | current weather, hourly and 5-day forecast (Open-Meteo) | city name: change city; the rest: weather search |
| **Batteries** | this PC and Bluetooth devices as rings | Bluetooth settings |
| **System** | CPU, RAM and GPU (NVIDIA, through NVML) with graphs | Task Manager |
| **Disks** | used / free space of your drives | This PC |
| **Network** | download / upload speed with sparklines | Task Manager |
| **Processes** | the busiest programs by CPU or RAM | header: CPU / RAM; the rest: Task Manager |
| **Notes** | sticky notes, stored locally | select, edit, add |
| **Shortcuts** | launcher tiles for apps, folders and sites (sites with their own icons) | launch; `+` adds, right click removes |
| **Clipboard** | history of copied text | row puts it back, right click forgets it |
| **Photos** | slideshow of one folder | next photo, right click picks the folder |
| **Rates** | currency pairs with sparklines | cycle pairs / edit the list |
| **Crypto** | coin prices and 24 h change | cycle coins / edit the list |
| **Quote of the Day** | a short saying from a built-in list (works offline) | next quote |
| **Quick Actions** | volume and brightness sliders, Wi-Fi / Bluetooth / theme / mute, lock, sleep, restart, shut down (second click to confirm) | glyph left of the sliders opens Sound / Display settings |
| **Agents** | Claude Code / Codex sessions from the Pill island hooks: project, working or waiting, count (Pill data is read-only) | — |
| **Tasks** | a plain checklist: open count and next task (S), up to 5 tasks with checkboxes (M); stored locally | `+` adds, click ticks, right click deletes |
| **Ping** | round-trip time to 1.1.1.1, your gateway and hosts you add, with loss and a 60-sample sparkline (ICMP through the Windows API; only a live card on the desk pings, previews send nothing) | `+` adds a host, right click removes one |
| **Disk health** | Windows health verdict of each physical disk (worst first) with temperature, wear and power-on hours where Windows reports them (often "n/a" without administrator rights) | — |
| **Downloads** | browser files still being written to your Downloads folder (`.crdownload`, `.part`, `.download`, growing `.tmp`) with size and speed; the folder is only listed, no file is opened | — |

</details>

<details>
<summary>Hotkeys</summary>

| Keys | Action |
|---|---|
| `Ctrl+Alt+G` | settings panel |
| `Ctrl+Alt+W` | edit mode: gallery to add widgets, resize, remove |
| `Ctrl+Alt+Q` | quit (if another program already owns this combination, close the process from Task Manager) |

The same actions are in the tray icon menu.

</details>

**Tray icon.** Glass Widgets lives in the notification area (Windows 11 may keep it under the `^` chevron: drag it out to pin it). Left click opens the settings panel; right click shows a menu: Settings, Edit Widgets, Hide / Show Widgets, Layouts, Scenes, Monitor, Language, Start with Windows, Quit.

**Layouts** keep named desks (cards and glass look). Pick one to switch: the desk you leave is saved back into the layout that was active, so nothing is lost. "Save current layout as…" names the current desk, "Delete current layout" forgets the active name (the desk stays).

**Settings panel.** The sliders change the look of the widgets live: glass amount, blur, refraction, chromatic fringe, saturation, brightness, frosting, highlights, glow, corner roundness and card size. The panel also switches dark / light / auto glass, dimming, live or plain glass (plain means no wallpaper capture, the cheapest), autostart, the monitor the desk lives on and the accent colour (blue, or taken from the wallpaper) of card titles and of the panels' own buttons and focus rings. "Reset look" brings everything back to the defaults.

<p align="center"><img src="docs/images/settings.png" width="100%" alt="Settings panel"></p>

<p align="center"><img src="docs/images/dialogs.png" width="100%" alt="Text prompt for adding a reminder"></p>

<sub>Screenshots are in demo mode, the data is made up.</sub>

Text prompts and context menus are drawn by the app itself in the same glass look.

**Language.** The interface (widgets, gallery, panels, menus, the installer) speaks English and Russian. "Language" in the settings panel and in the tray menu is Auto (Russian when Windows is displayed in Russian, English otherwise), Русский or English. The change applies at once, no restart. Your own text (notes, reminders, shortcut names, city) is never translated.

**Panels and sliders.** Drag the panel or the gallery by an empty spot: it remembers where you left it. The sliders also work from the keyboard: `Up` / `Down` / `Tab` pick one, `Left` / `Right` change it by 1 %, with `Shift` by 10 %, `Home` / `End` jump, `Backspace` resets it. The mouse wheel works too.

**Updates.** "Check for updates" asks GitHub once for the latest release. Updates are installed only when you press the button and are verified by checksum.

**Glass Widgets Pro.** Most widgets are free. Seven are Pro: Agents, Processes, Crypto, Ping, Disk health, Downloads and Photos. In the gallery they are marked `PRO`; picking one without a key asks for it. Buy a key on [Gumroad](https://chvdbox.gumroad.com/l/widgets-pro) (one key also unlocks Pill Pro), then use the tray menu → "Enter Pro key…". The key is checked once at `api.gumroad.com` and re-checked every 30 days in the background; a network error never turns Pro off. Pro cards that are already on your desk keep working without a key.

**Performance.** Measured on a desktop with a video wallpaper:

| Metric | Value |
|---|---|
| CPU | about 8–9 % of one core |
| RAM | about 145 MB, flat over time |
| Autopause | the capture and the live glass stop while the session is locked, the monitors are off, the PC suspends, or other windows cover every card completely (a partly visible card keeps everything running); everything resumes at once |
| Still wallpaper | the capture backs off from 15 fps to 2 fps while the wallpaper under the cards does not change |

## Limitations

<details>
<summary>What to know before you start</summary>

- **Privacy:** no telemetry, no accounts. Everything is stored locally.
- **Network:** used only by the widgets that need it: Weather (Open-Meteo; without a city set, one lookup of your approximate position by IP through ipwho.is), Rates and Crypto (open.er-api.com, CoinGecko), Shortcuts (the icon of a site tile), Next event (only when you give it a calendar link). Quote of the Day and everything else work offline. A card that is only a gallery preview never connects: previews use built-in sample data.
- **Calendar link:** fetched only while the card is on the desktop (never in the gallery preview), at most every 30 minutes, at most 2 MB, 15 s timeout. The last good copy is kept locally, so the card also works offline. Only `https` is accepted (`webcal` is rewritten to it); `user:password@` forms, `localhost`, `*.local` and private, loopback and link-local addresses are refused. The link is never written to any log (only its host), because it usually contains a secret token.
- **Update check:** runs only when you press "Check for updates" or turn on the check at start (off by default). An installer is downloaded only after you press "Update now".
- **Equalizer** of the Music card (M): analyses the system output audio locally, only while the card is on screen and playing. The sound is never stored or sent, and the equalizer can be turned off.
- **Pro key:** sent only to `api.gumroad.com`, when you enter it and once every 30 days after that.
- **Without administrator rights,** Disk health often shows "n/a" instead of temperature, wear and power-on hours: Windows does not always report them. Glass Widgets itself needs no administrator rights.
- **The installer is not code-signed,** so SmartScreen may ask you to confirm.
- **Graphics card:** GPU data in the System card comes only from NVIDIA (through NVML).
- **Platform:** Windows 10/11 x64 only.

</details>

## License

MIT, see [LICENSE](LICENSE). This is an independent clean-room implementation and is not affiliated with or endorsed by Apple.
