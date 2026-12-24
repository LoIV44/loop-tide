use std::{env, fs::OpenOptions, io::Write, path::Path};

const STEP: u32 = 120;
const GATE: u32 = 72;
const NOTES: [(u8, u8); 3] = [(36, 100), (37, 83), (42, 64)];
const USAGE: &str = "Usage: loop-tide STEPS KICK RIM HAT BPM OUT.mid";

fn parse(args: &[String]) -> Result<(usize, [usize; 3], u32), String> {
    if args.len() != 6 {
        return Err(USAGE.into());
    }
    let names = ["steps", "kick", "rim", "hat", "BPM"];
    let mut n = [0; 5];
    for (i, s) in args[..5].iter().enumerate() {
        n[i] = s.parse::<usize>().map_err(|_| format!("invalid {}", names[i]))?;
    }
    let hits = [n[1], n[2], n[3]];
    if !(1..=64).contains(&n[0]) || hits.iter().any(|&h| h > n[0]) {
        return Err("steps must be 1–64 and hits must be between 0 and steps".into());
    }
    if !(30..=300).contains(&n[4]) {
        return Err("BPM must be 30–300".into());
    }
    Ok((n[0], hits, n[4] as u32))
}

fn grid(steps: usize, hits: usize) -> Vec<bool> {
    let mut row = vec![false; steps];
    for i in 0..hits {
        row[i * steps / hits] = true;
    }
    row
}

fn vlq(mut n: u32, out: &mut Vec<u8>) {
    let mut bytes = [0u8; 4];
    let mut i = 3;
    bytes[i] = (n & 127) as u8;
    n >>= 7;
    while n > 0 {
        i -= 1;
        bytes[i] = (n & 127) as u8 | 128;
        n >>= 7;
    }
    out.extend_from_slice(&bytes[i..]);
}

fn midi(rows: &[Vec<bool>; 3], bpm: u32) -> Vec<u8> {
    let usec = (60_000_000 + bpm / 2) / bpm;
    let mut track = vec![0, 0xff, 0x51, 3];
    track.extend_from_slice(&usec.to_be_bytes()[1..]);
    let mut events = Vec::new();
    for (row, (note, velocity)) in rows.iter().zip(NOTES) {
        for (i, &hit) in row.iter().enumerate() {
            if hit {
                let t = i as u32 * STEP;
                events.push((t, 0x99, note, velocity));
                events.push((t + GATE, 0x89, note, 0));
            }
        }
    }
    events.sort_unstable();
    let mut last = 0;
    for (t, status, note, velocity) in events {
        vlq(t - last, &mut track);
        track.extend_from_slice(&[status, note, velocity]);
        last = t;
    }
    vlq(rows[0].len() as u32 * STEP - last, &mut track);
    track.extend_from_slice(&[0xff, 0x2f, 0]);
    let mut file = b"MThd\0\0\0\x06\0\0\0\x01\x01\xe0MTrk".to_vec();
    file.extend_from_slice(&(track.len() as u32).to_be_bytes());
    file.extend(track);
    file
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().skip(1).collect();
    if args == ["--help"] {
        println!("{USAGE}");
        return Ok(());
    }
    let (steps, hits, bpm) = parse(&args)?;
    let rows = hits.map(|h| grid(steps, h));
    let path = Path::new(&args[5]);
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    file.write_all(&midi(&rows, bpm))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    for (name, row) in ["KICK", "RIM ", "HAT "].iter().zip(rows) {
        let pattern: String = row.iter().map(|h| if *h { 'x' } else { '.' }).collect();
        println!("{name}  {pattern}");
    }
    println!("{} steps at {} BPM → {}", steps, bpm, path.display());
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("loop-tide: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_valid_grids_are_balanced_with_exact_counts() {
        for steps in 1..=64 {
            for hits in 0..=steps {
                let p: Vec<_> = grid(steps, hits).into_iter().enumerate()
                    .filter_map(|(i, h)| h.then_some(i)).collect();
                assert_eq!(p.len(), hits);
                if hits > 0 {
                    let gaps: Vec<_> = (0..hits).map(|i|
                        (p[(i + 1) % hits] + steps - p[i] - 1) % steps + 1).collect();
                    assert!(gaps.iter().max().unwrap() - gaps.iter().min().unwrap() <= 1);
                    assert_eq!(gaps.iter().sum::<usize>(), steps);
                }
            }
        }
    }

    #[test]
    fn invalid_grid_and_tempo_are_rejected() {
        for args in [["0", "0", "0", "0", "90", "x"],
                     ["16", "17", "0", "0", "90", "x"],
                     ["16", "1", "0", "0", "301", "x"]] {
            assert!(parse(&args.map(String::from)).is_err());
        }
    }

    #[test]
    fn midi_has_correct_tempo_and_exact_boundary() {
        let data = midi(&[grid(16, 1), grid(16, 0), grid(16, 0)], 96);
        assert_eq!(&data[..18], b"MThd\0\0\0\x06\0\0\0\x01\x01\xe0MTrk");
        assert_eq!(u32::from_be_bytes(data[18..22].try_into().unwrap()) as usize, data.len() - 22);
        assert_eq!(&data[22..], &[0,255,81,3,9,137,104,0,153,36,100,72,137,36,0,142,56,255,47,0]);
    }

    #[test]
    fn muted_pattern_has_a_length_even_without_notes() {
        let data = midi(&[grid(64, 0), grid(64, 0), grid(64, 0)], 120);
        assert_eq!(&data[29..], &[188, 0, 255, 47, 0]);
    }
}
