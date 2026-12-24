//! The short, soft sound of an alarm, made anew at every start instead of a file in the program.

const RATE: u32 = 44_100;
/// When each note begins and its frequency: three wooden bars, going up.
const NOTES: [(f32, f32); 3] = [(0.0, 659.3), (0.17, 880.0), (0.34, 1318.5)];
const SECONDS: f32 = 1.3;
const LOUDNESS: f32 = 0.2;

fn sample(time: f32) -> f32 {
    let notes = NOTES.iter().map(|&(begin, frequency)| {
        let time = time - begin;
        if time < 0.0 {
            return 0.0;
        }
        let wave = |times: f32| (std::f32::consts::TAU * frequency * times * time).sin();
        // A sudden start would crackle
        let attack = (time / 0.006).min(1.0);
        attack * ((-6.0 * time).exp() * wave(1.0) + 0.3 * (-22.0 * time).exp() * wave(4.0))
    });
    // Nor may the end be cut off
    let fade = ((SECONDS - time) / 0.1).clamp(0.0, 1.0);
    LOUDNESS * fade * notes.sum::<f32>()
}

/// A WAV file with one channel of 16 bits.
pub fn wave() -> Vec<u8> {
    let count = (SECONDS * RATE as f32) as u32;
    let size = count * 2;
    let mut file = Vec::with_capacity(44 + size as usize);
    file.extend(b"RIFF");
    file.extend((36 + size).to_le_bytes());
    file.extend(b"WAVEfmt ");
    file.extend(16u32.to_le_bytes());
    file.extend([1u16, 1].map(u16::to_le_bytes).concat());
    file.extend([RATE, RATE * 2].map(u32::to_le_bytes).concat());
    file.extend([2u16, 16].map(u16::to_le_bytes).concat());
    file.extend(b"data");
    file.extend(size.to_le_bytes());
    for i in 0..count {
        let value = sample(i as f32 / RATE as f32).clamp(-1.0, 1.0);
        file.extend(((value * f32::from(i16::MAX)) as i16).to_le_bytes());
    }
    file
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_is_as_long_as_it_says_and_never_too_loud() {
        let file = wave();
        let said = u32::from_le_bytes(file[40..44].try_into().unwrap());
        assert_eq!(file.len(), 44 + said as usize);
        let loudest = (0..RATE).map(|i| sample(i as f32 / RATE as f32).abs());
        let loudest = loudest.fold(0.0, f32::max);
        assert!((0.1..0.5).contains(&loudest), "{loudest}");
    }
}
