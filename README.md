# rune-flap

**Fallblatt** is a split-flap display you can write on, paint and hear. Built with Rust and [Rune](https://github.com/anomalyco/rune).

[Watch The Journey](assets/journey.mp4) · 19.5 seconds · Stereo

![London departures on the Fallblatt split-flap display](assets/board.png)

## Build on macOS

Install Rust 1.99.1 or later and the Xcode Command Line Tools. From this directory run

```sh
./scripts/bundle.sh
open target/Fallblatt.app
```

## Try it in a browser

The [experimental WebGPU build](docs/development.md#webassembly) runs the same Rust engine and shader. Turn on Sound for the clatter.

## Explore

- **Departures** shows fictional flights from London and Tokyo and trains from Berlin. Use the left and right arrows to switch. Each timetable starts at 18:42 and runs on a simulated clock.
- **Clock** shows local time or six world cities in giant digits. Choose Countdown for a timer from 1 to 99 minutes.
- **Playground** lets you type, paste or drag a brush across the board. Escape puts the brush down. Use ⌘E to center and ⌘K to clear.
- **Gallery** rotates through seven pieces of pixel art. Select a thumbnail or use the arrow keys. Click Slideshow to pause.
- **Weather** shows fictional weather postcards. Switch cities with the arrows and choose Celsius or Fahrenheit.
- **Music** turns the columns into 32 sixteenth notes. Click or drag to add beats, start on a lit pad to erase, and press Play or Space. Each row has a different pitch. The arrows adjust tempo in steps of 5 BPM.
- **Demo** follows flight BA 986 from London to Berlin. Press Space to pause or resume. Replay starts again from a blank board.

Switch pages on macOS with ⌘1 through ⌘7. Toggle sound with ⌘T. The app remembers your page, departure board and artwork locally. All examples run offline.

## How it works

The 256 modules each carry a deck of 66 flaps. They only travel forwards. Going from A to B takes one click, going back takes 65. Digit counters can roll directly from nine to zero.

A single WGSL shader intersects the viewing ray with the turning flap. Shadows, perspective and motion blur follow its angle. Move the pointer to shift the lamp. The stereo mixer groups close impacts into one softer click and adds a low knock when a module stops. Music keeps every note.

See the [development guide](docs/development.md) for tests and headless rendering.

## License

[MIT](LICENSE)
