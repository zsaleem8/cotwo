"""Rebuild assets/earth.bin from the bundled Natural Earth land polygons."""

import json
import math
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
WIDTH, HEIGHT = 720, 360
WATER, LAND, DESERT, FOREST, ICE = range(5)

# Sketches of major biomes in east longitude and north latitude. Land polygons
# clip each sketch to the coastline. Points between sketches use open land.
DESERTS = [
    [(-17,15), (-15,27), (0,34), (10,31), (35,32), (46,35), (62,26),
     (74,29), (70,23), (54,12), (34,15), (14,17), (9,15)],
    [(11,-15), (22,-19), (25,-28), (17,-31)],
    [(114,-21), (123,-18), (135,-21), (142,-28), (133,-32), (117,-30)],
    [(-80,-12), (-68,-19), (-70,-32), (-75,-30)],
    [(-118,37), (-111,37), (-103,31), (-104,23), (-115,25)],
    [(51,44), (63,46), (69,40), (65,36), (54,36)],
    [(76,40), (88,42), (105,46), (117,43), (103,38), (80,36)],
]
FORESTS = [
    [(-80,6), (-58,8), (-48,0), (-51,-10), (-63,-15), (-74,-10)],
    [(-53,-16), (-40,-12), (-49,-27), (-55,-27)],
    [(-96,19), (-76,11), (-77,6), (-92,12)],
    [(-95,31), (-83,28), (-71,42), (-82,48), (-94,45)],
    [(-164,65), (-140,68), (-109,62), (-74,55), (-60,55), (-53,45),
     (-85,47), (-102,54), (-123,50), (-123,39), (-131,51)],
    [(-15,10), (5,7), (17,8), (31,4), (28,-5), (14,-6), (9,2), (-14,5)],
    [(8,58), (34,52), (63,56), (89,50), (118,52), (138,44), (165,61),
     (162,67), (74,67), (24,67)],
    [(92,26), (110,31), (124,31), (142,44), (147,36), (121,14), (157,1),
     (154,-11), (110,-9), (96,5)],
    [(143,-15), (151,-23), (154,-32), (149,-38), (151,-42), (144,-43),
     (145,-36), (150,-28)],
    [(-8,49), (1,44), (14,48), (19,44), (28,47), (27,51), (15,52)],
]
ICE_FIELDS = [
    [(-180,70), (180,70), (180,90), (-180,90)],
    [(-180,-90), (180,-90), (180,-60), (-180,-60)],
    [(-55,61), (-20,61), (-20,70), (-55,70)],
]


def spans(rings):
    """Yield row spans by pairing crossings, including holes, at cell centers."""
    crossings = [[] for _ in range(HEIGHT)]
    for ring in rings:
        x0, y0 = ring[-1]
        for x1, y1 in ring:
            start = math.ceil((90 - max(y0, y1)) * HEIGHT / 180 - 0.5)
            end = math.ceil((90 - min(y0, y1)) * HEIGHT / 180 - 0.5)
            for row in range(start, end):
                latitude = 90 - (row + 0.5) * 180 / HEIGHT
                x = x0 + (x1 - x0) * (latitude - y0) / (y1 - y0)
                crossings[row].append(math.ceil((x + 180) * WIDTH / 360 - 0.5))
            x0, y0 = x1, y1
    for row, edges in enumerate(crossings):
        edges.sort()
        assert len(edges) % 2 == 0
        for left, right in zip(edges[::2], edges[1::2]):
            assert 0 <= left <= right <= WIDTH
            yield range(row * WIDTH + left, row * WIDTH + right)


def main():
    source = ROOT / "tools/ne_110m_land.geojson"
    cells = bytearray(WIDTH * HEIGHT)
    for feature in json.loads(source.read_bytes())["features"]:
        geometry = feature["geometry"]
        assert geometry["type"] == "Polygon"
        for span in spans(geometry["coordinates"]):
            for index in span:
                cells[index] = LAND
    for biome, shapes in [(FOREST, FORESTS), (DESERT, DESERTS), (ICE, ICE_FIELDS)]:
        for shape in shapes:
            for span in spans([shape]):
                for index in span:
                    if cells[index] != WATER:
                        cells[index] = biome
    # Each row is a sequence of (inclusive last column, surface) runs.
    # The row offsets let the renderer search directly in the embedded data.
    offsets = [0]
    runs = []
    for y in range(HEIGHT):
        row = cells[y * WIDTH:(y + 1) * WIDTH]
        for x, surface in enumerate(row):
            if x == WIDTH - 1 or row[x + 1] != surface:
                runs.append((x << 3) | surface)
        offsets.append(len(runs))
    words = offsets + runs
    (ROOT / "assets/earth.bin").write_bytes(struct.pack(f"<{len(words)}H", *words))


if __name__ == "__main__":
    main()
