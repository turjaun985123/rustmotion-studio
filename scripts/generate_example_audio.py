#!/usr/bin/env python3
"""Generate the fox-dialogue example audio + badge image.

Everything here is procedurally generated placeholder audio: a soft
arpeggio music bed and voice-LIKE pitched buzzes with syllable
envelopes standing in for dialogue. It is NOT voice acting and NOT
TTS; it exists so the audio timeline, mixing, and MP4 export can be
proven end to end. Real projects drop in recorded/TTS WAVs instead.

Deterministic: no randomness, fixed sample rate 22050 Hz mono
(the mixer resamples to 48 kHz stereo, which this also exercises).

Usage: python3 scripts/generate_example_audio.py
Writes into projects/examples/fox-dialogue/{audio,assets}/.
"""

import math
import struct
import wave
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EXAMPLE = ROOT / "projects" / "examples" / "fox-dialogue"
RATE = 22050


def write_wav(path: Path, samples: list[float]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    frames = b"".join(
        struct.pack("<h", max(-32767, min(32767, int(s * 32767)))) for s in samples
    )
    with wave.open(str(path), "wb") as wav:
        wav.setnchannels(1)
        wav.setsampwidth(2)
        wav.setframerate(RATE)
        wav.writeframes(frames)
    print(f"wrote {path} ({len(samples) / RATE:.2f}s)")


def envelope(t: float, duration: float, attack: float = 0.03, release: float = 0.08) -> float:
    if t < attack:
        return t / attack
    if t > duration - release:
        return max(0.0, (duration - t) / release)
    return 1.0


def music(duration: float = 12.0) -> list[float]:
    """Gentle C-major arpeggio over a soft pad."""
    notes = [261.63, 329.63, 392.00, 523.25, 392.00, 329.63]  # C E G C' G E
    samples = []
    for i in range(int(duration * RATE)):
        t = i / RATE
        step = int(t * 2) % len(notes)  # eighth notes at 120bpm-ish
        step_t = t * 2 - int(t * 2)
        freq = notes[step]
        pluck = math.sin(2 * math.pi * freq * t) * math.exp(-3.0 * step_t)
        pluck += 0.4 * math.sin(4 * math.pi * freq * t) * math.exp(-5.0 * step_t)
        pad = 0.25 * math.sin(2 * math.pi * 130.81 * t)  # C3
        pad += 0.18 * math.sin(2 * math.pi * 196.00 * t)  # G3
        samples.append((0.45 * pluck + pad) * envelope(t, duration, 0.4, 0.8))
    return samples


def voice_placeholder(duration: float, base_hz: float, syllables: int) -> list[float]:
    """Voice-like pitched buzz: fundamental + formant-ish harmonics,
    chopped into syllable envelopes with a falling pitch contour.
    Clearly a placeholder tone, not speech."""
    samples = []
    for i in range(int(duration * RATE)):
        t = i / RATE
        progress = t / duration
        freq = base_hz * (1.12 - 0.24 * progress)  # falling contour
        phase = 2 * math.pi * freq * t
        tone = (
            math.sin(phase)
            + 0.55 * math.sin(2 * phase)
            + 0.30 * math.sin(3 * phase + 0.6)
            + 0.16 * math.sin(5 * phase)
        )
        syllable_t = (t * syllables / duration) % 1.0
        syllable_env = math.sin(math.pi * min(syllable_t * 1.15, 1.0)) ** 1.5
        samples.append(0.42 * tone * syllable_env * envelope(t, duration))
    return samples


def badge_png(path: Path, size: int = 128) -> None:
    """Orange disc with a lighter ring on transparency (image layer)."""
    rows = []
    center = size / 2
    for y in range(size):
        row = bytearray([0])  # PNG filter: none
        for x in range(size):
            dist = math.hypot(x - center, y - center) / center
            if dist > 0.96:
                row += bytes([0, 0, 0, 0])
            elif dist > 0.82:
                row += bytes([255, 210, 64, 255])  # gold ring
            else:
                shade = int(235 - 70 * dist)
                row += bytes([shade, int(shade * 0.45), 30, 255])
        rows.append(bytes(row))
    raw = b"".join(rows)

    def chunk(tag: bytes, data: bytes) -> bytes:
        return (
            struct.pack(">I", len(data))
            + tag
            + data
            + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
        )

    png = (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(raw))
        + chunk(b"IEND", b"")
    )
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png)
    print(f"wrote {path}")


def main() -> None:
    audio = EXAMPLE / "audio"
    write_wav(audio / "music.wav", music(12.0))
    # Dialogue placeholder lines; durations match project.ron.
    write_wav(audio / "line1.wav", voice_placeholder(2.6, 210.0, 9))
    write_wav(audio / "line2.wav", voice_placeholder(2.6, 185.0, 10))
    write_wav(audio / "line3.wav", voice_placeholder(2.4, 230.0, 8))
    write_wav(audio / "line4.wav", voice_placeholder(2.0, 200.0, 7))
    badge_png(EXAMPLE / "assets" / "badge.png")


if __name__ == "__main__":
    main()
