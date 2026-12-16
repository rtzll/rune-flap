# rune-flap

The split-flap board from the station hall, as a Mac app. It shows live train departures in Berlin, the time, pictures and anything you type, and it clatters. Built in Rust with [Rune](https://github.com/anomalyco/rune).

![A black split-flap board with train departures from Berlin Hbf. Some rows are finished, others are still turning through the alphabet.](assets/board.png)

[Build on macOS](#build-on-macos) · [Pages](#pages) · [Shortcuts](#shortcuts) · [How the board works](#how-the-board-works)

## Build on macOS

You'll need Rust 1.99.1 or later and the Xcode Command Line Tools. From the repository root, build and open the app, which is called **Fallblatt** (split-flap).

```sh
./scripts/bundle.sh
open target/Fallblatt.app
```

## Pages

- **Abfahrt** lists the next trains with their platform and delay. **AUSFALL** means cancelled. **←** and **→** switch between Hauptbahnhof, Südkreuz, Gesundbrunnen, Ostbahnhof, Spandau and the airport.
- **Uhr** is a clock with digits as tall as the board.
- **Text** shows whatever you type or paste. Pick a colour and drag across the board to paint.
- **Bilder** cycles through four pictures made of coloured flaps.

**Ton** turns the clatter on and off. The app remembers your page, station and text.

![A clock whose large white digits are made of whole flaps, with the date and seconds below.](assets/clock.png)

![The text page reads "Hallo Welt, Grüße aus Rust" in capitals, with a zigzag of orange flaps painted below.](assets/text.png)

## Shortcuts

| Shortcut | Action |
| --- | --- |
| **⌘1** to **⌘4** | Open a page |
| **← / →** | Previous or next station or picture |
| Arrows, **Return**, **Backspace** | Move and edit on the text page |
| **⌘V** | Paste a message, wrapped and centred |
| **⌘E / ⌘K** | Centre or clear the text |
| **Esc** | Stop painting |
| **⌘T** | Sound on or off |

## How the board works

The board has 256 modules, each with a stack of 66 flaps: letters, digits, punctuation and seven colours.

- **Order.** As in the real thing, a module only turns forwards. Getting from B to A means going through the whole stack.
- **Motion.** A flap starts slowly, speeds up as it falls and bounces when it lands. No two modules run at quite the same speed.
- **Depth.** One WGSL shader draws everything. For each pixel it works out where your line of sight meets the turning flap, so perspective, shadows and motion blur follow from the angle.
- **Light.** The lamp above the board shifts slightly with the pointer.
- **Sound.** Every landing flap makes its own click, placed left or right by its column. There are no recordings.

The [development guide](docs/development.md) covers the code layout, the offline timetable and rendering without a window.

## Data and privacy

Departures come from the public [v6.bvg.transport.rest](https://v6.bvg.transport.rest) API. The app sends it the station you picked and nothing else. Your text stays on your Mac.

This is an independent project with no connection to BVG or Deutsche Bahn. Check official sources when it matters that you catch the train.

## License

[MIT](LICENSE)
