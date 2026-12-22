"""Draw the pictures in docs/img. The chart reads docs/bench.csv, so re-run this after a benchmark."""
import csv
from collections import defaultdict
from html import escape
from pathlib import Path
from statistics import median

ROOT = Path(__file__).parent.parent
INK, PAPER, CORAL, SLATE, LINE = "#15171C", "#F5F1E8", "#FF5A36", "#5B606B", "#D8D1C2"
SANS = "font-family=\"'Segoe UI',system-ui,-apple-system,Helvetica,Arial,sans-serif\""
MONO = "font-family=\"ui-monospace,'Cascadia Mono',Consolas,Menlo,monospace\""


def text(x, y, s, size=22, fill=INK, weight=400, anchor="start", font=SANS):
    return (f'<text x="{x}" y="{y}" font-size="{size}" fill="{fill}" font-weight="{weight}" '
            f'text-anchor="{anchor}" {font}>{escape(s)}</text>')


def rect(x, y, w, h, fill, r=0, stroke=None, dash=None):
    line = f' stroke="{stroke}" stroke-width="2"' if stroke else ""
    line += f' stroke-dasharray="{dash}"' if dash else ""
    return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" fill="{fill}"{line}/>'


def arrow(points, colour=INK):
    d = "M" + " L".join(f"{x} {y}" for x, y in points)
    (x0, y0), (x, y) = points[-2:]
    head = {(1, 0): f"M{x-11} {y-7} L{x} {y} L{x-11} {y+7}", (-1, 0): f"M{x+11} {y-7} L{x} {y} L{x+11} {y+7}",
            (0, 1): f"M{x-7} {y-11} L{x} {y} L{x+7} {y-11}"}[((x > x0) - (x < x0), (y > y0) - (y < y0))]
    return (f'<path d="{d}" fill="none" stroke="{colour}" stroke-width="2.5"/>'
            f'<path d="{head}" fill="none" stroke="{colour}" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"/>')


def save(name, w, h, label, parts, background=PAPER):
    body = "\n".join([rect(0, 0, w, h, background, 20), *parts])
    svg = (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" role="img" '
           f'aria-label="{escape(label, quote=True)}">\n{body}\n</svg>\n')
    (ROOT / "docs/img" / name).write_text(svg, encoding="utf8", newline="\n")


def icon(x, y, s):
    """The app icon, matching tools/icon.py."""
    k = s / 1024
    return (f'<g transform="translate({x} {y}) scale({k})">' + rect(0, 0, 1024, 1024, CORAL, 210)
            + rect(282, 104, 460, 816, INK, 92) + rect(330, 160, 364, 704, PAPER, 48)
            + f'<path d="M436 372 V652 L652 512 Z" fill="{CORAL}"/></g>')


def hero():
    p = [text(80, 190, "RunAPK", 104, PAPER, 700),
         text(84, 250, "Android apps on your computer,", 32, "#C9C4B8"),
         text(84, 294, "opened from their own icon.", 32, "#C9C4B8"),
         rect(84, 342, 420, 62, "#23262E", 10), text(108, 382, "$", 24, CORAL, 700, font=MONO),
         text(136, 382, "runapk open instagram", 24, PAPER, font=MONO)]
    # A desktop with icons, and the phone window it opens.
    p += [rect(640, 78, 480, 344, "#23262E", 16), rect(640, 390, 480, 32, "#2E323C", 0)]
    p += [rect(664 + i * 34, 397, 18, 18, "#454A57", 4) for i in range(4)]
    p += [rect(672, 108 + i * 88, 56, 56, "#343945", 13) for i in (0, 2)] + [icon(672, 196, 56)]
    p += [f'<path d="M744 224 H842" stroke="{CORAL}" stroke-width="3" stroke-dasharray="3 9" stroke-linecap="round"/>']
    p += [rect(860, 44, 196, 412, PAPER, 22), rect(860, 44, 196, 34, "#E4DDCD", 22), rect(860, 62, 196, 16, "#E4DDCD")]
    p += [f'<circle cx="{1036 - i * 18}" cy="61" r="5" fill="{SLATE}"/>' for i in range(3)]
    p += [rect(878, 94, 96, 12, INK, 6), rect(878, 122, 160, 160, CORAL, 12), f'<path d="M936 172 V232 L984 202 Z" fill="{PAPER}"/>']
    p += [rect(878, 296, 120, 10, SLATE, 5), rect(878, 314, 76, 10, LINE, 5), rect(878, 342, 160, 78, "#E4DDCD", 12)]
    p += [rect(928, 436, 60, 5, INK, 3)]
    save("hero.svg", 1200, 500, "RunAPK: Android apps on your computer, opened from their own icon", p, INK)


def boot_chart():
    runs = defaultdict(list)
    for row in csv.DictReader((ROOT / "docs/bench.csv").open()):
        runs[row["computer"], row["kind"]].append(int(row["ms"]) / 1000)
    rows = [("warm", "Wake from sleep", "every normal day"), ("cold", "Full restart", "after changing settings"),
            ("first", "Very first start", "Android sets itself up, once")]
    computers = [("mac", "Mac mini M4", CORAL), ("windows", "Windows 11 PC", "#6E7480")]
    left, right, top, step = 380, 1060, 142, 112
    limit = 10 * -(-max(map(max, runs.values())) // 10)
    scale = (right - left) / limit
    bottom = top + step * len(rows) - 14
    p = [text(60, 66, "Seconds until Android is ready", 30, INK, 700)]
    for i, (_, name, colour) in enumerate(computers):
        p += [rect(720 + i * 180, 50, 18, 18, colour, 4), text(746 + i * 180, 66, name, 18, INK)]
    for s in range(0, int(limit) + 1, 10):
        x = left + s * scale
        p += [f'<path d="M{x:.0f} {top - 16} V{bottom}" stroke="{LINE}" stroke-width="1.5"/>',
              text(f"{x:.0f}", bottom + 28, str(s), 18, SLATE, anchor="middle")]
    for i, (kind, name, note) in enumerate(rows):
        y = top + i * step
        p += [text(60, y + 34, name, 24, INK, 600), text(60, y + 62, note, 18, SLATE)]
        for j, (computer, _, colour) in enumerate(computers):
            v, by = runs[computer, kind], y + j * 40
            end, hi = left + median(v) * scale, left + max(v) * scale
            p += [f'<path d="M{left} {by} H{end - 4:.1f} Q{end:.1f} {by} {end:.1f} {by + 4} V{by + 32} Q{end:.1f} {by + 36} {end - 4:.1f} {by + 36} H{left} Z" fill="{colour}"/>',
                  f'<path d="M{end:.1f} {by + 18} H{hi:.1f} M{hi:.1f} {by + 12} V{by + 24}" stroke="{INK}" stroke-width="2"/>',
                  text(f"{hi + 12:.0f}", by + 26, f"{median(v):.1f} s", 22, INK, 700)]
    p += [text(60, bottom + 72, "Bar: the middle run. Thin line: up to the slowest run. Android 15, 4 cores, 3 GB of memory, no window.", 18, SLATE)]
    label = "; ".join(f"{name}: " + ", ".join(f"{n} {median(runs[c, k]):.1f}" for k, n, _ in rows) for c, name, _ in computers)
    save("boot.svg", 1200, bottom + 100, "Seconds until Android is ready. " + label, p)


def parts():
    def box(x, y, w, h, title, lines, fill="#FFFFFF", ink=INK, sub=SLATE):
        return [rect(x, y, w, h, fill, 12, INK), text(x + 22, y + 40, title, 24, ink, 700)] + [
            text(x + 22, y + 70 + i * 27, s, 18, sub) for i, s in enumerate(lines)]

    p = [text(60, 66, "What runs, and who made it", 30, INK, 700),
         rect(560, 104, 580, 400, "none", 16, SLATE, "7 7"),
         text(584, 138, "Google's Android SDK, installed by you", 18, SLATE, 600)]
    p += box(60, 160, 170, 118, "Your icon", ["or a terminal"])
    p += box(300, 160, 200, 118, "runapk", ["a 0.3 MB program,", "gone once it's done"], CORAL, INK, INK)
    p += box(590, 160, 230, 118, "emulator", ["the virtual phone", "and its window"])
    p += box(590, 340, 230, 118, "adb", ["installs and opens", "apps on the phone"])
    p += box(890, 160, 226, 298, "Android 15", ["with the Play Store"], INK, PAPER, "#C9C4B8")
    p += [rect(912, 262, 182, 48, "#2E323C", 10), text(930, 293, "Instagram", 19, PAPER),
          rect(912, 320, 182, 48, "#2E323C", 10), text(930, 351, "your other apps", 19, PAPER)]
    p += box(60, 340, 440, 118, ".runapk, in your home folder", ["settings.ini: memory, cores, screen size", "avd: the phone's storage and saved state"], "#E9E2D2")
    p += [arrow([(230, 219), (300, 219)]), arrow([(500, 219), (590, 219)]), arrow([(820, 219), (890, 219)]),
          arrow([(500, 250), (545, 250), (545, 399), (590, 399)]), arrow([(820, 399), (890, 399)]), arrow([(400, 278), (400, 340)])]
    save("parts.svg", 1200, 540, "Your icon starts runapk, which starts Google's emulator and uses adb to open apps in Android. Settings and phone storage live in the .runapk folder.", p)


def open_flow():
    p = [text(60, 66, "What happens when you open an app", 30, INK, 700)]

    def step(x, y, w, a, b="", fill="#FFFFFF", ink=INK):
        return [rect(x, y, w, 76, fill, 12, INK), text(x + w / 2, y + (34 if b else 46), a, 21, ink, 600, "middle"),
                *([text(x + w / 2, y + 59, b, 17, SLATE if ink == INK else "#C9C4B8", anchor="middle")] if b else [])]

    p += step(60, 196, 180, "Click the icon") + step(300, 196, 190, "Phone awake?")
    p += step(580, 110, 270, "Wake it", "about 5 s from its saved state") + step(580, 282, 270, "Use it as it is", "about half a second")
    p += step(930, 110, 210, "Installed", "the app opens", INK, PAPER) + step(930, 282, 210, "Not installed", "its Play Store page opens", INK, PAPER)
    p += [arrow([(240, 234), (300, 234)]), arrow([(490, 234), (530, 234), (530, 148), (580, 148)]),
          arrow([(490, 234), (530, 234), (530, 320), (580, 320)]), text(520, 140, "no", 18, SLATE, 600, "end"), text(520, 340, "yes", 18, SLATE, 600, "end")]
    p += [f'<path d="M850 148 H890 V320 M850 320 H890" fill="none" stroke="{INK}" stroke-width="2.5"/>',
          arrow([(890, 148), (930, 148)]), arrow([(890, 320), (930, 320)])]
    save("open.svg", 1200, 410, "Opening an app wakes the phone if it is asleep, then opens the app or its Play Store page", p)


hero(), boot_chart(), parts(), open_flow()
