"""Makes the default bells: a struck ship's bell, synthesised, so the
sounds are the project's own. Standard library only.

    docker run --rm -v "$PWD:/work" -w /work python:3.12-slim python tools/make_bells.py

Ship's bells are struck in pairs. One stroke ahead of a cap, a pair
when it is reached, two pairs for a commitment — and eight bells, the
end of the watch, for bedtime.
"""
import math
import struct
import wave
from pathlib import Path

RATE = 22050
OUT = Path("app/src-tauri/sounds")
# partials of a bell: (ratio to the strike note, loudness, seconds to fade)
PARTIALS = [(0.5, 0.25, 1.6), (1.0, 1.0, 1.1), (1.19, 0.6, 0.9), (1.5, 0.45, 0.7),
            (2.0, 0.5, 0.55), (2.51, 0.3, 0.4), (3.01, 0.2, 0.3), (4.1, 0.12, 0.2)]


def stroke(note: float, seconds: float = 1.8) -> list[float]:
    out = []
    for i in range(int(seconds * RATE)):
        t = i / RATE
        attack = min(1.0, t / 0.004)
        out.append(attack * sum(
            loud * math.exp(-t / fade) * math.sin(2 * math.pi * note * ratio * t)
            for ratio, loud, fade in PARTIALS))
    return out


def bells(note: float, strokes: int) -> list[float]:
    """Strokes in pairs: close within a pair, a breath between pairs."""
    one = stroke(note)
    starts, at = [], 0.0
    for n in range(strokes):
        starts.append(at)
        at += 0.42 if n % 2 == 0 else 0.95
    total = [0.0] * (int(starts[-1] * RATE) + len(one))
    for start in starts:
        offset = int(start * RATE)
        for i, v in enumerate(one):
            total[offset + i] += v
    return total


def save(name: str, samples: list[float]) -> None:
    peak = max(abs(s) for s in samples)
    with wave.open(str(OUT / f"{name}.wav"), "wb") as f:
        f.setnchannels(1)
        f.setsampwidth(2)
        f.setframerate(RATE)
        f.writeframes(b"".join(struct.pack("<h", int(s / peak * 0.7 * 32767)) for s in samples))


OUT.mkdir(parents=True, exist_ok=True)
save("cap_ahead", bells(880.0, 1))
save("cap_reached", bells(880.0, 2))
save("commitment", bells(698.5, 4))
save("bedtime_ahead", bells(523.3, 1))
save("bedtime", bells(523.3, 8))
