//! One sequencer feeds one Godot player. The only song data are the six
//! Standard MIDI files. Embedding them also works in exported games.
use std::sync::Arc;

use godot::classes::audio_stream_generator::AudioStreamGeneratorMixRate;
use godot::classes::{AudioStreamGenerator, AudioStreamGeneratorPlayback, AudioStreamPlayer};
use godot::prelude::*;
use rustysynth::{MidiFile, MidiFileSequencer, SoundFont, Synthesizer, SynthesizerSettings};

const RATE: i32 = 44100;
const BLOCK: usize = 512;
const BANK: &[u8] = include_bytes!("../../../music/midi/GeneralUser-subset.sf2");

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cue {
    Title,
    Riders,
    Surface,
    Crypt,
    Ashes,
    Bronze,
}

impl Cue {
    fn source(self) -> (&'static str, &'static [u8]) {
        match self {
            Self::Title => (
                "mus_title.mid",
                include_bytes!("../../../music/midi/mus_title.mid"),
            ),
            Self::Riders => (
                "mus_riders.mid",
                include_bytes!("../../../music/midi/mus_riders.mid"),
            ),
            Self::Surface => (
                "mus_surface.mid",
                include_bytes!("../../../music/midi/mus_surface.mid"),
            ),
            Self::Crypt => (
                "mus_crypt.mid",
                include_bytes!("../../../music/midi/mus_crypt.mid"),
            ),
            Self::Ashes => (
                "mus_ashes.mid",
                include_bytes!("../../../music/midi/mus_ashes.mid"),
            ),
            Self::Bronze => (
                "mus_bronze.mid",
                include_bytes!("../../../music/midi/mus_bronze.mid"),
            ),
        }
    }

    fn volume_db(self) -> f32 {
        match self {
            Self::Title | Self::Bronze => 4.0,
            Self::Riders => -2.0,
            Self::Surface | Self::Crypt => 2.0,
            Self::Ashes => -3.0,
        }
    }

    fn start(self, seq: &mut MidiFileSequencer) {
        let song = MidiFile::new(&mut self.source().1).expect("invalid bundled MIDI");
        seq.play(&Arc::new(song), self != Self::Bronze);
    }
}

fn sequencer() -> MidiFileSequencer {
    let bank = SoundFont::new(&mut &BANK[..]).expect("invalid GM instrument bank");
    let mut settings = SynthesizerSettings::new(RATE);
    settings.maximum_polyphony = 128;
    settings.enable_reverb_and_chorus = false;
    let synth = Synthesizer::new(&Arc::new(bank), &settings).expect("invalid MIDI settings");
    MidiFileSequencer::new(synth)
}

pub struct Music {
    pub player: Gd<AudioStreamPlayer>,
    seq: MidiFileSequencer,
    current: Option<Cue>,
    output: Option<Gd<AudioStreamGeneratorPlayback>>,
    block: PackedVector2Array,
}

impl Music {
    pub fn new() -> Self {
        let mut player = AudioStreamPlayer::new_alloc();
        player.set_bus("Music");
        player.set_max_polyphony(1);
        let mut block = PackedVector2Array::new();
        block.resize(BLOCK);
        Self {
            player,
            seq: sequencer(),
            current: None,
            output: None,
            block,
        }
    }

    pub fn select(&mut self, next: Option<Cue>) {
        if self.current == next {
            return;
        }
        // Drop queued audio as well as held notes before changing songs.
        if let Some(mut output) = self.output.take() {
            output.stop();
        }
        self.player.stop();
        self.seq.stop();
        self.current = next;
        let Some(cue) = next else { return };
        cue.start(&mut self.seq);
        let mut stream = AudioStreamGenerator::new_gd();
        stream.set_name(cue.source().0);
        stream.set_mix_rate_mode(AudioStreamGeneratorMixRate::CUSTOM);
        stream.set_mix_rate(RATE as f32);
        stream.set_buffer_length(0.18);
        self.player.set_stream(&stream);
        self.player.set_volume_db(cue.volume_db());
        self.player.play();
        self.output = self.player.get_stream_playback().map(|p| p.cast());
        self.fill();
    }

    fn fill(&mut self) {
        let Some(output) = &mut self.output else {
            return;
        };
        let mut left = [0.0; BLOCK];
        let mut right = [0.0; BLOCK];
        for _ in 0..output.get_frames_available() as usize / BLOCK {
            self.seq.render(&mut left, &mut right);
            for (i, sample) in self.block.as_mut_slice().iter_mut().enumerate() {
                *sample = Vector2::new(left[i], right[i]);
            }
            output.push_buffer(&self.block);
        }
    }

    pub fn tick(&mut self, theme: Option<Cue>) {
        self.fill();
        // Let the last notes release and drain the generator before returning.
        if self.current == Some(Cue::Bronze)
            && self.seq.end_of_sequence()
            && self
                .seq
                .get_midi_file()
                .is_some_and(|song| self.seq.get_position() >= song.get_length() + 1.0)
        {
            self.select(theme);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_score_plays_and_only_victory_ends() {
        let mut seq = sequencer();
        let mut left = [0.0; BLOCK];
        let mut right = [0.0; BLOCK];
        for cue in [
            Cue::Title,
            Cue::Riders,
            Cue::Surface,
            Cue::Crypt,
            Cue::Ashes,
            Cue::Bronze,
        ] {
            cue.start(&mut seq);
            let seconds = seq.get_midi_file().unwrap().get_length();
            assert!(seconds > 90.0);
            let mut peak = 0.0f32;
            for _ in 0..((seconds + 1.5) * RATE as f64) as usize / BLOCK {
                seq.render(&mut left, &mut right);
                for s in left.iter().chain(&right) {
                    assert!(s.is_finite());
                    peak = peak.max(s.abs());
                }
            }
            println!("{cue:?} {seconds:.2} seconds, peak {peak:.4}");
            assert!(peak > 0.01, "{cue:?} is silent");
            assert!(
                peak * 10_f32.powf(cue.volume_db() / 20.0) < 1.0,
                "{cue:?} clips"
            );
            assert_eq!(seq.end_of_sequence(), cue == Cue::Bronze);
            if cue != Cue::Bronze {
                assert!(seq.get_position() < 2.0);
            }
        }
    }
}
