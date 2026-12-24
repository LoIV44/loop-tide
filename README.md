# Loop Tide

Three percussion parts, one loop, no dependencies. Loop Tide spreads each part's hits across a shared grid and turns them into a MIDI clip you can drag into your DAW. Try a 16-step grid with 4 kick, 5 rimshot, and 7 closed-hat hits: the kick stays regular while the other parts shift around it.

```text
KICK  x...x...x...x...
RIM   x..x..x..x..x...
HAT   x.x.x.x..x.x.x..
```

## Try it

With Rust 1.70 or newer, run this in PowerShell or a POSIX shell:

```sh
cargo run --locked --offline -- 16 4 5 7 96 tide.mid
```

The arguments are **steps, kick hits, rimshot hits, hat hits, BPM, output file**. Steps are sixteenth notes. Each lane starts on step 1 unless muted with zero hits. Use 1–64 steps, no more hits than steps, and 30–300 BPM. The command prints the actual pattern and creates a new file without overwriting an existing one.

Import the file as a MIDI clip or track and route it to a drum instrument. It sends on MIDI channel 10 with kick 36, side stick 37, and closed hat 42. Sound depends on the instrument you choose. If your DAW ignores the file's tempo, set the session to the matching BPM. For a 16-step grid, loop one 4/4 bar; for other lengths, set the loop to the corresponding number of sixteenth notes.

The scheduler marks step `floor(i * steps / hits)` for hit `i`. The gaps differ by at most one step, including the wraparound. The file is standard format-0 MIDI with 480 ticks per quarter note and a loop end marker at the exact grid boundary. It contains note events, not audio.

```sh
cargo test --locked --offline
```
