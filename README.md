# rune-flap

**Fallblatt** is a split-flap board with 256 mechanical cells. Type a message, paint a skyline or turn the same eight rows into a drum machine. Built in Rust with [Rune](https://github.com/anomalyco/rune) for macOS and the browser.

[![The London departures board clears around Berlin. The letters give way to a white plane that flies off the board.](assets/demo/hero.gif)](https://flap.christianrotzoll.com/journey.mp4)

[Try the board](https://flap.christianrotzoll.com/) · [Watch The Journey with sound](https://flap.christianrotzoll.com/journey.mp4) · [Build on macOS](#build-on-macos) · [Development](docs/development.md)

Turn on **Sound** and choose **Demo** to follow flight BA 986 from London to Berlin in 19.5 seconds. Press **Space** to pause or resume. The browser starts muted and offers the film if WebGPU is unavailable.

## Build on macOS

You’ll need Rust 1.99.1 or later and the Xcode Command Line Tools. From the project directory, build and open the locally signed app.

```sh
./scripts/bundle.sh
open target/Fallblatt.app
```

Use **⌘1** through **⌘7** to switch modes and **⌘T** to toggle sound. Fallblatt remembers your last mode, departure board and artwork locally.

## Play with the board

### Write a sign

Open **Playground** and start typing, or paste a few lines to center them. Pick a color and drag across the flaps to paint. Press **Escape** to put the brush down.

![Letters spin into place to spell MEET ME IN BERLIN. A brush paints a yellow stripe underneath.](assets/demo/playground.gif)

Each drum turns forward. Going from A to B takes one click. Going back to A takes 65. On Mac, **⌘E** centers your message and **⌘K** clears the board.

### Paint with moving pixels

In **Gallery**, pick a thumbnail or use the arrow keys to browse seven pictures. Watch which parts of the sky stay still as Berlin turns into Mount Fuji.

![The Berlin TV tower at sunset flips into a snow-capped Mount Fuji above blue water.](assets/demo/gallery.gif)

Only cells whose targets change need to move. The others keep their current flaps. **Slideshow** advances every 20 seconds.

### Draw a beat

Open **Music** and press **Play** or **Space**. Each column lasts a sixteenth note. Each row plays a different pitch of the same mechanical click.

![An amber playhead sweeps across a pattern of colored flaps in the 32-step sequencer.](assets/demo/music.gif)

Drag from a blank cell to add beats or from a lit cell to erase them. Use the arrow keys to change the tempo in steps of 5 BPM. **Preset** brings back the original pattern.

### Watch a minute turn

**Clock** shows local time or six world cities. The large digits use two-sided drums so they can change in a single flip. Choose **Countdown** for a timer from 1 to 99 minutes.

![The clock rolls from 10:14 to 10:15 as the seconds reach zero. Only the changing pixels flip.](assets/demo/clock.gif)

**Departures** cycles through sample flights from London and Tokyo and trains from Berlin. **Weather** shows illustrated forecasts in Celsius or Fahrenheit. Both use fictional data and work offline.

## How the flaps move

The [board](src/board.rs) tracks each flap’s angle, speed and bounce. A single [WGSL shader](src/flaps.wgsl) draws both sides of the falling leaf, its shadow and the lettering underneath. Move the pointer to shift the light.

The [stereo mixer](src/sound.rs) places each click by column. When hundreds of flaps turn together, nearby impacts share a softer click. Music keeps every note.

The browser runs the same Rust code and shader through WebAssembly and WebGPU. The [development guide](docs/development.md) covers the web build, tests and how to record the film and previews.

## License

[MIT](LICENSE)
