"""Read the booster SPEED (km/h) and ALTITUDE (km) overlay from an official
SpaceX webcast (review 10 R10-3, C76/C87).

Usage: tools/.venv/bin/python -I tools/webcast_telemetry.py VIDEO.mp4 START_S END_S STEP_S T_OFFSET_S OUT.json

For each sampled frame (1920x1080 broadcast overlay, Flight 7 layout) the
two numbers on the left telemetry block are cropped (speed: x 360-470,
y 910-950; altitude: x 360-470, y 945-985), upscaled 3x, inverted and read
by tesseract (single line, digits only). Mission time = video time +
T_OFFSET_S. Resolution: 1 km/h (0.28 m/s) and 1 km. Readings that are not
integers are stored as null. The video stays outside the repository.
"""
import json
import subprocess
import sys
import tempfile


def read(path, t, y, tmp):
    png = f"{tmp}/c.png"
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-ss", f"{t:.3f}", "-i", path, "-frames:v", "1",
                    "-vf", f"crop=110:40:360:{y},scale=330:120,format=gray,negate", png], check=True)
    out = subprocess.run(["tesseract", png, "-", "--psm", "7", "-c", "tessedit_char_whitelist=0123456789"],
                         capture_output=True, text=True).stdout.strip()
    return int(out) if out.isdigit() else None


def main(video, start, end, step, offset, out):
    rows = []
    with tempfile.TemporaryDirectory() as tmp:
        t = start
        while t <= end + 1e-9:
            rows.append({"t_video": round(t, 3), "T": round(t + offset, 3),
                         "speed_kmh": read(video, t, 910, tmp), "altitude_km": read(video, t, 945, tmp)})
            t += step
    json.dump({"video": video.split("/")[-1], "rows": rows}, open(out, "w"), indent=0)


if __name__ == "__main__":
    a = sys.argv[1:]
    main(a[0], float(a[1]), float(a[2]), float(a[3]), float(a[4]), a[5])
