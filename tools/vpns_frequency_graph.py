import math
import csv

FREQUENCIES = [333.0, 400.0]
SAMPLE_RATE = 3996.0
SECONDS = 0.03
WIDTH = 1100
HEIGHT = 600

samples = []
count = int(SAMPLE_RATE * SECONDS)

for freq in FREQUENCIES:
    values = []
    for i in range(count):
        t = i / SAMPLE_RATE
        values.append(math.sin(2.0 * math.pi * freq * t))
    samples.append((freq, values))

with open("vpns_frequencies.csv", "w", newline="") as f:
    writer = csv.writer(f)
    writer.writerow(["time_s", "333Hz", "400Hz"])

    for i in range(count):
        t = i / SAMPLE_RATE
        writer.writerow([
            f"{t:.9f}",
            f"{samples[0][1][i]:.9f}",
            f"{samples[1][1][i]:.9f}"
        ])

left = 80
right = WIDTH - 40
top = 80
bottom = HEIGHT - 80

plot_w = right - left
plot_h = bottom - top

def x_for(i):
    return left + i * plot_w / (count - 1)

def y_for(v):
    return top + (1.0 - (v + 1.0) / 2.0) * plot_h

def path(values):
    parts = []
    for i, value in enumerate(values):
        command = "M" if i == 0 else "L"
        parts.append(f"{command} {x_for(i):.2f} {y_for(value):.2f}")
    return " ".join(parts)

svg = []

svg.append(
    f'<svg xmlns="http://www.w3.org/2000/svg" '
    f'width="{WIDTH}" height="{HEIGHT}" '
    f'viewBox="0 0 {WIDTH} {HEIGHT}">'
)

svg.append('<rect width="100%" height="100%" fill="white"/>')

svg.append(
    '<text x="80" y="40" font-family="sans-serif" '
    'font-size="26">VPNS REAL — fréquences de référence</text>'
)

svg.append(
    '<text x="80" y="65" font-family="sans-serif" '
    'font-size="15">333 Hz et 400 Hz — signal sinusoïdal de test</text>'
)

# grille horizontale
for value in [-1.0, -0.5, 0.0, 0.5, 1.0]:
    y = y_for(value)

    svg.append(
        f'<line x1="{left}" y1="{y:.2f}" '
        f'x2="{right}" y2="{y:.2f}" '
        'stroke="#cccccc" stroke-width="1"/>'
    )

    svg.append(
        f'<text x="25" y="{y + 5:.2f}" '
        'font-family="sans-serif" font-size="14">'
        f'{value:.1f}</text>'
    )

# axes
svg.append(
    f'<line x1="{left}" y1="{top}" x2="{left}" y2="{bottom}" '
    'stroke="black" stroke-width="2"/>'
)

svg.append(
    f'<line x1="{left}" y1="{bottom}" x2="{right}" y2="{bottom}" '
    'stroke="black" stroke-width="2"/>'
)

# tracés
svg.append(
    f'<path d="{path(samples[0][1])}" '
    'fill="none" stroke="#1565c0" stroke-width="2"/>'
)

svg.append(
    f'<path d="{path(samples[1][1])}" '
    'fill="none" stroke="#d84315" stroke-width="2"/>'
)

# légende
svg.append(
    '<text x="850" y="90" font-family="sans-serif" '
    'font-size="17" fill="#1565c0">333 Hz</text>'
)

svg.append(
    '<text x="850" y="120" font-family="sans-serif" '
    'font-size="17" fill="#d84315">400 Hz</text>'
)

svg.append(
    f'<text x="{WIDTH // 2}" y="{HEIGHT - 25}" '
    'font-family="sans-serif" font-size="15" text-anchor="middle">'
    'Temps (s)</text>'
)

svg.append(
    '<text x="18" y="300" font-family="sans-serif" '
    'font-size="15" transform="rotate(-90 18 300)">Amplitude</text>'
)

svg.append('</svg>')

with open("vpns_frequencies.svg", "w", encoding="utf-8") as f:
    f.write("\n".join(svg))

print("Graphique créé : vpns_frequencies.svg")
print("Données créées   : vpns_frequencies.csv")
print("Fréquences       : 333 Hz / 400 Hz")
