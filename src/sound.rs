//! The clatter. Every leaf that lands starts its own short click, synthesized at launch and placed
//! left or right of centre by its column.

use crate::board::{COLUMNS, Landing};

const SAMPLE_RATE: u32 = 48_000;
const CLICKS: usize = 12;
const MAX_VOICES: usize = 400;
#[cfg(not(target_arch = "wasm32"))]
mod native {
    use super::*;
    use std::sync::{Arc, Mutex};

    use rune::{AudioOutput, AudioOutputSpec, SampleFormat};

    /// Keep the output open this long after the last leaf, so steady ticking doesn't reopen it.
    pub(super) const LINGER_SECONDS: f64 = 2.5;

    pub struct Clatter {
        /// Landings on their way to the audio thread.
        pub(super) queue: Arc<Mutex<Vec<Landing>>>,
        pub(super) output: Option<AudioOutput>,
        playing: bool,
        last_landing: f64,
    }

    impl Clatter {
        /// Without a sound device the board is silent.
        pub fn new() -> Self {
            Self::with_volume(1.0)
        }

        pub(super) fn with_volume(volume: f32) -> Self {
            let queue = Arc::new(Mutex::new(Vec::new()));
            let inbox = queue.clone();
            let mixer = Mutex::new(Mixer::new());
            let spec = AudioOutputSpec::new(SampleFormat::F32, SAMPLE_RATE, 2)
                .app_name("Fallblatt")
                .stream_name("Clatter")
                .volume(volume)
                .on_render(move |out, _| {
                    let mut mixer = mixer.lock().unwrap_or_else(|e| e.into_inner());
                    if let Ok(mut inbox) = inbox.try_lock() {
                        inbox.drain(..).for_each(|landing| mixer.start(landing));
                    }
                    mixer.render(out);
                    out.len() / 2
                });
            Self {
                queue,
                output: AudioOutput::open(spec).ok(),
                playing: false,
                last_landing: 0.0,
            }
        }

        pub fn play(&mut self, landings: &[Landing], clock: f64) {
            let Some(output) = &self.output else {
                return;
            };
            if landings.is_empty() {
                return;
            }
            self.last_landing = clock;
            self.queue
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .extend_from_slice(landings);
            if !self.playing {
                output.play();
                self.playing = true;
            }
        }

        /// Closes the output once the board has been quiet for a while. Returns the seconds left.
        pub fn rest(&mut self, clock: f64) -> Option<f64> {
            if !self.playing {
                return None;
            }
            let left = self.last_landing + LINGER_SECONDS - clock;
            if left > 0.0 {
                return Some(left);
            }
            if let Some(output) = &self.output {
                output.pause();
            }
            self.playing = false;
            None
        }
    }
}
#[cfg(not(target_arch = "wasm32"))]
pub use native::Clatter;
#[cfg(all(test, not(target_arch = "wasm32")))]
use native::LINGER_SECONDS;

#[cfg(target_arch = "wasm32")]
mod browser {
    use super::*;
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen(module = "/web/audio.js")]
    extern "C" {
        fn enable(on: bool);
        fn register(samples: &[f32], rate: u32);
        fn schedule(events: &[f32]);
    }
    pub struct Clatter {
        mixer: Mixer,
        registered: bool,
    }
    impl Clatter {
        pub fn new() -> Self {
            Self {
                mixer: Mixer::new(),
                registered: false,
            }
        }
        pub fn enable(&mut self, on: bool) {
            enable(on);
            if on && !self.registered {
                for sample in self.mixer.running.iter().chain(&self.mixer.stopping) {
                    register(sample, SAMPLE_RATE);
                }
                self.registered = true;
            }
        }
        pub fn rest(&mut self, _: f64) -> Option<f64> {
            None
        }
        pub fn play(&mut self, landings: &[Landing], _: f64) {
            if landings.is_empty() || !self.registered {
                return;
            }
            for &l in landings {
                self.mixer.start(l);
            }
            let mut events = Vec::with_capacity(self.mixer.voices.len() * 5);
            for v in self.mixer.voices.drain(..) {
                let [left, right] = v.gain;
                let pan = right.atan2(left) * 4. / std::f32::consts::PI - 1.;
                events.extend([
                    v.click as f32,
                    v.pitch,
                    left.hypot(right),
                    pan,
                    -v.at / SAMPLE_RATE as f32,
                ]);
            }
            schedule(&events);
        }
    }
}
#[cfg(target_arch = "wasm32")]
pub use browser::Clatter;

/// Re-run the exact same cue sheet and motors on a virtual clock for FFmpeg.
/// No microphone, sound device or wall-clock delays enter the recording.
#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
pub fn soundtrack() -> std::io::Result<()> {
    use crate::{
        board::{Board, Sheet},
        journey::{Journey, LENGTH},
    };
    use std::io::{BufWriter, Write, stdout};

    const FPS: u32 = 60;
    let mut output = BufWriter::new(stdout().lock());
    let mut mixer = Mixer::new();
    let mut journey = Journey::default();
    let mut board = Board::new();
    let mut shown = Sheet::new();
    let mut samples = [0.; (SAMPLE_RATE / FPS * 2) as usize];
    for _ in 0..(LENGTH as u32 * FPS) {
        if let Some(hits) = journey.advance(f64::from(1.0 / FPS as f32), &mut board, &mut shown) {
            for hit in hits {
                mixer.start(hit);
            }
        }
        mixer.render(&mut samples);
        for sample in samples {
            output.write_all(&sample.to_le_bytes())?;
        }
    }
    output.flush()
}

struct Voice {
    click: usize,
    /// Position in the click; negative while the leaf is still falling.
    at: f32,
    /// Playback speed, so equal clicks don't sound equal.
    pitch: f32,
    gain: [f32; 2],
}

struct Mixer {
    /// Leaves dropping on leaves, then the same with the module coming to a stop.
    running: Vec<Vec<f32>>,
    stopping: Vec<Vec<f32>>,
    voices: Vec<Voice>,
    random: Random,
}

impl Mixer {
    fn new() -> Self {
        let mut random = Random(0x2545_f491);
        Self {
            running: (0..CLICKS).map(|_| click(&mut random, false)).collect(),
            stopping: (0..CLICKS).map(|_| click(&mut random, true)).collect(),
            voices: Vec::with_capacity(MAX_VOICES),
            random,
        }
    }

    fn start(&mut self, landing: Landing) {
        if self.voices.len() >= MAX_VOICES {
            return;
        }
        // A full board is loud, but not two hundred times as loud as one module.
        let crowd = (1.0 + self.voices.len() as f32 / 14.0).sqrt();
        let gain = self.random.between(0.6, 1.0) * if landing.last { 1.25 } else { 0.8 } / crowd;
        let pan = landing.column as f32 / (COLUMNS - 1) as f32 * 1.1 + 0.235;
        self.voices.push(Voice {
            click: self.random.below(CLICKS) + if landing.last { CLICKS } else { 0 },
            at: -landing.at * SAMPLE_RATE as f32,
            pitch: match landing.track {
                Some(i) => [2.0, 1.65, 1.3, 1.0, 0.82, 0.65, 0.49, 0.34][i],
                None => self.random.between(0.86, 1.16),
            },
            gain: [gain * pan.cos(), gain * pan.sin()],
        });
    }

    /// Adds all voices up into interleaved stereo.
    #[cfg(not(target_arch = "wasm32"))]
    fn render(&mut self, out: &mut [f32]) {
        out.fill(0.0);
        let (running, stopping) = (&self.running, &self.stopping);
        self.voices.retain_mut(|voice| {
            let click = match voice.click.checked_sub(CLICKS) {
                Some(i) => &stopping[i],
                None => &running[voice.click],
            };
            for frame in out.as_chunks_mut::<2>().0 {
                if voice.at >= 0.0 {
                    let i = voice.at as usize;
                    let Some(&next) = click.get(i + 1) else {
                        return false;
                    };
                    let sample = click[i] + (next - click[i]) * voice.at.fract();
                    frame[0] += sample * voice.gain[0];
                    frame[1] += sample * voice.gain[1];
                    voice.at += voice.pitch;
                } else {
                    voice.at += 1.0;
                }
            }
            true
        });
        for sample in out {
            *sample = sample.tanh();
        }
    }
}

/// One plastic leaf hitting the next: a burst of noise and a few quickly damped resonances. A
/// module that stops also knocks on its frame.
fn click(random: &mut Random, stop: bool) -> Vec<f32> {
    let rate = SAMPLE_RATE as f32;
    // Frequency in hertz, decay in seconds, level.
    let mut modes = vec![
        (random.between(1500.0, 2300.0), 0.0030, 0.30),
        (random.between(3100.0, 4700.0), 0.0018, 0.24),
        (random.between(620.0, 880.0), 0.0060, 0.14),
    ];
    if stop {
        modes.push((random.between(170.0, 240.0), 0.0150, 0.30));
        modes.push((random.between(380.0, 520.0), 0.0090, 0.20));
    }
    let length = (rate * if stop { 0.070 } else { 0.030 }) as usize;
    let mut smooth = 0.0;
    (0..length)
        .map(|i| {
            let t = i as f32 / rate;
            let white = random.between(-1.0, 1.0);
            smooth += (white - smooth) * 0.35;
            // Noise without its bass, so a crowd of clicks rustles instead of roaring.
            let noise = (white - smooth) * (-t / 0.0011).exp() * 0.42;
            let ring: f32 = modes
                .iter()
                .map(|(hz, decay, level)| {
                    (t * hz * std::f32::consts::TAU).sin() * (-t / decay).exp() * level
                })
                .sum();
            let attack = (i as f32 / 10.0).min(1.0);
            let fade = ((length - i) as f32 / 200.0).min(1.0);
            (noise + ring) * attack * fade * 0.5
        })
        .collect()
}

/// Xorshift: the same clicks on every launch.
struct Random(u32);

impl Random {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    fn below(&mut self, n: usize) -> usize {
        self.next() as usize % n
    }

    fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * (self.next() >> 8) as f32 / (1 << 24) as f32
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    const FRAME: usize = SAMPLE_RATE as usize / 60;

    fn landing(column: usize, at: f32, last: bool) -> Landing {
        Landing {
            at,
            column,
            last,
            track: None,
        }
    }

    fn loudness(samples: impl Iterator<Item = f32>) -> f32 {
        let (sum, n) = samples.fold((0.0, 0), |(sum, n), s| (sum + s * s, n + 1));
        (sum / n as f32).sqrt()
    }

    #[test]
    fn a_click_starts_when_the_leaf_lands_and_ends() {
        let mut mixer = Mixer::new();
        mixer.start(landing(0, 0.010, true));
        let mut out = vec![0.0; 2 * SAMPLE_RATE as usize / 5];
        mixer.render(&mut out);
        let start = out.iter().position(|s| *s != 0.0).unwrap() / 2;
        assert!((480..490).contains(&start), "started at {start}");
        assert!(mixer.voices.is_empty());
        assert_eq!(out.last(), Some(&0.0));
    }

    #[test]
    fn columns_are_heard_from_left_to_right() {
        for (column, left_is_louder) in [(0, true), (COLUMNS - 1, false)] {
            let mut mixer = Mixer::new();
            mixer.start(landing(column, 0.0, false));
            let mut out = vec![0.0; 4 * FRAME];
            mixer.render(&mut out);
            let side = |s: usize| loudness(out.iter().skip(s).step_by(2).copied());
            assert_eq!(side(0) > side(1), left_is_louder);
        }
    }

    #[test]
    fn a_full_board_is_louder_but_does_not_clip() {
        let mut out = vec![0.0; 2 * FRAME];
        let mut level = |modules: usize| {
            let mut mixer = Mixer::new();
            let mut sum = Vec::new();
            for frame in 0..60 {
                for module in 0..modules {
                    if (module * 7 + frame) % 4 == 0 {
                        let at = (module % 16) as f32 / 960.0;
                        mixer.start(landing(module % COLUMNS, at, false));
                    }
                }
                mixer.render(&mut out);
                sum.extend_from_slice(&out);
            }
            let peak = sum.iter().fold(0.0_f32, |p, s| p.max(s.abs()));
            assert!(peak < 0.99, "{modules} modules peak at {peak}");
            loudness(sum.into_iter())
        };
        let (one, full) = (level(1), level(256));
        assert!(full > 3.0 * one && full < 0.4, "one {one}, full {full}");
    }
    /// Opens the real output, muted: `cargo test -- --ignored`.
    #[test]
    #[ignore = "needs a sound device"]
    fn the_output_opens_and_rests() {
        let mut clatter = Clatter::with_volume(0.0);
        clatter.play(&[landing(3, 0.0, true)], 0.0);
        std::thread::sleep(std::time::Duration::from_millis(600));
        let output = clatter.output.as_ref().unwrap();
        assert!(output.accepted_frames() > 0);
        assert!(clatter.queue.lock().unwrap().is_empty());
        assert!(clatter.rest(1.0).is_some());
        assert_eq!(clatter.rest(LINGER_SECONDS + 0.1), None);
    }
}
